//! From a pose to the player model's parts, and to the boxes of the shape that takes over from it.
//! In the model's frame: texels, y down, the front towards -z, the neck at the origin.

use crate::moves::{Limb, Pose, ease};

const FEET: f32 = 24.0;
/// The game turns and scales the whole model about this height.
const MIDDLE: f32 = 12.0;
const WAIST: f32 = 6.0;

/// A turn (and a stretch), then a move.
#[derive(Clone, Copy, Debug)]
pub struct Rigid {
    turn: [[f32; 3]; 3],
    shift: [f32; 3],
}

impl Rigid {
    const STILL: Self = Self::scale([1.0; 3]);

    const fn scale([x, y, z]: [f32; 3]) -> Self {
        Self {
            turn: [[x, 0.0, 0.0], [0.0, y, 0.0], [0.0, 0.0, z]],
            shift: [0.0; 3],
        }
    }

    fn shift(shift: [f32; 3]) -> Self {
        Self {
            shift,
            ..Self::STILL
        }
    }

    fn turn(axis: usize, radians: f32) -> Self {
        let (sin, cos) = radians.sin_cos();
        let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
        let mut turn = Self::STILL.turn;
        turn[a][a] = cos;
        turn[a][b] = -sin;
        turn[b][a] = sin;
        turn[b][b] = cos;
        Self {
            turn,
            shift: [0.0; 3],
        }
    }

    /// A model part's turn: x first, then y, then z.
    fn part([x, y, z]: [f32; 3]) -> Self {
        Self::turn(2, z)
            .after(Self::turn(1, y))
            .after(Self::turn(0, x))
    }

    /// `self` applied after `first`.
    fn after(self, first: Self) -> Self {
        let line = |v: [f32; 3], i: usize| -> f32 { (0..3).map(|k| self.turn[i][k] * v[k]).sum() };
        Self {
            turn: std::array::from_fn(|i| {
                std::array::from_fn(|j| line(first.turn.map(|row| row[j]), i))
            }),
            shift: self.apply(first.shift),
        }
    }

    pub fn apply(self, v: [f32; 3]) -> [f32; 3] {
        std::array::from_fn(|i| (0..3).map(|k| self.turn[i][k] * v[k]).sum::<f32>() + self.shift[i])
    }

    /// The turn a model part takes to look like this one.
    fn part_turn(self) -> [f32; 3] {
        let m = self.turn;
        let y = (-m[2][0]).clamp(-1.0, 1.0).asin();
        if m[2][0].abs() < 0.9999 {
            [m[2][1].atan2(m[2][2]), y, m[1][0].atan2(m[0][0])]
        } else {
            [(-m[1][2]).atan2(m[1][1]), y, 0.0]
        }
    }
}

/// Where a part hangs from and its turn in radians, as the game takes them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub at: [f32; 3],
    pub turn: [f32; 3],
}

/// The model's parts: head, body, right arm, left arm, right leg, left leg.
pub type Parts = [Part; 6];

#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub parts: Parts,
    /// The bend of the elbows, knees and waist about the part's x, in the game's order.
    pub bends: [f32; 5],
    /// The whole model's move and turn, about its middle.
    pub root: Part,
    pub size: [f32; 3],
}

/// A half of the model that is one stiff box: its corner, its size, and the side (2 top, 3 bottom)
/// it is joined to its other half by.
type Box3 = ([f32; 3], [f32; 3], Option<usize>);

impl Body {
    /// `pose`, eased in from `game`, the body as the game posed it.
    pub fn new(pose: &Pose, game: &Parts, t: f32) -> Self {
        let bow = pose.bow.to_radians();
        let chest = Rigid::shift([0.0, WAIST, 0.0])
            .after(Rigid::turn(0, bow))
            .after(Rigid::shift([0.0, -WAIST, 0.0]));
        let part = |on: Rigid, at: [f32; 3], turn: [f32; 3]| {
            let placed = on.after(Rigid::shift(at)).after(Rigid::part(turn));
            Part {
                at: placed.shift,
                turn: placed.part_turn(),
            }
        };
        let limb = |on: Rigid, side: f32, x: f32, y: f32, limb: Limb| {
            let turn = [-limb.forward, 0.0, -side * limb.out].map(f32::to_radians);
            part(on, [side * x, y, 0.0], turn)
        };
        let ours = [
            part(chest, [0.0; 3], pose.head.map(f32::to_radians)),
            part(Rigid::STILL, [0.0; 3], [0.0; 3]),
            limb(chest, -1.0, 5.0, 2.0, pose.arms[0]),
            limb(chest, 1.0, 5.0, 2.0, pose.arms[1]),
            limb(Rigid::STILL, -1.0, 1.9, 12.0, pose.legs[0]),
            limb(Rigid::STILL, 1.0, 1.9, 12.0, pose.legs[1]),
        ];
        let shown = ease(t, 0.0, 0.1);
        let mix = |from: [f32; 3], to: [f32; 3]| {
            std::array::from_fn(|i| from[i] + (to[i] - from[i]) * shown)
        };
        let mut body = Self {
            parts: std::array::from_fn(|i| Part {
                at: mix(game[i].at, ours[i].at),
                turn: mix(game[i].turn, ours[i].turn),
            }),
            bends: [
                -pose.arms[0].bend.to_radians(),
                -pose.arms[1].bend.to_radians(),
                pose.legs[0].bend.to_radians(),
                pose.legs[1].bend.to_radians(),
                bow,
            ]
            .map(|bend| bend * shown),
            root: Part {
                at: [pose.slide[0], 0.0, pose.slide[1]],
                turn: pose.turn.map(f32::to_radians),
            },
            size: pose.size,
        };
        // Whatever its turn, its lowest point is where the pose says: it lies on the ground, not in it.
        let lowest = body.corners().map(|v| v[1]).fold(f32::MIN, f32::max);
        body.root.at[1] = FEET - pose.up - lowest;
        body
    }

    /// The root that shows the same with the game tipping the dead body by `tip` radians.
    pub fn root_against(&self, tip: f32) -> Part {
        let back = Rigid::turn(2, -tip);
        let from_feet = [
            self.root.at[0],
            self.root.at[1] + MIDDLE - FEET,
            self.root.at[2],
        ];
        let [x, y, z] = back.apply(from_feet);
        let [pitch, yaw, roll] = self.root.turn;
        Part {
            at: [x, y - MIDDLE + FEET, z],
            turn: [pitch, yaw, roll - tip],
        }
    }

    /// The whole model's move, turn and stretch.
    fn whole(&self) -> Rigid {
        let [x, y, z] = self.root.at;
        Rigid::shift([x, y + MIDDLE, z])
            .after(Rigid::part(self.root.turn))
            .after(Rigid::scale(self.size))
            .after(Rigid::shift([0.0, -MIDDLE, 0.0]))
    }

    /// Its middle, wherever it has gone.
    pub fn middle(&self) -> [f32; 3] {
        self.whole().apply([0.0, MIDDLE, 0.0])
    }

    /// Each stiff half of the model with where it is.
    fn halves(&self) -> impl Iterator<Item = (Rigid, Box3)> {
        let whole = self.whole();
        let half = |part: usize, bend: Option<(usize, f32)>, shape: Box3| {
            let Part { at, turn } = self.parts[part];
            let mut on = whole.after(Rigid::shift(at)).after(Rigid::part(turn));
            if let Some((bend, joint)) = bend {
                on = on
                    .after(Rigid::shift([0.0, joint, 0.0]))
                    .after(Rigid::turn(0, self.bends[bend]))
                    .after(Rigid::shift([0.0, -joint, 0.0]));
            }
            (on, shape)
        };
        const WIDE: [f32; 3] = [4.0, 6.0, 4.0];
        let limb = move |part: usize, bend, x, y: f32| {
            [
                half(part, None, ([x, y, -2.0], WIDE, Some(3))),
                half(
                    part,
                    Some((bend, y + 6.0)),
                    ([x, y + 6.0, -2.0], WIDE, Some(2)),
                ),
            ]
        };
        let trunk = [8.0, 6.0, 4.0];
        [
            half(0, None, ([-4.0, -8.0, -4.0], [8.0; 3], None)),
            half(1, Some((4, WAIST)), ([-4.0, 0.0, -2.0], trunk, Some(3))),
            half(1, None, ([-4.0, 6.0, -2.0], trunk, Some(2))),
        ]
        .into_iter()
        .chain(limb(2, 0, -3.0, -2.0))
        .chain(limb(3, 1, -1.0, -2.0))
        .chain(limb(4, 2, -2.0, 0.0))
        .chain(limb(5, 3, -2.0, 0.0))
    }

    fn corners(&self) -> impl Iterator<Item = [f32; 3]> {
        self.halves()
            .flat_map(|(on, shape)| corners(shape).map(|corner| on.apply(corner)))
    }

    /// The faces of its boxes, each with the middle of the box it is on. Where two halves meet
    /// there is none.
    pub fn faces(&self) -> impl Iterator<Item = ([[f32; 3]; 4], [f32; 3])> {
        // Corners by their bits: 1 is far along x, 2 along y, 4 along z.
        const FACES: [[usize; 4]; 6] = [
            [0, 2, 6, 4],
            [1, 5, 7, 3],
            [0, 4, 5, 1],
            [2, 3, 7, 6],
            [0, 1, 3, 2],
            [4, 6, 7, 5],
        ];
        self.halves().flat_map(|(on, shape)| {
            let at = corners(shape).map(|corner| on.apply(corner));
            let middle = std::array::from_fn(|i| (at[0][i] + at[7][i]) / 2.0);
            (0..6)
                .filter(move |side| shape.2 != Some(*side))
                .map(move |side| (FACES[side].map(|corner| at[corner]), middle))
        })
    }
}

fn corners((from, size, _): Box3) -> [[f32; 3]; 8] {
    std::array::from_fn(|corner| {
        std::array::from_fn(|i| from[i] + size[i] * f32::from(corner >> i & 1 == 1))
    })
}

/// How far the game has tipped a dead body over, in radians.
pub fn tip(death_time: f32) -> f32 {
    ((death_time - 1.0).max(0.0) / 20.0 * 1.6).sqrt().min(1.0) * std::f32::consts::FRAC_PI_2
}

/// Standing still, for when the game has no body to start from.
pub const AT_REST: Parts = {
    const fn at(x: f32, y: f32) -> Part {
        Part {
            at: [x, y, 0.0],
            turn: [0.0; 3],
        }
    }
    [
        at(0.0, 0.0),
        at(0.0, 0.0),
        at(-5.0, 2.0),
        at(5.0, 2.0),
        at(-1.9, 12.0),
        at(1.9, 12.0),
    ]
};
