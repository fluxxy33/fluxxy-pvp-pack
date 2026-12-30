//! How a player moves off walls, ledges and thin air: numbers only, no game here.
//!
//! Speeds are in blocks a tick. Yaw 0 looks along +z, as the game has it.

pub type V3 = [f64; 3];

/// The four sides a wall can be on, as the way from the wall to the player.
pub const SIDES: [[f64; 2]; 4] = [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]];
/// Ticks in the air before a press of jump is one more jump and not the first.
const OFF_GROUND: u32 = 3;
/// Ticks a run along a wall lasts.
pub const RUN: u32 = 32;
/// Ticks a slide lasts.
pub const SLIDE: u32 = 18;
/// Ticks between two dashes, and between two slides.
pub const DASH_REST: u32 = 40;
const SLIDE_REST: u32 = 12;

/// A move, as it goes over the network too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Jump,
    WallJump,
    /// Along the wall on the left, or on the right.
    RunLeft,
    RunRight,
    Cling,
    Climb,
    Slide,
    Dash,
    Roll,
}

impl Move {
    pub const ALL: [Self; 9] = [
        Self::Jump,
        Self::WallJump,
        Self::RunLeft,
        Self::RunRight,
        Self::Cling,
        Self::Climb,
        Self::Slide,
        Self::Dash,
        Self::Roll,
    ];

    pub fn from_index(index: i32) -> Option<Self> {
        usize::try_from(index)
            .ok()
            .and_then(|i| Self::ALL.get(i).copied())
    }

    /// Whether what was fallen before no longer counts.
    pub fn breaks_fall(self) -> bool {
        !matches!(self, Self::Slide | Self::Roll)
    }
}

/// What the world's owner allows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allowed {
    pub jumps: u32,
    pub walls: bool,
    pub climb: bool,
    pub slide: bool,
    pub dash: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// 1 forward, -1 back.
    pub forward: f32,
    /// 1 left, -1 right.
    pub strafe: f32,
    pub jump: bool,
    pub sneak: bool,
    pub dash: bool,
    pub yaw: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Around {
    pub grounded: bool,
    pub speed: V3,
    /// Whether there is a wall on each of the [`SIDES`].
    pub walls: [bool; 4],
    /// How far up the top of the wall ahead is, when there is room on it.
    pub ledge: Option<f64>,
}

/// What a player is in the middle of.
#[derive(Clone, Copy, Debug, Default)]
pub struct Runner {
    air: u32,
    jumps: u32,
    jump_held: bool,
    sneak_held: bool,
    /// The wall last jumped off: the next must be another.
    last_wall: Option<usize>,
    run: Option<(usize, u32)>,
    ran: bool,
    slide: Option<([f64; 2], u32)>,
    rest_slide: u32,
    rest_dash: u32,
    climbing: u32,
}

/// The way a yaw looks, on the ground.
pub fn ahead(yaw: f32) -> [f64; 2] {
    let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
    [-sin, cos]
}

/// Where the keys go; straight ahead when none is held.
fn wanted(input: Input) -> [f64; 2] {
    let [x, z] = ahead(input.yaw);
    let (f, s) = (f64::from(input.forward), f64::from(input.strafe));
    let way = [x * f + z * s, z * f - x * s];
    let len = way[0].hypot(way[1]);
    if len < 0.1 {
        [x, z]
    } else {
        way.map(|v| v / len)
    }
}

/// The speed that lifts a player `height` blocks, for the game's gravity and drag.
pub fn lift(height: f64) -> f64 {
    // The game's own jump, 0.42, goes 1.25 up.
    (0.42 * (height / 1.25).sqrt() + 0.05).clamp(0.2, 0.62)
}

fn dot(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

impl Runner {
    /// One tick: the new speed when a move changes it, and the move.
    pub fn step(
        &mut self,
        around: Around,
        input: Input,
        allowed: Allowed,
    ) -> Option<(V3, Move, bool)> {
        let pressed = input.jump && !self.jump_held;
        let ducked = input.sneak && !self.sneak_held;
        (self.jump_held, self.sneak_held) = (input.jump, input.sneak);
        self.rest_dash = self.rest_dash.saturating_sub(1);
        self.rest_slide = self.rest_slide.saturating_sub(1);
        self.climbing = self.climbing.saturating_sub(1);
        let [vx, vy, vz] = around.speed;
        let flat = vx.hypot(vz);
        let way = wanted(input);

        if input.dash && allowed.dash && self.rest_dash == 0 {
            self.rest_dash = DASH_REST;
            (self.run, self.slide) = (None, None);
            let up = if around.grounded { 0.12 } else { vy.max(0.1) };
            return Some(([way[0] * 1.05, up, way[1] * 1.05], Move::Dash, true));
        }

        if around.grounded {
            let was = std::mem::take(&mut self.air);
            (self.jumps, self.last_wall, self.run, self.ran) = (allowed.jumps, None, None, false);
            if let Some((dir, left)) = self.slide.take()
                && left > 0
                && input.sneak
                && !input.jump
            {
                self.slide = Some((dir, left - 1));
                // Fast at first, then slower and slower.
                let fast = 0.22 + 0.33 * f64::from(left) / f64::from(SLIDE);
                return Some(([dir[0] * fast, vy, dir[1] * fast], Move::Slide, false));
            }
            // Faster than a walk, whose speed is 0.118 once the ground has slowed it. Ducking just
            // before the landing slides too.
            let ducks = ducked || was > OFF_GROUND && input.sneak;
            if ducks && allowed.slide && self.rest_slide == 0 && flat > 0.125 && input.forward > 0.0
            {
                let dir = [vx / flat, vz / flat];
                self.slide = Some((dir, SLIDE));
                self.rest_slide = SLIDE + SLIDE_REST;
                return Some(([dir[0] * 0.55, vy, dir[1] * 0.55], Move::Slide, true));
            }
            return None;
        }

        self.air += 1;
        self.slide = None;
        let facing = ahead(input.yaw);
        // The wall most ahead, if any.
        let front = (0..4)
            .filter(|&i| around.walls[i] && dot(facing, SIDES[i]) < -0.6)
            .min_by(|&a, &b| dot(facing, SIDES[a]).total_cmp(&dot(facing, SIDES[b])));

        if allowed.climb
            && input.jump
            && input.forward > 0.0
            && self.climbing == 0
            && self.air > OFF_GROUND
            && vy < 0.12
            && let Some(up) = around.ledge
        {
            self.climbing = 10;
            self.run = None;
            let push = [facing[0] * 0.12, facing[1] * 0.12];
            return Some(([push[0], lift(up), push[1]], Move::Climb, true));
        }

        let wall = (0..4).find(|&i| around.walls[i] && self.last_wall != Some(i));
        if pressed && self.air > OFF_GROUND {
            let off = self.run.map(|(i, _)| i).or(wall).filter(|_| allowed.walls);
            if let Some(i) = off {
                let away = SIDES[i];
                (self.run, self.last_wall, self.ran) = (None, Some(i), false);
                // What went along the wall stays, and the wall gives a push.
                let along = [away[1].abs() * vx, away[0].abs() * vz];
                let speed = [
                    along[0] * 1.1 + away[0] * 0.34 + facing[0] * 0.08,
                    0.5,
                    along[1] * 1.1 + away[1] * 0.34 + facing[1] * 0.08,
                ];
                return Some((speed, Move::WallJump, true));
            }
            if self.jumps > 0 {
                self.jumps -= 1;
                let keys = input.forward != 0.0 || input.strafe != 0.0;
                let push = if keys { 0.1 } else { 0.0 };
                let speed = [vx + way[0] * push, 0.5, vz + way[1] * push];
                return Some((speed, Move::Jump, true));
            }
        }

        if !allowed.walls {
            return None;
        }
        // Along a wall, not into it: by the look, so that a turn of the head ends the run.
        let run = match self.run {
            Some((i, left)) if around.walls[i] && left > 0 => Some((i, left - 1, false)),
            Some(_) => None,
            None => wall
                .filter(|_| !self.ran && self.air > OFF_GROUND && flat > 0.17 && vy < 0.25)
                .map(|i| (i, RUN, true)),
        };
        if let Some((i, left, new)) = run
            && input.forward > 0.0
            && !input.sneak
            && dot(facing, SIDES[i]).abs() < 0.75
        {
            self.run = Some((i, left));
            self.ran = true;
            let side = SIDES[i];
            let along = [side[1], -side[0]];
            let sign = dot(facing, along).signum();
            let fast = flat.clamp(0.28, 0.5);
            // Up a little, then level, then down.
            let up = 0.16 * (f64::from(left) / f64::from(RUN) - 0.45);
            // The game takes its gravity off after this.
            let speed = [
                along[0] * sign * fast - side[0] * 0.03,
                up + 0.08,
                along[1] * sign * fast - side[1] * 0.03,
            ];
            // The wall is on the left when the way from it goes to the right.
            let right = [-facing[1], facing[0]];
            let moves = if dot(side, right) > 0.0 {
                Move::RunLeft
            } else {
                Move::RunRight
            };
            return Some((speed, moves, new));
        }
        self.run = None;
        if input.sneak && vy < -0.14 && front.or(wall).is_some() {
            return Some(([vx * 0.6, -0.06, vz * 0.6], Move::Cling, self.air.is_multiple_of(10)));
        }
        None
    }
}

/// What is left of a fall of `distance` blocks for who rolls out of it.
pub fn rolled(distance: f64) -> f64 {
    (distance * 0.5 - 1.0).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: Allowed = Allowed {
        jumps: 1,
        walls: true,
        climb: true,
        slide: true,
        dash: true,
    };

    fn air(speed: V3) -> Around {
        Around {
            speed,
            ..Around::default()
        }
    }

    fn press(yaw: f32) -> Input {
        Input {
            forward: 1.0,
            jump: true,
            yaw,
            ..Input::default()
        }
    }

    /// In the air for a while, with nothing held.
    fn flying() -> Runner {
        let mut runner = Runner::default();
        let ground = Around {
            grounded: true,
            ..Around::default()
        };
        runner.step(ground, Input::default(), ALL);
        for _ in 0..5 {
            assert_eq!(
                runner.step(air([0.0, -0.1, 0.0]), Input::default(), ALL),
                None
            );
        }
        runner
    }

    #[test]
    fn one_more_jump_and_no_other_until_the_ground() {
        let mut runner = flying();
        let (speed, what, _) = runner
            .step(air([0.0, -0.5, 0.2]), press(0.0), ALL)
            .unwrap();
        assert_eq!(what, Move::Jump);
        assert!(speed[1] > 0.4 && speed[2] > 0.2);
        // Held, then pressed again: nothing left.
        assert_eq!(runner.step(air([0.0; 3]), press(0.0), ALL), None);
        runner.step(air([0.0; 3]), Input::default(), ALL);
        assert_eq!(runner.step(air([0.0; 3]), press(0.0), ALL), None);
    }

    #[test]
    fn the_jump_off_the_ground_is_the_games() {
        let mut runner = Runner::default();
        let ground = Around {
            grounded: true,
            ..Around::default()
        };
        assert_eq!(runner.step(ground, press(0.0), ALL), None);
        assert_eq!(runner.step(air([0.0, 0.42, 0.0]), press(0.0), ALL), None);
    }

    #[test]
    fn a_wall_is_jumped_off_once_then_another() {
        // The wall is at -x: away from it is +x.
        let mut near = air([0.0, -0.2, 0.0]);
        near.walls[0] = true;
        let mut runner = flying();
        let still = Input {
            jump: true,
            ..Input::default()
        };
        let (speed, what, _) = runner.step(near, still, ALL).unwrap();
        assert_eq!(what, Move::WallJump);
        assert!(speed[0] > 0.3 && speed[1] > 0.4);
        runner.step(near, Input::default(), ALL);
        // The same wall again: this is the jump in the air.
        assert_eq!(runner.step(near, still, ALL).unwrap().1, Move::Jump);
        runner.step(near, Input::default(), ALL);
        near.walls = [false, true, false, false];
        assert_eq!(runner.step(near, still, ALL).unwrap().1, Move::WallJump);
    }

    #[test]
    fn a_run_goes_along_the_wall_and_ends() {
        // Looking along +z, a wall at -x is on the right.
        let mut near = air([0.0, 0.0, 0.3]);
        near.walls[0] = true;
        let mut runner = flying();
        let on = Input {
            forward: 1.0,
            ..Input::default()
        };
        let mut ticks = 0;
        while let Some((speed, what, _)) = runner.step(near, on, ALL) {
            assert_eq!(what, Move::RunRight);
            assert!(speed[2] >= 0.28 && speed[0] <= 0.0);
            ticks += 1;
            assert!(ticks < 100);
        }
        assert_eq!(ticks, RUN + 1);
        // The run is over, the wall is still there to jump off.
        assert_eq!(runner.step(near, press(0.0), ALL).unwrap().1, Move::WallJump);
    }

    #[test]
    fn a_ledge_is_climbed_only_with_jump_held() {
        let mut near = air([0.0, 0.0, 0.0]);
        near.ledge = Some(1.0);
        near.walls[3] = true;
        let on = Input {
            forward: 1.0,
            ..Input::default()
        };
        assert_eq!(flying().step(near, on, ALL), None);
        assert_eq!(flying().step(near, press(0.0), ALL).unwrap().1, Move::Climb);
        let no = Allowed {
            climb: false,
            walls: false,
            ..ALL
        };
        assert_eq!(flying().step(near, press(0.0), no).unwrap().1, Move::Jump);
    }

    #[test]
    fn a_slide_needs_speed_and_wears_off() {
        let ground = |speed| Around {
            grounded: true,
            speed,
            ..Around::default()
        };
        let duck = Input {
            forward: 1.0,
            sneak: true,
            ..Input::default()
        };
        let mut slow = Runner::default();
        assert_eq!(slow.step(ground([0.0, 0.0, 0.118]), duck, ALL), None);
        let mut fast = Runner::default();
        let first = fast.step(ground([0.0, 0.0, 0.28]), duck, ALL).unwrap();
        assert!(first.0[2] > 0.45 && first.1 == Move::Slide);
        let mut last = first.0[2];
        let mut ticks = 0;
        while let Some((speed, _, _)) = fast.step(ground([0.0, 0.0, 0.28]), duck, ALL) {
            assert!(speed[2] <= last);
            last = speed[2];
            ticks += 1;
        }
        assert_eq!(ticks, SLIDE);
    }

    #[test]
    fn a_dash_goes_where_the_keys_go_and_rests() {
        // Looking along +z, left is +x.
        let dash = Input {
            strafe: 1.0,
            dash: true,
            ..Input::default()
        };
        let mut runner = flying();
        let (speed, what, _) = runner.step(air([0.0; 3]), dash, ALL).unwrap();
        assert!(what == Move::Dash && speed[0] > 0.9 && speed[2].abs() < 1e-6);
        assert_eq!(runner.step(air([0.0; 3]), dash, ALL), None);
    }

    #[test]
    fn a_roll_spares_a_house_but_not_a_cliff() {
        // The game hurts from 3 blocks on.
        assert!(rolled(7.0) <= 3.0);
        assert!(rolled(40.0) > 15.0);
        assert_eq!(rolled(1.0), 0.0);
    }

    #[test]
    fn a_lift_is_the_games_jump_for_its_height() {
        // Simulated as the game does: gravity 0.08, drag 0.98.
        for height in [0.6, 1.0, 1.25] {
            let (mut y, mut v) = (0.0, lift(height));
            while v > 0.0 {
                y += v;
                v = (v - 0.08) * 0.98;
            }
            assert!(y >= height && y < height + 0.6, "{height}: {y}");
        }
    }
}
