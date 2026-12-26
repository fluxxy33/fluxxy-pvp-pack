//! What a weapon does, without the game: its style, its combo, who its arc reaches.

use std::f64::consts::PI;

/// A swing hits around its target only with this much of its charge: the point where vanilla lets
/// a sword sweep.
pub const CHARGED: f32 = 0.9;
/// Most enemies a swing hits besides the one aimed at.
pub const MOST_TARGETS: usize = 5;
/// Ticks after a swing within which the next one carries the combo on.
const COMBO_TICKS: u64 = 40;
/// Swings in a combo.
pub const STEPS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Sword,
    Axe,
    Mace,
    Trident,
    Scythe,
}

pub const STYLES: [Style; 5] = [
    Style::Sword,
    Style::Axe,
    Style::Mace,
    Style::Trident,
    Style::Scythe,
];

/// How a swing moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    /// Across, from the weapon's side to the other.
    Slash,
    /// Across, the way back.
    BackSlash,
    /// Straight ahead.
    Thrust,
    /// Down from the weapon's shoulder.
    Chop,
    /// Straight down from above the head.
    Slam,
    /// Up and across from the hip.
    Rise,
    /// Down and across from the shoulder.
    Cut,
    /// All the way round, the body with it.
    Whirl,
    /// Low around the target, then pulled back.
    Hook,
    /// Down from the other shoulder, both hands on it.
    Cleave,
    /// Across like a bat.
    Bash,
    /// Straight up, both hands on it.
    Uppercut,
    /// A jump that lands with the weapon.
    Leap,
    /// Straight ahead with a long step.
    Lunge,
    /// The weapon turns about itself on its way ahead.
    Twirl,
    /// Down into the target from above.
    Stab,
    /// Across at the height of the knees.
    Reap,
    /// Up and across, the way back.
    Harvest,
}

/// How far a swing reaches to each side of the aim, and above and below it, in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arc {
    pub sideways: f64,
    pub upright: f64,
}

impl Style {
    pub fn code(self) -> i32 {
        STYLES.iter().position(|style| *style == self).unwrap_or(0) as i32
    }

    pub fn from_code(code: i32) -> Option<Self> {
        STYLES.get(usize::try_from(code).ok()?).copied()
    }

    pub fn motion(self, step: usize) -> Motion {
        use Motion::*;
        let combo = match self {
            Style::Sword => [Slash, BackSlash, Thrust, Rise, Cut, Whirl],
            Style::Axe => [Chop, BackSlash, Slam, Hook, Cleave, Whirl],
            Style::Mace => [Slam, Bash, Uppercut, Chop, Hook, Leap],
            Style::Trident => [Thrust, Slash, Lunge, Twirl, Stab, Whirl],
            Style::Scythe => [Slash, BackSlash, Reap, Harvest, Cut, Whirl],
        };
        combo[step % STEPS]
    }

    pub fn arc(self, step: usize) -> Arc {
        use Motion::*;
        let (sideways, upright) = match self.motion(step) {
            Whirl | Reap => (80.0, 25.0),
            Slash | BackSlash if self == Style::Scythe => (80.0, 25.0),
            Slash | BackSlash | Bash => (60.0, 25.0),
            Rise | Cut | Harvest => (60.0, 40.0),
            Chop | Cleave | Hook => (45.0, 40.0),
            Slam | Uppercut | Leap | Stab => (30.0, 60.0),
            Thrust | Lunge | Twirl => (15.0, 20.0),
        };
        Arc { sideways, upright }
    }

    /// Ticks the swing's animation lasts.
    pub fn ticks(self) -> f32 {
        match self {
            Style::Sword | Style::Trident => 8.0,
            Style::Scythe => 9.0,
            Style::Axe | Style::Mace => 10.0,
        }
    }

    /// Whether another swing may start `ticks` after this one did. Before that a click leaves it be:
    /// clicked fast, swings would never get past their start.
    pub fn over(self, ticks: u64) -> bool {
        ticks as f32 >= 0.7 * self.ticks()
    }
}

/// A player's place in the combo of the weapon `W` they hold.
#[derive(Clone, Copy, Debug)]
pub struct Combo<W> {
    last: Option<(W, usize, u64)>,
}

impl<W> Default for Combo<W> {
    fn default() -> Self {
        Self::NEW
    }
}

impl<W> Combo<W> {
    pub const NEW: Self = Self { last: None };
}

impl<W: Copy + PartialEq> Combo<W> {
    /// The step of a swing with `weapon` at tick `now`: the next one, or the first after a pause
    /// or with another weapon.
    pub fn swing(&mut self, weapon: W, now: u64) -> usize {
        let step = match self.last {
            Some((last, step, at)) if last == weapon && now.saturating_sub(at) <= COMBO_TICKS => {
                (step + 1) % STEPS
            }
            _ => 0,
        };
        self.last = Some((weapon, step, now));
        step
    }

    /// Takes the server's word for the step just made.
    pub fn correct(&mut self, step: usize) {
        if let Some(last) = &mut self.last {
            last.1 = step % STEPS;
        }
    }
}

/// An entity's box: the middle of its feet, its width and its height.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub feet: [f64; 3],
    pub width: f64,
    pub height: f64,
}

impl Body {
    /// From `eye` to the nearest point of the box.
    pub fn distance(&self, eye: [f64; 3]) -> f64 {
        let half = self.width / 2.0;
        let near = |at: f64, low: f64, high: f64| (low - at).max(at - high).max(0.0);
        let x = near(eye[0], self.feet[0] - half, self.feet[0] + half);
        let y = near(eye[1], self.feet[1], self.feet[1] + self.height);
        let z = near(eye[2], self.feet[2] - half, self.feet[2] + half);
        (x * x + y * y + z * z).sqrt()
    }
}

/// Whether a swing from `eye`, aimed at `yaw` and `pitch` degrees, sweeps through `body`.
pub fn sweeps(eye: [f64; 3], [yaw, pitch]: [f32; 2], arc: Arc, reach: f64, body: &Body) -> bool {
    let known = eye.iter().chain(&body.feet).all(|at| at.is_finite())
        && yaw.is_finite()
        && pitch.is_finite();
    if !known || reach.is_nan() || body.distance(eye) > reach {
        return false;
    }
    let (dx, dz) = (body.feet[0] - eye[0], body.feet[2] - eye[2]);
    let flat = dx.hypot(dz);
    let half = body.width / 2.0;
    // Toe to toe with it there is no side to be on.
    if flat > half {
        let aim = f64::from(yaw).to_radians();
        // Yaw 0 looks south (+z), 90 west (-x).
        let mut turn = (-dx).atan2(dz) - aim;
        turn = (turn + PI).rem_euclid(2.0 * PI) - PI;
        let wide = (half / flat).asin();
        if turn.abs() - wide > arc.sideways.to_radians() {
            return false;
        }
    }
    let ahead = (flat - half).max(0.1);
    let above = (body.feet[1] + body.height - eye[1]).atan2(ahead);
    let below = (body.feet[1] - eye[1]).atan2(ahead);
    let aim = -f64::from(pitch).to_radians();
    let half = arc.upright.to_radians();
    aim - half <= above && aim + half >= below
}

#[cfg(test)]
mod tests {
    use super::*;

    const EYE: [f64; 3] = [0.0, 1.62, 0.0];

    fn zombie(x: f64, z: f64) -> Body {
        Body {
            feet: [x, 0.0, z],
            width: 0.6,
            height: 1.95,
        }
    }

    fn hits(style: Style, step: usize, look: [f32; 2], body: Body) -> bool {
        sweeps(EYE, look, style.arc(step), 3.0, &body)
    }

    #[test]
    fn a_slash_takes_who_is_beside_the_aim_and_nobody_behind() {
        // Facing south.
        assert!(hits(Style::Sword, 0, [0.0, 0.0], zombie(0.0, 2.0)));
        assert!(hits(Style::Sword, 0, [0.0, 0.0], zombie(1.5, 1.5)));
        assert!(hits(Style::Sword, 0, [0.0, 0.0], zombie(-1.5, 1.5)));
        assert!(!hits(Style::Sword, 0, [0.0, 0.0], zombie(0.0, -2.0)));
        assert!(!hits(Style::Sword, 0, [0.0, 0.0], zombie(2.0, -0.5)));
        // The same places turned a quarter: facing west.
        assert!(hits(Style::Sword, 0, [90.0, 0.0], zombie(-2.0, 0.0)));
        assert!(!hits(Style::Sword, 0, [90.0, 0.0], zombie(2.0, 0.0)));
        // Yaw isn't kept within a turn by the game.
        assert!(hits(
            Style::Sword,
            0,
            [360.0 * 5.0 + 179.0, 0.0],
            zombie(0.0, -2.0)
        ));
        assert!(hits(Style::Sword, 0, [-179.0, 0.0], zombie(0.0, -2.0)));
    }

    #[test]
    fn a_thrust_is_narrow_and_a_scythe_wide() {
        let aside = zombie(1.8, 1.2);
        assert!(!hits(Style::Sword, 2, [0.0, 0.0], aside));
        assert!(hits(Style::Sword, 0, [0.0, 0.0], aside));
        let side = zombie(2.4, 0.2);
        assert!(!hits(Style::Sword, 0, [0.0, 0.0], side));
        assert!(hits(Style::Scythe, 0, [0.0, 0.0], side));
    }

    #[test]
    fn never_past_the_reach() {
        // The near face is what counts: 3.0 blocks from the eye, then a hair more.
        assert!(hits(Style::Sword, 0, [0.0, 0.0], zombie(0.0, 3.3)));
        assert!(!hits(Style::Sword, 0, [0.0, 0.0], zombie(0.0, 3.31)));
    }

    #[test]
    fn aiming_up_leaves_the_ground_alone() {
        assert!(!hits(Style::Sword, 0, [0.0, -80.0], zombie(0.0, 2.0)));
        let above = Body {
            feet: [0.0, 3.0, 1.0],
            width: 0.9,
            height: 0.5,
        };
        assert!(hits(Style::Sword, 0, [0.0, -70.0], above));
        assert!(!hits(Style::Sword, 0, [0.0, 0.0], above));
    }

    #[test]
    fn bad_numbers_hit_nobody() {
        assert!(!hits(Style::Sword, 0, [f32::NAN, 0.0], zombie(0.0, 2.0)));
        assert!(!hits(Style::Sword, 0, [0.0, f32::NAN], zombie(0.0, 2.0)));
        assert!(!hits(Style::Sword, 0, [0.0, 0.0], zombie(f64::NAN, 2.0)));
        assert!(!sweeps(
            EYE,
            [0.0; 2],
            Style::Sword.arc(0),
            f64::NAN,
            &zombie(0.0, 2.0)
        ));
    }

    #[test]
    fn a_combo_goes_round_and_starts_over() {
        let mut combo = Combo::default();
        let steps = [0, 13, 26, 39, 52, 65, 78].map(|now| combo.swing('s', now));
        assert_eq!(steps, [0, 1, 2, 3, 4, 5, 0]);
        assert_eq!(combo.swing('a', 85), 0, "another weapon");
        assert_eq!(combo.swing('a', 125), 1, "just in time");
        assert_eq!(combo.swing('a', 166), 0, "too late");
        combo.correct(1);
        assert_eq!(combo.swing('a', 170), 2);
    }

    #[test]
    fn styles_travel_by_code() {
        for style in STYLES {
            assert_eq!(Style::from_code(style.code()), Some(style));
        }
        assert_eq!(Style::from_code(-1), None);
        assert_eq!(Style::from_code(5), None);
    }
}
