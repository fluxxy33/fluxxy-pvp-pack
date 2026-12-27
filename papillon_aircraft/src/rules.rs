//! How each aircraft flies, in plain numbers: blocks, ticks and degrees, with the game's yaw (0 looks
//! to +z, 90 to -x) and pitch (positive looks down).

/// The server kicks a player who has hung in the air for 80 ticks without going down a little.
const LEVEL_TICKS: u32 = 40;
const DIP: f64 = -0.04;
/// Ticks off the ground before a plane counts as flying: a bump on the way is none.
const BUMP: u32 = 5;
/// Ticks a take-off goes up by itself, whatever the pilot looks at.
const CLIMB_OUT: u32 = 40;
const CLIMB: f64 = -12.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Craft {
    #[default]
    Biplane,
    Racer,
    Jet,
    Seaplane,
    Gyrocopter,
    Airship,
}

impl Craft {
    pub const ALL: [Self; 6] = [
        Self::Biplane,
        Self::Racer,
        Self::Jet,
        Self::Seaplane,
        Self::Gyrocopter,
        Self::Airship,
    ];

    pub fn name(self) -> &'static str {
        [
            "biplane",
            "racer",
            "jet",
            "seaplane",
            "gyrocopter",
            "airship",
        ][self as usize]
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|craft| craft.name() == name)
    }

    /// It goes straight up and stands still in the air.
    pub fn hovers(self) -> bool {
        matches!(self, Self::Gyrocopter | Self::Airship)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    Engine,
    Propeller,
    Hull,
    Wings,
    Gyroscope,
    Gear,
}

impl Part {
    pub const ALL: [Self; 6] = [
        Self::Engine,
        Self::Propeller,
        Self::Hull,
        Self::Wings,
        Self::Gyroscope,
        Self::Gear,
    ];

    pub fn name(self) -> &'static str {
        ["engine", "propeller", "hull", "wings", "gyroscope", "gear"][self as usize]
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|part| part.name() == name)
    }
}

/// The parts a plane has been fitted with, a bit each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Parts(pub u8);

impl Parts {
    pub fn has(self, part: Part) -> bool {
        self.0 >> part as u8 & 1 == 1
    }
    pub fn with(self, part: Part) -> Self {
        Self(self.0 | 1 << part as u8)
    }
    pub fn iter(self) -> impl Iterator<Item = Part> {
        Part::ALL.into_iter().filter(move |part| self.has(*part))
    }
}

/// What a plane can do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spec {
    /// Level flight at full throttle, in blocks a tick.
    pub cruise: f64,
    /// A dive goes no faster.
    fastest: f64,
    /// Under this speed the wings carry less than the plane weighs; 0 for one that hovers.
    pub stall: f64,
    /// How much of the speed it lacks it gains in a tick.
    pull: f64,
    /// Straight up, for one that hovers.
    rise: f64,
    /// Degrees a tick, at most.
    turn: f32,
    /// How much of the way to where the pilot wants it the nose goes in a tick.
    steady: f32,
    /// Speed lost in one tick against a wall that breaks the plane.
    breaks: f64,
    /// Sinking speed at touchdown that does.
    drop: f64,
    /// The speed the brakes leave each tick.
    brakes: f64,
    /// How much of a crash the pilot feels.
    hurts: f32,
}

impl Spec {
    pub fn of(craft: Craft, parts: Parts) -> Self {
        let (cruise, stall, pull, rise, turn) = match craft {
            Craft::Biplane => (1.1, 0.45, 0.02, 0.0, 4.0),
            Craft::Racer => (1.6, 0.6, 0.02, 0.0, 5.0),
            Craft::Jet => (2.4, 0.85, 0.014, 0.0, 3.5),
            Craft::Seaplane => (1.0, 0.42, 0.018, 0.0, 3.5),
            Craft::Gyrocopter => (0.8, 0.0, 0.04, 0.35, 6.0),
            Craft::Airship => (0.5, 0.0, 0.02, 0.2, 2.5),
        };
        let or = |part, with: f64, without: f64| if parts.has(part) { with } else { without };
        let engine = or(Part::Engine, 1.25, 1.0);
        let steady = parts.has(Part::Gyroscope);
        Self {
            cruise: cruise * engine,
            fastest: cruise * engine * 1.45,
            stall: stall * or(Part::Wings, 0.75, 1.0),
            pull: pull * or(Part::Propeller, 1.7, 1.0),
            rise: rise * or(Part::Wings, 1.4, 1.0),
            turn: if steady { turn * 1.4 } else { turn },
            steady: if steady { 0.2 } else { 0.12 },
            breaks: or(Part::Hull, 0.7, 0.4),
            drop: or(Part::Gear, 0.8, 0.4),
            brakes: or(Part::Gear, 0.82, 0.92),
            hurts: if parts.has(Part::Hull) { 0.5 } else { 1.0 },
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Keys {
    pub faster: bool,
    pub slower: bool,
    pub left: bool,
    pub right: bool,
    /// Off the ground, or higher.
    pub up: bool,
    /// Lower, for one that hovers.
    pub down: bool,
}

/// What the HUD says of a flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hint {
    Throttle,
    Faster,
    TakeOff,
    Lift,
    Stall,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane {
    pub spec: Spec,
    pub yaw: f32,
    pub pitch: f32,
    /// Positive leans right.
    pub roll: f32,
    /// 0 to 1; it stays where the keys left it.
    pub throttle: f64,
    /// Along the nose.
    pub speed: f64,
    /// How fast it falls for want of lift.
    sink: f64,
    /// How fast it goes straight up, for one that hovers.
    rise: f64,
    /// Ticks since it last touched the ground.
    air: u32,
    /// Ticks left of a take-off.
    climb: u32,
    /// Ticks since it last went down.
    level: u32,
    /// The move asked for last tick.
    asked: [f64; 3],
}

/// `to - from` the short way round.
pub fn turn(from: f32, to: f32) -> f32 {
    (to - from + 180.0).rem_euclid(360.0) - 180.0
}

fn across(v: [f64; 3]) -> f64 {
    v[0].hypot(v[2])
}

/// The way `yaw` and `pitch` look.
pub fn heading(yaw: f32, pitch: f32) -> [f64; 3] {
    let (yaw, pitch) = (f64::from(yaw).to_radians(), f64::from(pitch).to_radians());
    [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ]
}

impl Plane {
    pub fn facing(yaw: f32, spec: Spec) -> Self {
        Self {
            spec,
            yaw,
            pitch: 0.0,
            roll: 0.0,
            throttle: 0.0,
            speed: 0.0,
            sink: 0.0,
            rise: 0.0,
            air: 0,
            climb: 0,
            level: 0,
            asked: [0.0; 3],
        }
    }

    /// On its wheels or floats, as far as the pilot can tell.
    pub fn grounded(&self) -> bool {
        self.air < BUMP
    }

    pub fn hint(&self) -> Option<Hint> {
        let ready = self.speed > self.spec.stall * 1.1;
        match (self.grounded(), self.spec.stall == 0.0) {
            (true, true) => Some(Hint::Lift),
            (true, false) if ready => Some(Hint::TakeOff),
            (true, false) if self.throttle < 0.7 => Some(Hint::Throttle),
            (true, false) => Some(Hint::Faster),
            (false, false) if self.speed < self.spec.stall => Some(Hint::Stall),
            _ => None,
        }
    }

    /// The damage of a crash that took `lost` speed, 0 when the plane holds up to `breaks`.
    fn crash(&self, lost: f64, breaks: f64) -> f32 {
        if lost < breaks {
            return 0.0;
        }
        ((3.0 + (lost - breaks) * 20.0) as f32).min(20.0) * self.spec.hurts
    }

    /// What the last move cost: `moved` is where it really got to. Above 0 the plane is wrecked.
    pub fn hit(&mut self, moved: [f64; 3]) -> f32 {
        // What is left of a move says how near the obstacle was, not how hard the knock: all of
        // the speed that way is lost. More than was asked for, a piston or the server did.
        let stopped = [0, 1, 2].map(|i| {
            let (asked, moved) = (self.asked[i].abs(), moved[i] * self.asked[i].signum());
            if moved < asked - 1e-3 { asked } else { 0.0 }
        });
        let wall = across(stopped);
        if wall > 0.0 {
            self.speed = self
                .speed
                .min((across(self.asked).powi(2) - wall * wall).max(0.0).sqrt());
        }
        // Lifted, it was not stopped.
        let drop = if self.asked[1] < 0.0 { stopped[1] } else { 0.0 };
        if drop > 0.0 {
            self.sink = 0.0;
        }
        self.crash(wall, self.spec.breaks)
            .max(self.crash(drop, self.spec.drop))
    }

    /// One tick at the controls, the pilot looking at `look` (yaw and pitch). The move to make.
    /// On the ground the keys steer; in the air the nose follows the look.
    pub fn fly(&mut self, keys: Keys, look: [f32; 2], on_ground: bool) -> [f64; 3] {
        self.air = if on_ground { 0 } else { self.air + 1 };
        let change = f64::from(u8::from(keys.faster)) - f64::from(u8::from(keys.slower));
        self.throttle = (self.throttle + change * 0.03).clamp(0.0, 1.0);
        let step = if self.spec.stall == 0.0 {
            self.hover(keys, look, on_ground)
        } else {
            self.wings(keys, look, on_ground)
        };
        self.asked = self.never_still(step);
        self.asked
    }

    /// Turns `wanted` degrees at most, leaning into it. `grip` is how well the controls answer.
    fn steer(&mut self, wanted: f32, grip: f32, lean: f32) {
        let turned = wanted.clamp(-self.spec.turn, self.spec.turn) * grip;
        self.yaw = turn(0.0, self.yaw + turned);
        self.roll += (turned * lean - self.roll) * 0.15;
    }

    fn wings(&mut self, keys: Keys, look: [f32; 2], on_ground: bool) -> [f64; 3] {
        let stall = self.spec.stall;
        let lift = (self.speed / stall).powi(2).min(1.0);
        let side = f32::from(u8::from(keys.right)) - f32::from(u8::from(keys.left));
        let (looks_up, enough) = (look[1] < -8.0, self.speed > stall * 1.1);

        if self.grounded() {
            // The wheels need to roll, and hold better slowly.
            let grip = (self.speed / 0.15).min(1.0) * (1.0 - 0.7 * (self.speed / stall).min(1.0));
            self.steer(side * 3.0, grip as f32, 0.0);
            if on_ground && enough && (keys.up || looks_up) {
                (self.climb, self.air) = (CLIMB_OUT, BUMP);
            }
        } else {
            // A take-off holds its heading, for half of it, then hands the plane over little by little.
            let mine = (1.0 - 2.0 * self.climb as f32 / CLIMB_OUT as f32).max(0.0);
            let to = turn(self.yaw, look[0] + side * 40.0) * self.spec.steady;
            self.steer(to, mine * (self.speed / stall).min(1.0) as f32, 10.0);
        }

        let nose = if self.grounded() {
            0.0
        } else {
            let look = f64::from(look[1].clamp(-55.0, 80.0));
            let look = if keys.up { look.min(-25.0) } else { look };
            let wanted = if self.climb > 0 { CLIMB } else { look };
            // Without lift the nose drops, whatever the pilot wants.
            (wanted * lift + 35.0 * (1.0 - lift)) as f32
        };
        self.pitch += ((nose - self.pitch) * self.spec.steady).clamp(-3.0, 3.0);
        self.climb = self.climb.saturating_sub(1);

        self.speed += (self.throttle * self.spec.cruise - self.speed) * self.spec.pull;
        if !on_ground {
            self.speed += f64::from(self.pitch).to_radians().sin() * 0.022;
        } else if keys.slower {
            self.speed *= self.spec.brakes;
        }
        self.speed = self.speed.clamp(0.0, self.spec.fastest);

        self.sink = (self.sink + 0.06 * (1.0 - lift)) * 0.94;
        let mut step = heading(self.yaw, self.pitch).map(|v| v * self.speed);
        step[1] -= self.sink;
        if self.climb > 0 {
            // Off the runway at once, not when the nose has come up.
            step[1] = step[1].max(0.08);
        } else if on_ground && step[1] < 0.05 {
            // Pressed on the ground, so the next tick knows of it.
            step[1] = -0.08;
            self.sink = 0.0;
        }
        step
    }

    fn hover(&mut self, keys: Keys, look: [f32; 2], on_ground: bool) -> [f64; 3] {
        let side = f32::from(u8::from(keys.right)) - f32::from(u8::from(keys.left));
        if !self.grounded() {
            let to = turn(self.yaw, look[0] + side * 40.0) * self.spec.steady;
            self.steer(to, 1.0, 4.0);
        }
        let wanted = if self.grounded() { 0.0 } else { self.throttle };
        self.speed += (wanted * self.spec.cruise - self.speed) * self.spec.pull;
        // The nose dips as it gathers way.
        let nose = (self.speed / self.spec.cruise * 10.0) as f32;
        self.pitch += (nose - self.pitch) * 0.1;
        let up = f64::from(u8::from(keys.up)) - f64::from(u8::from(keys.down));
        self.rise += (up * self.spec.rise - self.rise) * 0.12;
        let mut step = heading(self.yaw, 0.0).map(|v| v * self.speed);
        step[1] = self.rise;
        if on_ground && !keys.up {
            step[1] = -0.08;
            self.rise = 0.0;
        }
        step
    }

    fn never_still(&mut self, mut step: [f64; 3]) -> [f64; 3] {
        self.level = if step[1] < -0.03125 {
            0
        } else {
            self.level + 1
        };
        if self.level > LEVEL_TICKS && step[1] < 0.2 {
            step[1] = DIP;
            self.level = 0;
        }
        step
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Keys = Keys {
        faster: false,
        slower: false,
        left: false,
        right: false,
        up: false,
        down: false,
    };
    const FULL: Keys = Keys {
        faster: true,
        ..NONE
    };
    const BRAKE: Keys = Keys {
        slower: true,
        ..NONE
    };

    fn biplane(yaw: f32) -> Plane {
        fitted(Craft::Biplane, yaw, &[])
    }

    fn fitted(craft: Craft, yaw: f32, parts: &[Part]) -> Plane {
        let parts = parts
            .iter()
            .fold(Parts::default(), |all, part| all.with(*part));
        Plane::facing(yaw, Spec::of(craft, parts))
    }

    /// Flies over flat ground at 0 until `done`, and where it got to.
    fn fly(
        plane: &mut Plane,
        at: &mut [f64; 3],
        keys: Keys,
        look: [f32; 2],
        ticks: usize,
    ) -> Vec<f64> {
        let mut heights = Vec::new();
        for _ in 0..ticks {
            let ground = at[1] <= 0.0;
            let step = plane.fly(keys, look, ground);
            let before = *at;
            for i in 0..3 {
                at[i] += step[i];
            }
            at[1] = at[1].max(0.0);
            let moved = [0, 1, 2].map(|i| at[i] - before[i]);
            assert_eq!(plane.hit(moved), 0.0, "crashed at {at:?}");
            heights.push(at[1]);
        }
        heights
    }

    #[test]
    fn it_takes_off_climbs_and_flies_level() {
        let (mut plane, mut at) = (biplane(0.0), [0.0; 3]);
        // Not from a standstill, however far up the pilot looks.
        fly(&mut plane, &mut at, FULL, [0.0, -30.0], 15);
        assert_eq!(at[1], 0.0);
        fly(&mut plane, &mut at, FULL, [0.0, -30.0], 200);
        assert!(at[1] > 40.0 && at[2] > 60.0, "{at:?}");
        fly(&mut plane, &mut at, FULL, [0.0, 0.0], 100);
        let cruise = fly(&mut plane, &mut at, FULL, [0.0, 0.0], 200);
        assert!((cruise[199] - cruise[0]).abs() < 1.0, "{cruise:?}");
        assert!((plane.speed - 1.1).abs() < 0.05, "{}", plane.speed);
        // A steep climb spends the speed, a dive gives it back, within bounds.
        fly(&mut plane, &mut at, FULL, [0.0, -55.0], 100);
        assert!(plane.speed < 0.8, "{}", plane.speed);
    }

    #[test]
    fn level_flight_never_looks_like_hovering() {
        let (mut plane, mut at) = (biplane(0.0), [0.0, 200.0, 0.0]);
        (plane.speed, plane.throttle) = (1.1, 1.0);
        let heights = fly(&mut plane, &mut at, FULL, [0.0, 0.0], 400);
        let mut held = 0;
        for pair in heights.windows(2) {
            // The server's own test for going down.
            held = if pair[1] - pair[0] < -0.03125 {
                0
            } else {
                held + 1
            };
            assert!(held < 80);
        }
    }

    #[test]
    fn it_stalls_without_speed_and_glides_down() {
        let (mut plane, mut at) = (biplane(0.0), [0.0, 300.0, 0.0]);
        (plane.speed, plane.throttle) = (0.6, 0.0);
        // Nose held up, no engine: it loses its speed, then height.
        fly(&mut plane, &mut at, Keys::default(), [0.0, -40.0], 200);
        assert!(at[1] < 290.0, "{at:?}");
        assert!(plane.pitch > 0.0, "{}", plane.pitch);
    }

    #[test]
    fn it_turns_towards_the_look_the_short_way_and_leans_into_it() {
        let (mut plane, mut at) = (biplane(170.0), [0.0, 200.0, 0.0]);
        (plane.speed, plane.throttle) = (1.1, 1.0);
        fly(&mut plane, &mut at, FULL, [-170.0, 0.0], 5);
        assert!(plane.roll > 2.0, "{}", plane.roll);
        fly(&mut plane, &mut at, FULL, [-170.0, 0.0], 95);
        assert!(turn(plane.yaw, -170.0).abs() < 1.0, "{}", plane.yaw);
        // Parked, it doesn't spin with the pilot's head.
        let mut parked = biplane(0.0);
        parked.fly(Keys::default(), [90.0, 0.0], true);
        assert_eq!(parked.yaw, 0.0);
    }

    #[test]
    fn a_knock_is_as_hard_however_near_the_obstacle_was() {
        for (asked, wrecked) in [
            ([0.0, -2.0, 0.6], true),
            ([1.5, 0.0, 0.0], true),
            ([0.0, -0.1, 0.6], false),
        ] {
            for left in [0.0, 0.3, 0.6, 0.95] {
                let mut plane = Plane::facing(0.0, Spec::of(Craft::Jet, Parts::default()));
                plane.asked = asked;
                let stopped = usize::from(asked[1] < 0.0);
                let mut moved = asked;
                moved[stopped] *= left;
                assert_eq!(
                    plane.hit(moved) > 0.0,
                    wrecked,
                    "{asked:?} with {left} left"
                );
            }
        }
    }

    #[test]
    fn a_soft_landing_holds_and_a_wall_or_a_dive_wrecks_it() {
        let (mut plane, mut at) = (biplane(0.0), [0.0, 6.0, 0.0]);
        (plane.speed, plane.throttle) = (0.7, 0.3);
        fly(&mut plane, &mut at, BRAKE, [0.0, 10.0], 300);
        assert_eq!(at[1], 0.0);
        assert!(plane.speed < 0.02, "{}", plane.speed);

        let mut fast = biplane(0.0);
        (fast.speed, fast.throttle) = (1.1, 1.0);
        fast.fly(FULL, [0.0, 0.0], false);
        assert!(fast.hit([0.0, 0.0, 0.1]) > 10.0);
        // Rolling slowly into the same wall only stops it.
        let mut slow = biplane(0.0);
        slow.speed = 0.2;
        slow.fly(Keys::default(), [0.0, 0.0], true);
        assert_eq!(slow.hit([0.0, 0.0, 0.0]), 0.0);
        assert_eq!(slow.speed, 0.0);

        // Nor does a slab on the way, which lifts it.
        let mut rolling = biplane(0.0);
        rolling.speed = 0.3;
        let step = rolling.fly(FULL, [0.0, 0.0], true);
        assert_eq!(rolling.hit([step[0], 0.5, step[2]]), 0.0);

        let mut dive = biplane(0.0);
        (dive.speed, dive.pitch) = (1.5, 70.0);
        let step = dive.fly(FULL, [0.0, 70.0], false);
        assert!(dive.hit([step[0], step[1] / 10.0, step[2]]) > 10.0);
    }

    #[test]
    fn it_flies_where_the_game_looks() {
        for (yaw, pitch, to) in [
            (0.0, 0.0, [0.0, 0.0, 1.0]),
            (90.0, 0.0, [-1.0, 0.0, 0.0]),
            (0.0, -90.0, [0.0, 1.0, 0.0]),
        ] {
            let got = heading(yaw, pitch);
            assert!((0..3).all(|i| (got[i] - to[i]).abs() < 1e-6), "{got:?}");
        }
    }

    /// Blocks rolled before `craft` is off the ground, and how far it strayed to a side.
    fn take_off(craft: Craft, parts: &[Part], look: [f32; 2]) -> (f64, f64) {
        let (mut plane, mut at) = (fitted(craft, 0.0, parts), [0.0; 3]);
        let keys = Keys { up: true, ..FULL };
        for _ in 0..1000 {
            fly(&mut plane, &mut at, keys, look, 1);
            if at[1] > 0.0 {
                let from = at;
                // It keeps climbing, and straight ahead, wherever the pilot looks.
                let heights = fly(&mut plane, &mut at, FULL, look, 35);
                assert!(heights.is_sorted() && at[1] > 2.0, "{craft:?} {heights:?}");
                return (from[2], at[0].abs());
            }
        }
        panic!("{craft:?} never takes off");
    }

    #[test]
    fn a_take_off_is_straight_wherever_the_pilot_looks() {
        for craft in Craft::ALL.into_iter().filter(|craft| !craft.hovers()) {
            for look in [[0.0, 0.0], [60.0, 50.0], [-90.0, -40.0]] {
                let (run, strayed) = take_off(craft, &[], look);
                assert!((5.0..90.0).contains(&run), "{craft:?} runs {run}");
                assert!(strayed < 6.0, "{craft:?} strays {strayed}");
            }
        }
    }

    #[test]
    fn a_bump_on_the_runway_does_not_tip_the_plane() {
        let mut plane = biplane(0.0);
        (plane.speed, plane.throttle) = (0.4, 1.0);
        for tick in 0..40 {
            plane.fly(FULL, [0.0, 0.0], tick % 4 != 0);
            assert_eq!((plane.pitch, plane.yaw), (0.0, 0.0));
        }
    }

    #[test]
    fn keys_steer_on_the_ground_and_the_look_does_not() {
        let mut taxi = biplane(0.0);
        (taxi.speed, taxi.throttle) = (0.2, 0.2);
        taxi.fly(NONE, [90.0, 0.0], true);
        assert_eq!(taxi.yaw, 0.0);
        taxi.fly(
            Keys {
                right: true,
                ..NONE
            },
            [0.0, 0.0],
            true,
        );
        assert!(taxi.yaw > 0.5, "{}", taxi.yaw);
    }

    #[test]
    fn those_that_hover_go_straight_up_stay_there_and_come_down_softly() {
        for craft in Craft::ALL.into_iter().filter(|craft| craft.hovers()) {
            let (mut plane, mut at) = (fitted(craft, 0.0, &[]), [0.0; 3]);
            let lift = Keys { up: true, ..NONE };
            fly(&mut plane, &mut at, lift, [0.0, 0.0], 100);
            assert!(at[1] > 10.0 && at[2] == 0.0, "{craft:?} {at:?}");
            fly(&mut plane, &mut at, NONE, [0.0, 0.0], 40);
            let height = at[1];
            fly(&mut plane, &mut at, NONE, [0.0, 0.0], 200);
            assert!((at[1] - height).abs() < 0.5, "{craft:?} {height} {at:?}");
            fly(&mut plane, &mut at, FULL, [0.0, 0.0], 200);
            assert!(at[2] > 30.0, "{craft:?} {at:?}");
            let lower = Keys {
                down: true,
                ..BRAKE
            };
            fly(&mut plane, &mut at, lower, [0.0, 0.0], 400);
            assert!(at[1] == 0.0 && plane.speed < 0.05, "{craft:?} {at:?}");
        }
    }

    #[test]
    fn each_part_does_its_own_thing() {
        let run = |parts: &[Part]| take_off(Craft::Racer, parts, [0.0, 0.0]).0;
        let bare = run(&[]);
        assert!(run(&[Part::Wings]) < bare * 0.8);
        assert!(run(&[Part::Propeller]) < bare * 0.8);
        let cruise = |parts: &[Part]| {
            let (mut plane, mut at) = (fitted(Craft::Biplane, 0.0, parts), [0.0, 200.0, 0.0]);
            (plane.speed, plane.throttle) = (1.0, 1.0);
            fly(&mut plane, &mut at, FULL, [0.0, 0.0], 400);
            plane.speed
        };
        assert!(cruise(&[Part::Engine]) > cruise(&[]) * 1.2);
        let turned = |parts: &[Part]| {
            let (mut plane, mut at) = (fitted(Craft::Biplane, 0.0, parts), [0.0, 200.0, 0.0]);
            (plane.speed, plane.throttle) = (1.1, 1.0);
            fly(&mut plane, &mut at, FULL, [170.0, 0.0], 20);
            plane.yaw
        };
        assert!(turned(&[Part::Gyroscope]) > turned(&[]) * 1.3);
        // Half a block a tick into a wall, and onto the ground.
        let wall = |parts: &[Part]| {
            let mut plane = fitted(Craft::Biplane, 0.0, parts);
            plane.speed = 0.5;
            plane.fly(NONE, [0.0, 0.0], true);
            plane.hit([0.0; 3])
        };
        assert!(wall(&[]) > 0.0 && wall(&[Part::Hull]) == 0.0);
        let drop = |parts: &[Part]| {
            let mut plane = fitted(Craft::Biplane, 0.0, parts);
            (plane.speed, plane.pitch, plane.air) = (0.6, 60.0, 50);
            let [x, _, z] = plane.fly(NONE, [0.0, 60.0], false);
            plane.hit([x, 0.0, z])
        };
        assert!(drop(&[]) > 0.0 && drop(&[Part::Gear]) == 0.0);
    }

    #[test]
    fn names_and_bits_come_back_as_they_were() {
        for craft in Craft::ALL {
            assert_eq!(Craft::named(craft.name()), Some(craft));
        }
        let some = Parts::default()
            .with(Part::Hull)
            .with(Part::Gear)
            .with(Part::Hull);
        assert_eq!(some.iter().collect::<Vec<_>>(), [Part::Hull, Part::Gear]);
        assert!(
            Part::ALL
                .iter()
                .all(|part| Part::named(part.name()) == Some(*part))
        );
    }
}
