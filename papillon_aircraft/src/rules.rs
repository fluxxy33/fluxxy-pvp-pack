//! How the biplane flies, in plain numbers: blocks, ticks and degrees, with the game's yaw (0 looks
//! to +z, 90 to -x) and pitch (positive looks down).

/// Level flight at full throttle, in blocks a tick: 22 blocks a second.
pub const CRUISE: f64 = 1.1;
/// A dive goes no faster.
const FASTEST: f64 = 1.6;
/// Under this speed the wings carry less than the plane weighs.
pub const STALL: f64 = 0.45;
/// Speed lost in one tick against a wall, or sinking speed at touchdown, that breaks the plane.
const BREAKS: f64 = 0.4;
/// The server kicks a player who has hung in the air for 80 ticks without going down a little.
const LEVEL_TICKS: u32 = 40;
const DIP: f64 = -0.04;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Keys {
    pub faster: bool,
    pub slower: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plane {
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

/// The damage of a crash that took `lost` speed, 0 when the plane holds.
fn crash(lost: f64) -> f32 {
    if lost < BREAKS {
        return 0.0;
    }
    ((3.0 + (lost - BREAKS) * 20.0) as f32).min(20.0)
}

impl Plane {
    pub fn facing(yaw: f32) -> Self {
        Self {
            yaw,
            ..Self::default()
        }
    }

    /// What the last move cost: `moved` is where it really got to. Above 0 the plane is wrecked.
    pub fn hit(&mut self, moved: [f64; 3]) -> f32 {
        let (wanted, got) = (across(self.asked), across(moved));
        let landed = self.asked[1] < 0.0 && moved[1] > self.asked[1] + 1e-3;
        // Up a slab, or lifted: only the fall that was stopped counts.
        let drop = if landed {
            moved[1].min(0.0) - self.asked[1]
        } else {
            0.0
        };
        if landed {
            self.sink = 0.0;
        }
        // The server or a piston may have moved the player on: only a loss counts.
        let lost = (wanted - got).max(0.0);
        if lost > 1e-3 {
            self.speed = self.speed.min(got);
        }
        crash(lost.max(drop))
    }

    /// One tick at the controls: the nose follows `look` (yaw and pitch). The move to make.
    pub fn fly(&mut self, keys: Keys, look: [f32; 2], on_ground: bool) -> [f64; 3] {
        let change = f64::from(u8::from(keys.faster)) - f64::from(u8::from(keys.slower));
        self.throttle = (self.throttle + change * 0.03).clamp(0.0, 1.0);
        let lift = (self.speed / STALL).powi(2).min(1.0);

        // The rudder needs air over it, the wheels need to roll.
        let grip = (self.speed / STALL).min(1.0) as f32;
        let turned = (turn(self.yaw, look[0]) * 0.12).clamp(-4.0, 4.0) * grip;
        self.yaw = turn(0.0, self.yaw + turned);
        let lean = if on_ground { 0.0 } else { turned * 10.0 };
        self.roll += (lean - self.roll) * 0.15;

        let rolling = on_ground && (lift < 1.0 || look[1] >= 0.0);
        let nose = if rolling {
            0.0
        } else {
            // Without lift the nose drops, whatever the pilot wants.
            let wanted = f64::from(look[1].clamp(-55.0, 80.0));
            (wanted * lift + 60.0 * (1.0 - lift)) as f32
        };
        self.pitch += ((nose - self.pitch) * 0.12).clamp(-3.0, 3.0);

        self.speed += (self.throttle * CRUISE - self.speed) * 0.02;
        if !on_ground {
            self.speed += f64::from(self.pitch).to_radians().sin() * 0.022;
        } else if keys.slower {
            self.speed *= 0.92;
        }
        self.speed = self.speed.clamp(0.0, FASTEST);

        self.sink = (self.sink + 0.06 * (1.0 - lift)) * 0.94;
        let mut step = heading(self.yaw, self.pitch).map(|v| v * self.speed);
        step[1] -= self.sink;
        if on_ground && step[1] < 0.05 {
            // Pressed on the ground, so the next tick knows of it.
            step[1] = -0.08;
            self.sink = 0.0;
        }
        self.level = if step[1] < -0.03125 {
            0
        } else {
            self.level + 1
        };
        if self.level > LEVEL_TICKS && step[1] < 0.2 {
            step[1] = DIP;
            self.level = 0;
        }
        self.asked = step;
        step
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: Keys = Keys {
        faster: true,
        slower: false,
    };
    const BRAKE: Keys = Keys {
        faster: false,
        slower: true,
    };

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
        let (mut plane, mut at) = (Plane::facing(0.0), [0.0; 3]);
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
        let (mut plane, mut at) = (Plane::facing(0.0), [0.0, 200.0, 0.0]);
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
        let (mut plane, mut at) = (Plane::facing(0.0), [0.0, 300.0, 0.0]);
        (plane.speed, plane.throttle) = (0.6, 0.0);
        // Nose held up, no engine: it loses its speed, then height.
        fly(&mut plane, &mut at, Keys::default(), [0.0, -40.0], 200);
        assert!(at[1] < 290.0, "{at:?}");
        assert!(plane.pitch > 0.0, "{}", plane.pitch);
    }

    #[test]
    fn it_turns_towards_the_look_the_short_way_and_leans_into_it() {
        let (mut plane, mut at) = (Plane::facing(170.0), [0.0, 200.0, 0.0]);
        (plane.speed, plane.throttle) = (1.1, 1.0);
        fly(&mut plane, &mut at, FULL, [-170.0, 0.0], 5);
        assert!(plane.roll > 2.0, "{}", plane.roll);
        fly(&mut plane, &mut at, FULL, [-170.0, 0.0], 95);
        assert!(turn(plane.yaw, -170.0).abs() < 1.0, "{}", plane.yaw);
        // Parked, it doesn't spin with the pilot's head.
        let mut parked = Plane::facing(0.0);
        parked.fly(Keys::default(), [90.0, 0.0], true);
        assert_eq!(parked.yaw, 0.0);
    }

    #[test]
    fn a_soft_landing_holds_and_a_wall_or_a_dive_wrecks_it() {
        let (mut plane, mut at) = (Plane::facing(0.0), [0.0, 6.0, 0.0]);
        (plane.speed, plane.throttle) = (0.7, 0.3);
        fly(&mut plane, &mut at, BRAKE, [0.0, 10.0], 300);
        assert_eq!(at[1], 0.0);
        assert!(plane.speed < 0.02, "{}", plane.speed);

        let mut fast = Plane::facing(0.0);
        (fast.speed, fast.throttle) = (1.1, 1.0);
        fast.fly(FULL, [0.0, 0.0], false);
        assert!(fast.hit([0.0, 0.0, 0.1]) > 10.0);
        // Rolling slowly into the same wall only stops it.
        let mut slow = Plane::facing(0.0);
        slow.speed = 0.2;
        slow.fly(Keys::default(), [0.0, 0.0], true);
        assert_eq!(slow.hit([0.0, 0.0, 0.0]), 0.0);
        assert_eq!(slow.speed, 0.0);

        // Nor does a slab on the way, which lifts it.
        let mut rolling = Plane::facing(0.0);
        rolling.speed = 0.3;
        let step = rolling.fly(FULL, [0.0, 0.0], true);
        assert_eq!(rolling.hit([step[0], 0.5, step[2]]), 0.0);

        let mut dive = Plane::facing(0.0);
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
}
