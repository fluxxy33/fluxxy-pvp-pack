//! How a swing looks: keyframes for the first-person weapon and for the body, and the matrices that
//! put the first in place of the game's own swing. Drawn for the right hand; the left mirrors it.

use crate::rules::Motion;

/// Degrees and texels, but for the grip's offset in blocks.
type Keys<const N: usize> = [[f32; N]; 3];

/// Where a swing stands at each of its keys: weapon drawn back, blow landed, followed through.
const AT: [f32; 3] = [0.16, 0.48, 0.70];

/// The weapon in view: x (right), y (up), z (nearer), then pitch, yaw and roll.
fn view_keys(motion: Motion) -> Keys<6> {
    match motion {
        Motion::Slash => [
            [0.12, 0.16, -0.05, -5.0, -25.0, -40.0],
            [-0.62, 0.02, -0.30, -65.0, 40.0, 55.0],
            [-0.95, -0.12, -0.05, -55.0, 75.0, 75.0],
        ],
        Motion::BackSlash => [
            [-0.90, 0.10, -0.05, -40.0, 65.0, 75.0],
            [-0.30, 0.06, -0.35, -70.0, 5.0, 25.0],
            [0.22, 0.10, 0.00, -40.0, -45.0, -35.0],
        ],
        Motion::Thrust => [
            [-0.05, 0.04, 0.12, -62.0, 0.0, 5.0],
            [-0.38, 0.12, -0.62, -82.0, 4.0, 5.0],
            [-0.34, 0.08, -0.45, -78.0, 4.0, 5.0],
        ],
        Motion::Chop => [
            [0.05, 0.40, -0.05, 12.0, -8.0, -25.0],
            [-0.40, -0.02, -0.35, -80.0, 15.0, 35.0],
            [-0.58, -0.28, -0.15, -95.0, 25.0, 45.0],
        ],
        Motion::Slam => [
            [-0.35, 0.48, -0.10, 18.0, 0.0, 0.0],
            [-0.48, -0.02, -0.40, -80.0, 0.0, 5.0],
            [-0.48, -0.25, -0.25, -100.0, 0.0, 5.0],
        ],
        Motion::Rise => [
            [0.1, -0.13, -0.05, -95.0, -30.0, -60.0],
            [-0.45, 0.14, -0.4, -45.0, 20.0, 20.0],
            [-0.7, 0.42, -0.1, 0.0, 35.0, 30.0],
        ],
        Motion::Cut => [
            [0.2, 0.38, -0.05, 5.0, -30.0, -45.0],
            [-0.45, 0.1, -0.35, -70.0, 30.0, 45.0],
            [-0.9, -0.14, -0.1, -85.0, 60.0, 70.0],
        ],
        Motion::Whirl => [
            [0.32, 0.16, 0.0, -60.0, -50.0, -70.0],
            [-0.45, 0.18, -0.38, -75.0, 25.0, 80.0],
            [-1.1, 0.18, 0.0, -70.0, 78.0, 84.0],
        ],
        Motion::Hook => [
            [0.25, 0.04, -0.1, -70.0, -35.0, -20.0],
            [-0.5, 0.07, -0.45, -85.0, 35.0, 10.0],
            [-0.35, -0.03, 0.1, -60.0, 60.0, -20.0],
        ],
        Motion::Cleave => [
            [-0.75, 0.4, -0.05, 8.0, 25.0, 40.0],
            [-0.35, 0.1, -0.38, -78.0, -5.0, -15.0],
            [0.05, -0.16, -0.15, -98.0, -30.0, -40.0],
        ],
        Motion::Bash => [
            [0.28, 0.12, 0.05, -20.0, -45.0, -65.0],
            [-0.4, 0.06, -0.42, -60.0, 15.0, 70.0],
            [-0.72, 0.0, -0.2, -55.0, 50.0, 85.0],
        ],
        Motion::Uppercut => [
            [-0.15, -0.22, 0.0, -110.0, 0.0, -10.0],
            [-0.42, 0.1, -0.42, -45.0, 0.0, 0.0],
            [-0.42, 0.5, -0.15, 15.0, 0.0, 5.0],
        ],
        Motion::Leap => [
            [-0.4, 0.62, 0.05, 40.0, 0.0, 0.0],
            [-0.48, 0.02, -0.45, -88.0, 0.0, 0.0],
            [-0.48, -0.22, -0.3, -108.0, 0.0, 0.0],
        ],
        Motion::Lunge => [
            [0.1, 0.08, 0.22, -70.0, -8.0, -10.0],
            [-0.4, 0.12, -0.8, -88.0, 2.0, -5.0],
            [-0.38, 0.12, -0.62, -84.0, 2.0, -5.0],
        ],
        Motion::Twirl => [
            [-0.3, 0.1, -0.1, -30.0, 0.0, -20.0],
            [-0.4, 0.1, -0.45, -70.0, 0.0, 340.0],
            [-0.38, 0.08, -0.4, -74.0, 0.0, 340.0],
        ],
        Motion::Stab => [
            [-0.1, 0.5, -0.05, -30.0, -5.0, -10.0],
            [-0.42, 0.05, -0.5, -115.0, 5.0, 0.0],
            [-0.42, -0.15, -0.35, -125.0, 5.0, 0.0],
        ],
        Motion::Reap => [
            [0.28, -0.05, -0.05, -72.0, -45.0, -75.0],
            [-0.4, -0.1, -0.4, -85.0, 20.0, 80.0],
            [-0.98, -0.05, -0.05, -70.0, 68.0, 82.0],
        ],
        Motion::Harvest => [
            [-0.85, -0.13, -0.05, -62.0, 50.0, 68.0],
            [-0.35, 0.08, -0.42, -60.0, 5.0, 20.0],
            [0.15, 0.42, -0.05, -5.0, -35.0, -30.0],
        ],
    }
}

/// The body: the weapon arm's pitch, yaw and wrist, its elbow, the same of the other arm but for the
/// elbow, the chest's turn and bow, and the stride.
fn body_keys(motion: Motion) -> Keys<10> {
    match motion {
        Motion::Slash => [
            [-95.0, 60.0, 85.0, -45.0, -25.0, 0.0, 0.0, 28.0, 0.0, 6.0],
            [-85.0, -15.0, 20.0, -5.0, 25.0, -10.0, 0.0, -20.0, 8.0, 20.0],
            [
                -72.0, -50.0, -60.0, -20.0, 35.0, -15.0, 0.0, -32.0, 8.0, 18.0,
            ],
        ],
        Motion::BackSlash => [
            [-85.0, -55.0, -80.0, -40.0, -15.0, 0.0, 0.0, -30.0, 4.0, 6.0],
            [-88.0, 5.0, -20.0, -5.0, 20.0, -10.0, 0.0, 14.0, 6.0, 18.0],
            [-78.0, 50.0, 60.0, -10.0, 30.0, -15.0, 0.0, 30.0, 4.0, 16.0],
        ],
        Motion::Thrust => [
            [30.0, 10.0, 0.0, -75.0, -50.0, 0.0, 0.0, 28.0, 0.0, 4.0],
            [-62.0, 0.0, 0.0, 0.0, 40.0, 0.0, 0.0, -30.0, 10.0, 28.0],
            [-56.0, 0.0, 0.0, -8.0, 35.0, 0.0, 0.0, -26.0, 8.0, 24.0],
        ],
        Motion::Chop => [
            [-150.0, 25.0, 25.0, -55.0, -35.0, 0.0, 0.0, 20.0, -6.0, 6.0],
            [
                -65.0, -15.0, -10.0, -5.0, 25.0, -10.0, 0.0, -18.0, 16.0, 22.0,
            ],
            [
                -32.0, -30.0, -25.0, -10.0, 30.0, -10.0, 0.0, -24.0, 20.0, 20.0,
            ],
        ],
        Motion::Slam => [
            [
                -145.0, -12.0, 0.0, -60.0, -125.0, 22.0, 0.0, 0.0, -12.0, 4.0,
            ],
            [-65.0, -20.0, 0.0, -5.0, -65.0, 34.0, 0.0, 0.0, 22.0, 24.0],
            [-34.0, -20.0, 0.0, -10.0, -34.0, 34.0, 0.0, 0.0, 28.0, 22.0],
        ],
        Motion::Rise => [
            [-25.0, 25.0, 60.0, -20.0, -20.0, 0.0, 0.0, 30.0, 12.0, 8.0],
            [-85.0, -10.0, 10.0, -5.0, 20.0, -10.0, 0.0, -12.0, 2.0, 20.0],
            [
                -140.0, -35.0, -30.0, -15.0, 30.0, -15.0, 0.0, -28.0, -8.0, 16.0,
            ],
        ],
        Motion::Cut => [
            [-150.0, 40.0, 50.0, -50.0, -30.0, 0.0, 0.0, 30.0, -4.0, 6.0],
            [-75.0, -20.0, 0.0, -5.0, 25.0, -10.0, 0.0, -18.0, 12.0, 22.0],
            [
                -35.0, -50.0, -45.0, -15.0, 35.0, -15.0, 0.0, -34.0, 18.0, 20.0,
            ],
        ],
        Motion::Whirl => [
            [-88.0, 55.0, 75.0, -20.0, -50.0, -50.0, 0.0, 30.0, 0.0, 10.0],
            [-88.0, -5.0, 60.0, 0.0, -70.0, -70.0, 0.0, -12.0, 6.0, 22.0],
            [
                -85.0, -30.0, 40.0, -5.0, -60.0, -70.0, 0.0, -24.0, 4.0, 14.0,
            ],
        ],
        Motion::Hook => [
            [-60.0, 55.0, 40.0, -30.0, -30.0, 0.0, 0.0, 26.0, 8.0, 8.0],
            [
                -75.0, -25.0, 10.0, -5.0, 20.0, -10.0, 0.0, -20.0, 16.0, 26.0,
            ],
            [
                -50.0, -35.0, -20.0, -70.0, 30.0, -10.0, 0.0, -2.0, 10.0, 12.0,
            ],
        ],
        Motion::Cleave => [
            [
                -150.0, -40.0, -30.0, -50.0, -130.0, 10.0, 0.0, -26.0, -6.0, 6.0,
            ],
            [-70.0, 0.0, 10.0, -5.0, -60.0, 35.0, 0.0, 12.0, 16.0, 22.0],
            [-32.0, 25.0, 25.0, -10.0, -30.0, 45.0, 0.0, 26.0, 22.0, 20.0],
        ],
        Motion::Bash => [
            [-80.0, 75.0, 60.0, -60.0, -60.0, 10.0, 0.0, 34.0, 0.0, 8.0],
            [
                -85.0, -10.0, 10.0, -5.0, -20.0, 10.0, 0.0, -18.0, 10.0, 26.0,
            ],
            [
                -75.0, -40.0, -40.0, -25.0, 10.0, 0.0, 0.0, -32.0, 10.0, 22.0,
            ],
        ],
        Motion::Uppercut => [
            [10.0, -5.0, 0.0, -30.0, -10.0, 25.0, 0.0, 14.0, 24.0, 8.0],
            [-90.0, -12.0, 0.0, -10.0, -70.0, 28.0, 0.0, -4.0, 4.0, 20.0],
            [
                -165.0, -12.0, 0.0, -20.0, -130.0, 24.0, 0.0, -10.0, -14.0, 10.0,
            ],
        ],
        Motion::Leap => [
            [
                -145.0, -12.0, 0.0, -65.0, -118.0, 22.0, 0.0, 0.0, -20.0, -10.0,
            ],
            [-60.0, -18.0, 0.0, 0.0, -55.0, 30.0, 0.0, 0.0, 34.0, 34.0],
            [-28.0, -18.0, 0.0, -5.0, -28.0, 32.0, 0.0, 0.0, 38.0, 30.0],
        ],
        Motion::Lunge => [
            [35.0, 15.0, 0.0, -95.0, -70.0, 0.0, 0.0, 36.0, -4.0, -6.0],
            [-80.0, -4.0, 0.0, 0.0, 55.0, 0.0, 0.0, -36.0, 20.0, 42.0],
            [-74.0, -4.0, 0.0, -5.0, 48.0, 0.0, 0.0, -30.0, 16.0, 36.0],
        ],
        Motion::Twirl => [
            [-70.0, 10.0, -40.0, -60.0, -50.0, 15.0, 0.0, 12.0, 0.0, 6.0],
            [-85.0, -6.0, 320.0, -5.0, -30.0, 10.0, 0.0, -14.0, 6.0, 22.0],
            [-78.0, -6.0, 320.0, -8.0, -20.0, 10.0, 0.0, -16.0, 6.0, 18.0],
        ],
        Motion::Stab => [
            [-175.0, 10.0, 0.0, -60.0, -60.0, 10.0, 0.0, 14.0, -14.0, 4.0],
            [-95.0, -6.0, 0.0, -20.0, -20.0, 10.0, 0.0, -12.0, 18.0, 24.0],
            [-62.0, -8.0, 0.0, -25.0, -10.0, 10.0, 0.0, -14.0, 24.0, 22.0],
        ],
        Motion::Reap => [
            [
                -55.0, 58.0, 78.0, -15.0, -35.0, -10.0, 0.0, 34.0, 18.0, 10.0,
            ],
            [-58.0, -15.0, 50.0, 0.0, 15.0, -20.0, 0.0, -18.0, 24.0, 28.0],
            [
                -55.0, -55.0, 20.0, -10.0, 30.0, -30.0, 0.0, -38.0, 20.0, 22.0,
            ],
        ],
        Motion::Harvest => [
            [
                -40.0, -55.0, -80.0, -30.0, -30.0, 0.0, 0.0, -32.0, 16.0, 8.0,
            ],
            [-85.0, 0.0, -10.0, -5.0, 10.0, -10.0, 0.0, 6.0, 4.0, 20.0],
            [
                -135.0, 45.0, 50.0, -15.0, 25.0, -15.0, 0.0, 30.0, -8.0, 14.0,
            ],
        ],
    }
}

/// What the whole body does in the swing at `t`: its turn in radians, and its rise in texels.
pub fn whole(motion: Motion, t: f32, left: bool) -> (f32, f32) {
    let side = if left { 1.0 } else { -1.0 };
    match motion {
        Motion::Whirl => (side * std::f32::consts::TAU * smooth((t - 0.1) / 0.65), 0.0),
        Motion::Leap => {
            let air = ((t - 0.05) / (AT[1] - 0.05)).clamp(0.0, 1.0);
            (0.0, 28.0 * air * (1.0 - air))
        }
        _ => (0.0, 0.0),
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(from: f32, to: f32, by: f32) -> f32 {
    from + (to - from) * by
}

/// The keys at `t` of the swing. Holds the first before it and the last after.
fn keyed<const N: usize>(keys: &Keys<N>, t: f32) -> [f32; N] {
    let (from, to, by) = if t < AT[1] {
        // The blow speeds up all the way to where it lands.
        let by = ((t - AT[0]) / (AT[1] - AT[0])).clamp(0.0, 1.0);
        (&keys[0], &keys[1], by * by * (2.0 - by))
    } else {
        (&keys[1], &keys[2], smooth((t - AT[1]) / (AT[2] - AT[1])))
    };
    std::array::from_fn(|i| mix(from[i], to[i], by))
}

/// How much of the swing's pose shows at `t`: in from the pose before it, and back out at the end.
fn weight(t: f32) -> f32 {
    smooth(t / AT[0]) * (1.0 - smooth((t - AT[2]) / (1.0 - AT[2])))
}

/// A part of the body: where it hangs from, in texels (y down), and its turn in radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limb {
    pub at: [f32; 3],
    pub turn: [f32; 3],
}

/// The parts of a body a swing moves. The arm is the weapon's, whichever side it is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub head: Limb,
    pub chest: Limb,
    pub arm: Limb,
    pub other_arm: Limb,
    pub leg: Limb,
    pub other_leg: Limb,
}

/// The chest bends half way down, this far under the neck.
const WAIST: f32 = 6.0;

/// `game`, the body as the game posed it, in the swing at `t`. The elbow's and the waist's bend
/// follow, in radians.
pub fn body(motion: Motion, t: f32, left: bool, game: &Body) -> (Body, f32, f32) {
    let side = if left { -1.0 } else { 1.0 };
    let shown = weight(t);
    let k = keyed(&body_keys(motion), t);
    // Crouched or seated, the game places the back and the legs: they stay as they are.
    let upright = game.chest.turn[0].abs() < 0.1 && game.leg.turn[1].abs() < 0.1;
    let (bow, stride) = if upright {
        (k[8] * shown, k[9] * shown)
    } else {
        (0.0, 0.0)
    };

    let mut body = *game;
    let turn = mix(game.chest.turn[1].to_degrees(), side * k[7], shown);
    body.chest.turn[1] = turn.to_radians();
    // Everything above the waist goes with the chest.
    let carried = Rigid::turn(1, turn)
        .after(Rigid::shift([0.0, WAIST, 0.0]))
        .after(Rigid::turn(0, bow))
        .after(Rigid::shift([0.0, -WAIST, 0.0]));
    let neck = carried
        .after(Rigid::shift([0.0, game.head.at[1], 0.0]))
        .shift;
    if upright {
        body.head.at = neck;
    }
    let arm = |from: Limb, x: f32, [pitch, yaw, wrist]: [f32; 3]| {
        let ours = carried
            .after(Rigid::shift([x, from.at[1], 0.0]))
            .after(Rigid::turn(1, side * yaw))
            .after(Rigid::turn(0, pitch))
            .after(Rigid::turn(1, side * wrist));
        Limb {
            at: std::array::from_fn(|i| mix(from.at[i], ours.shift[i], shown)),
            turn: Rigid::of_part(from.turn).toward(ours, shown).part_turn(),
        }
    };
    body.arm = arm(game.arm, side * -5.0, [k[0], k[1], k[2]]);
    body.other_arm = arm(game.other_arm, side * 5.0, [k[4], k[5], k[6]]);
    body.leg.turn[0] += stride.to_radians();
    body.other_leg.turn[0] -= stride.to_radians();
    (body, (k[3] * shown).to_radians(), bow.to_radians())
}

/// A turn, then a move.
#[derive(Clone, Copy, Debug)]
struct Rigid {
    turn: [[f32; 3]; 3],
    shift: [f32; 3],
}

impl Rigid {
    const STILL: Self = Self {
        turn: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        shift: [0.0; 3],
    };

    fn shift(shift: [f32; 3]) -> Self {
        Self {
            shift,
            ..Self::STILL
        }
    }

    fn turn(axis: usize, degrees: f32) -> Self {
        let (sin, cos) = degrees.to_radians().sin_cos();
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

    /// `self` applied after `first`.
    fn after(self, first: Self) -> Self {
        let row = |v: [f32; 3], i: usize| -> f32 { (0..3).map(|k| self.turn[i][k] * v[k]).sum() };
        let turn = std::array::from_fn(|i| {
            std::array::from_fn(|j| row(first.turn.map(|line| line[j]), i))
        });
        Self {
            turn,
            shift: std::array::from_fn(|i| row(first.shift, i) + self.shift[i]),
        }
    }

    fn inverse(self) -> Self {
        let turn: [[f32; 3]; 3] = std::array::from_fn(|i| std::array::from_fn(|j| self.turn[j][i]));
        let shift =
            std::array::from_fn(|i| -(0..3).map(|k| turn[i][k] * self.shift[k]).sum::<f32>());
        Self { turn, shift }
    }

    /// A model part's turn, in radians: x first, then y, then z.
    fn of_part([x, y, z]: [f32; 3]) -> Self {
        Self::turn(2, z.to_degrees())
            .after(Self::turn(1, y.to_degrees()))
            .after(Self::turn(0, x.to_degrees()))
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

    /// This turn taken `by` (0 to 1) of the way to `to`'s. The limb's own line, y, leads.
    fn toward(self, to: Self, by: f32) -> Self {
        let column = |i: usize| -> [f32; 3] {
            std::array::from_fn(|row| mix(self.turn[row][i], to.turn[row][i], by))
        };
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let unit = |v: [f32; 3]| v.map(|part| part / dot(v, v).sqrt().max(1e-6));
        let y = unit(column(1));
        let z = column(2);
        let along = dot(z, y);
        let z = unit([
            z[0] - along * y[0],
            z[1] - along * y[1],
            z[2] - along * y[2],
        ]);
        let x = [
            y[1] * z[2] - y[2] * z[1],
            y[2] * z[0] - y[0] * z[2],
            y[0] * z[1] - y[1] * z[0],
        ];
        Self {
            turn: std::array::from_fn(|row| [x[row], y[row], z[row]]),
            shift: [0.0; 3],
        }
    }

    /// The degrees about x, y and z that make this turn, z first.
    fn degrees(self) -> [f32; 3] {
        let m = self.turn;
        let y = m[0][2].clamp(-1.0, 1.0).asin();
        // Looking straight along y, x and z turn the same way: give it all to x.
        let (x, z) = if m[0][2].abs() < 0.9999 {
            ((-m[1][2]).atan2(m[2][2]), (-m[0][1]).atan2(m[0][0]))
        } else {
            (m[2][1].atan2(m[1][1]), 0.0)
        };
        [x, y, z].map(f32::to_degrees)
    }
}

/// Where the game holds an item, on the right (`side` 1) or the left (-1), lowered by `equip`.
fn hold(side: f32, equip: f32) -> Rigid {
    Rigid::shift([side * 0.56, -0.52 - equip * 0.6, -0.72])
}

/// The game's own swing of a held item, from where it is held.
fn game_swing(side: f32, swing: f32) -> Rigid {
    use std::f32::consts::{PI, TAU};
    let root = swing.max(0.0).sqrt();
    let peak = (root * PI).sin();
    Rigid::shift([
        side * -0.4 * peak,
        0.2 * (root * TAU).sin(),
        -0.2 * (swing * PI).sin(),
    ])
    .after(Rigid::turn(
        1,
        side * (45.0 - (swing * swing * PI).sin() * 20.0),
    ))
    .after(Rigid::turn(2, side * peak * -20.0))
    .after(Rigid::turn(0, peak * -80.0))
    .after(Rigid::turn(1, side * -45.0))
}

/// The move and the turn (degrees) to draw the hand with for this swing at `t`: `swing` and `equip`
/// are what the game draws it with. Ours comes in from the hand at rest and gives way to whatever the
/// game is doing by its end.
pub fn view(motion: Motion, t: f32, left: bool, swing: f32, equip: f32) -> ([f32; 3], [f32; 3]) {
    let side = if left { -1.0 } else { 1.0 };
    let shown = weight(t);
    let k = keyed(&view_keys(motion), t);
    // The game lowers the hand as the charge starts over; the swing keeps it up while it shows.
    let ours = hold(side, 0.0)
        .after(Rigid::shift([side * k[0], k[1], k[2]]))
        .after(Rigid::turn(2, side * k[5]))
        .after(Rigid::turn(1, side * k[4]))
        .after(Rigid::turn(0, k[3]));
    let game = hold(side, equip).after(game_swing(side, swing));
    // The game's swing is at its fastest at the start: it would flash by under ours.
    let around = if t < AT[1] { hold(side, equip) } else { game };
    let shift = std::array::from_fn(|i| mix(around.shift[i], ours.shift[i], shown));
    let change = Rigid {
        shift,
        ..around.toward(ours, shown)
    }
    .after(game.inverse());
    (change.shift, change.degrees())
}

#[cfg(test)]
mod tests {
    use super::*;

    use Motion::*;
    const MOTIONS: [Motion; 18] = [
        Slash, BackSlash, Thrust, Chop, Slam, Rise, Cut, Whirl, Hook, Cleave, Bash, Uppercut, Leap,
        Lunge, Twirl, Stab, Reap, Harvest,
    ];

    fn close(a: Rigid, b: Rigid) -> bool {
        let turns = a.turn.iter().flatten().zip(b.turn.iter().flatten());
        turns
            .chain(a.shift.iter().zip(&b.shift))
            .all(|(a, b)| (a - b).abs() < 1e-3)
    }

    /// The change as the game applies it: move, then x, y and z.
    fn applied((shift, [x, y, z]): ([f32; 3], [f32; 3])) -> Rigid {
        Rigid::shift(shift)
            .after(Rigid::turn(0, x))
            .after(Rigid::turn(1, y))
            .after(Rigid::turn(2, z))
    }

    #[test]
    fn turns_go_the_way_the_game_turns() {
        // A quarter about y takes +z to +x; about x, +y to +z; about z, +x to +y.
        let to = |axis, v: [f32; 3]| Rigid::turn(axis, 90.0).after(Rigid::shift(v)).shift;
        for (axis, from, want) in [
            (1, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
            (0, [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
            (2, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ] {
            let got = to(axis, from);
            assert!(
                got.iter().zip(&want).all(|(a, b)| (a - b).abs() < 1e-6),
                "{axis}: {got:?}"
            );
        }
    }

    /// The hand as it ends up drawn.
    fn drawn(motion: Motion, t: f32, left: bool, swing: f32, equip: f32) -> Rigid {
        let side = if left { -1.0 } else { 1.0 };
        applied(view(motion, t, left, swing, equip))
            .after(hold(side, equip))
            .after(game_swing(side, swing))
    }

    #[test]
    fn the_game_s_swing_does_not_show_through_ours() {
        for motion in MOTIONS {
            for left in [false, true] {
                for t in [0.16, 0.3, 0.48, 0.7] {
                    let still = drawn(motion, t, left, 0.0, 0.0);
                    for (swing, equip) in [(0.2, 0.1), (0.5, 1.0), (0.77, 0.6)] {
                        let now = drawn(motion, t, left, swing, equip);
                        assert!(close(now, still), "{motion:?} {left} {t} {swing} {equip}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_swing_starts_and_ends_where_the_game_draws_the_hand() {
        for motion in MOTIONS {
            for (t, swing, equip) in [(0.0, 0.0, 0.0), (1.0, 0.0, 0.5), (1.0, 0.4, 0.2)] {
                assert!(close(
                    applied(view(motion, t, false, swing, equip)),
                    Rigid::STILL
                ));
            }
        }
    }

    #[test]
    fn the_weapon_never_jumps() {
        for motion in MOTIONS {
            let mut last: Option<Rigid> = None;
            for frame in 0..=800 {
                let t = frame as f32 / 800.0;
                // The game's swing takes six ticks where ours takes eight.
                let now = drawn(
                    motion,
                    t,
                    false,
                    (t * 8.0 / 6.0) % 1.0 * f32::from(t < 0.75),
                    0.0,
                );
                if let Some(last) = last.replace(now) {
                    let turns = now.turn.iter().flatten().zip(last.turn.iter().flatten());
                    let moved = turns.chain(now.shift.iter().zip(&last.shift));
                    let most = moved.map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
                    assert!(most < 0.05, "{motion:?} jumps {most} at {t}");
                }
            }
        }
    }

    /// A standing player, mid-walk.
    fn standing() -> Body {
        let limb = |x, y, turn| Limb {
            at: [x, y, 0.0],
            turn,
        };
        Body {
            head: limb(0.0, 0.0, [0.3, 0.2, 0.0]),
            chest: limb(0.0, 0.0, [0.0; 3]),
            arm: limb(-5.0, 2.0, [-0.6, 0.0, 0.05]),
            other_arm: limb(5.0, 2.0, [0.4, 0.0, -0.05]),
            leg: limb(-1.9, 12.0, [0.5, 0.0, 0.0]),
            other_leg: limb(1.9, 12.0, [-0.5, 0.0, 0.0]),
        }
    }

    #[test]
    fn a_part_s_turn_survives_the_trip_through_a_matrix() {
        for turn in [
            [0.0; 3],
            [-1.6, 0.9, 0.3],
            [2.5, -1.2, -2.0],
            [0.4, 1.5707964, 0.2],
        ] {
            let there = Rigid::of_part(turn);
            assert!(close(Rigid::of_part(there.part_turn()), there), "{turn:?}");
        }
    }

    #[test]
    fn the_body_starts_and_ends_in_the_game_s_pose_and_never_jumps() {
        let game = standing();
        for motion in MOTIONS {
            for left in [false, true] {
                let mut last: Option<Body> = None;
                for frame in 0..=800 {
                    let t = frame as f32 / 800.0;
                    let (now, elbow, bow) = body(motion, t, left, &game);
                    if frame == 0 || frame == 800 {
                        for (now, game) in [(now.arm, game.arm), (now.other_arm, game.other_arm)] {
                            let turns = (Rigid::of_part(now.turn), Rigid::of_part(game.turn));
                            assert!(close(turns.0, turns.1), "{motion:?}");
                            assert!(left || now.at == game.at);
                        }
                        assert_eq!((elbow, bow), (0.0, 0.0));
                        assert_eq!(now.leg, game.leg);
                    }
                    for limb in [now.arm, now.other_arm, now.head, now.chest] {
                        assert!(
                            limb.at
                                .iter()
                                .chain(&limb.turn)
                                .all(|value| value.is_finite())
                        );
                    }
                    if let Some(last) = last.replace(now) {
                        for (a, b) in [(now.arm, last.arm), (now.other_arm, last.other_arm)] {
                            let (a, b) = (Rigid::of_part(a.turn), Rigid::of_part(b.turn));
                            let moved = a.turn.iter().flatten().zip(b.turn.iter().flatten());
                            let most = moved.map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
                            assert!(most < 0.1, "{motion:?} {left} jumps {most} at {t}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_left_handed_swing_is_the_mirror_of_a_right_handed_one() {
        let mirrored = |limb: Limb| {
            let ([x, y, z], [pitch, yaw, roll]) = (limb.at, limb.turn);
            Limb {
                at: [-x, y, z],
                turn: [pitch, -yaw, -roll],
            }
        };
        let game = standing();
        let flipped = Body {
            head: mirrored(game.head),
            chest: mirrored(game.chest),
            arm: mirrored(game.arm),
            other_arm: mirrored(game.other_arm),
            leg: mirrored(game.leg),
            other_leg: mirrored(game.other_leg),
        };
        for motion in MOTIONS {
            let (right, ..) = body(motion, 0.4, false, &game);
            let (left, ..) = body(motion, 0.4, true, &flipped);
            for (right, left) in [(right.arm, left.arm), (right.other_arm, left.other_arm)] {
                let want = mirrored(right);
                assert!(
                    close(Rigid::of_part(left.turn), Rigid::of_part(want.turn)),
                    "{motion:?}"
                );
                assert!(
                    left.at
                        .iter()
                        .zip(&want.at)
                        .all(|(a, b)| (a - b).abs() < 1e-3)
                );
            }
        }
    }

    #[test]
    fn a_crouched_body_keeps_its_lean_and_its_legs() {
        let mut game = standing();
        game.chest.turn[0] = 0.5;
        let (now, _, bow) = body(Motion::Slam, 0.5, false, &game);
        assert_eq!(bow, 0.0);
        assert_eq!(now.chest.turn[0], 0.5);
        assert_eq!((now.leg, now.head), (game.leg, game.head));
    }

    #[test]
    fn a_whirl_ends_facing_where_it_began_and_a_leap_on_the_ground() {
        for motion in MOTIONS {
            for left in [false, true] {
                let ((turn, up), (end, down)) =
                    (whole(motion, 0.0, left), whole(motion, 1.0, left));
                assert_eq!((turn, up, down), (0.0, 0.0, 0.0));
                let turns = end / std::f32::consts::TAU;
                assert!((turns - turns.round()).abs() < 1e-6, "{motion:?}");
            }
        }
        assert!(whole(Whirl, 0.4, false).0 < -1.0 && whole(Whirl, 0.4, true).0 > 1.0);
        assert!(whole(Leap, 0.27, false).1 > 5.0);
    }
}
