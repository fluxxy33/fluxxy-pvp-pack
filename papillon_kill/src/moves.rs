//! The animations: where a body and its limbs are at each moment of each.

use std::f32::consts::TAU;

/// An arm or a leg, in degrees: forwards, out to its side, and its elbow or knee closed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Limb {
    pub forward: f32,
    pub out: f32,
    pub bend: f32,
}

/// A body: texels and degrees. Right first in each pair.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Its lowest point over the ground.
    pub up: f32,
    /// To its left, and backwards.
    pub slide: [f32; 2],
    /// Leaning forwards, then turned about the vertical, then tipped to a side.
    pub turn: [f32; 3],
    pub size: [f32; 3],
    /// The chest bowed forwards from the waist.
    pub bow: f32,
    /// The head nodding, turned and tilted.
    pub head: [f32; 3],
    pub arms: [Limb; 2],
    pub legs: [Limb; 2],
}

const STANDING: Pose = Pose {
    up: 0.0,
    slide: [0.0; 2],
    turn: [0.0; 3],
    size: [1.0; 3],
    bow: 0.0,
    head: [0.0; 3],
    arms: [limb(0.0, 0.0, 0.0); 2],
    legs: [limb(0.0, 0.0, 0.0); 2],
};

const fn limb(forward: f32, out: f32, bend: f32) -> Limb {
    Limb { forward, out, bend }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Backflip,
    Frontflip,
    Tornado,
    Rocket,
    Pancake,
    Balloon,
    Knees,
    Disco,
    Angel,
    Shutdown,
    Cartwheel,
    Puppet,
    Helicopter,
    Headspin,
    Drill,
    Lotus,
    Butterfly,
    Dab,
    Timber,
    Shrink,
    Superman,
    Shock,
    Ragdoll,
    Matrix,
    Melt,
    Glitch,
    Voodoo,
    Dragged,
    Fireworks,
    BlackHole,
    Meteor,
    Moonwalk,
    Worm,
    Floss,
    Ballerina,
    Zombie,
    Bouncy,
    Frozen,
    Swim,
    Possessed,
    SpinningTop,
    Salute,
    Thunder,
    JumpingJacks,
}

use Move::*;
pub const ALL: [Move; 44] = [
    Backflip,
    Frontflip,
    Tornado,
    Rocket,
    Pancake,
    Balloon,
    Knees,
    Disco,
    Angel,
    Shutdown,
    Cartwheel,
    Puppet,
    Helicopter,
    Headspin,
    Drill,
    Lotus,
    Butterfly,
    Dab,
    Timber,
    Shrink,
    Superman,
    Shock,
    Ragdoll,
    Matrix,
    Melt,
    Glitch,
    Voodoo,
    Dragged,
    Fireworks,
    BlackHole,
    Meteor,
    Moonwalk,
    Worm,
    Floss,
    Ballerina,
    Zombie,
    Bouncy,
    Frozen,
    Swim,
    Possessed,
    SpinningTop,
    Salute,
    Thunder,
    JumpingJacks,
];

/// From 0 at `from` to 1 at `to`, eased at both ends.
pub fn ease(t: f32, from: f32, to: f32) -> f32 {
    let t = ((t - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A jump's height from `from` to `to`: 1 at its top.
fn hop(t: f32, from: f32, to: f32) -> f32 {
    let t = ((t - from) / (to - from)).clamp(0.0, 1.0);
    4.0 * t * (1.0 - t)
}

/// A fall that speeds up from `from` until it lands at `to`, then bounces once.
fn fall(t: f32, from: f32, to: f32) -> f32 {
    let u = ((t - from) / (to - from)).clamp(0.0, 1.0);
    u * u - 0.12 * hop(t, to, to + 0.12)
}

fn wave(t: f32, turns: f32) -> f32 {
    (t * turns * TAU).sin()
}

/// The body in `play` at `t`, 0 to 1. The game removes a dead body two thirds of the way.
pub fn pose(play: Move, t: f32) -> Pose {
    let mut p = STANDING;
    match play {
        Backflip => {
            let (spin, tuck) = (ease(t, 0.05, 0.42), hop(t, 0.05, 0.42));
            p.up = 26.0 * tuck;
            p.turn[0] = -360.0 * spin - 90.0 * fall(t, 0.42, 0.6);
            p.arms = [limb(150.0 * tuck, 15.0, 0.0); 2];
            p.legs = [limb(80.0 * tuck, 0.0, 100.0 * tuck); 2];
        }
        Frontflip => {
            let (spin, tuck) = (ease(t, 0.05, 0.5), hop(t, 0.05, 0.5));
            p.up = 24.0 * tuck;
            p.slide[1] = -26.0 * spin;
            p.turn[0] = 450.0 * spin;
            p.arms = [limb(170.0 * spin, 20.0 * tuck, 60.0 * tuck); 2];
            p.legs = [limb(90.0 * tuck, 0.0, 110.0 * tuck); 2];
        }
        Tornado => {
            p.up = 40.0 * ease(t, 0.25, 1.0);
            p.turn[1] = 2160.0 * t * t;
            p.size = [1.0 - 0.9 * ease(t, 0.45, 1.0); 3];
            p.arms = [limb(0.0, 90.0 * ease(t, 0.0, 0.2), 0.0); 2];
            p.legs = [limb(0.0, 12.0 * ease(t, 0.0, 0.2), 0.0); 2];
        }
        Rocket => {
            let (crouch, off) = (hop(t, 0.0, 0.34), ease(t, 0.28, 1.0));
            p.up = 190.0 * off * off;
            p.slide[0] = 0.8 * wave(t, 18.0) * crouch;
            p.turn[1] = 540.0 * off * off;
            p.head[0] = -35.0 * ease(t, 0.2, 0.34);
            p.arms = [limb(-20.0 * crouch, 10.0, 25.0 * crouch); 2];
            p.legs = [limb(65.0 * crouch, 4.0, 130.0 * crouch); 2];
        }
        Pancake => {
            let flat = fall(t, 0.06, 0.2);
            p.size = [1.0 + 0.7 * flat, 1.0 - 0.93 * flat, 1.0 + 0.7 * flat];
            p.arms = [limb(0.0, 60.0 * flat, 0.0); 2];
            p.legs = [limb(0.0, 20.0 * flat, 0.0); 2];
        }
        Balloon => {
            let (air, burst) = (ease(t, 0.0, 0.5), ease(t, 0.55, 0.62));
            p.up = 24.0 * ease(t, 0.1, 0.55);
            p.turn[2] = 8.0 * wave(t, 2.5) * air;
            p.size = [(1.0 + 0.7 * air + 0.5 * hop(t, 0.5, 0.62)) * (1.0 - 0.98 * burst); 3];
            p.arms = [limb(0.0, 80.0 * air, 0.0); 2];
            p.legs = [limb(0.0, 35.0 * air, 0.0); 2];
        }
        Knees => {
            let (kneel, flop) = (fall(t, 0.04, 0.2), fall(t, 0.36, 0.56));
            p.turn[0] = 90.0 * flop;
            p.bow = 12.0 * hop(t, 0.18, 0.4);
            p.head[0] = 35.0 * ease(t, 0.2, 0.34) * (1.0 - flop);
            p.arms = [limb(0.0, 10.0 + 25.0 * flop, 10.0); 2];
            p.legs = [limb(0.0, 5.0, 90.0 * (kneel - flop).max(0.0)); 2];
        }
        Disco => {
            let (on, flop) = (ease(t, 0.0, 0.08), fall(t, 0.52, 0.66));
            let beat = wave(t, 5.0) * on * (1.0 - flop);
            p.up = 2.5 * beat.abs();
            p.turn = [-90.0 * flop, 25.0 * beat, 8.0 * beat];
            p.head[2] = -12.0 * beat;
            p.arms = [
                limb(75.0 * (1.0 + beat) * on * (1.0 - flop), 40.0 * on, 0.0),
                limb(0.0, 45.0 * on, 100.0 * on * (1.0 - flop)),
            ];
            p.legs = [
                limb(18.0 * beat.max(0.0), 10.0 * on, 35.0 * beat.max(0.0)),
                limb(18.0 * (-beat).max(0.0), 10.0 * on, 35.0 * (-beat).max(0.0)),
            ];
        }
        Angel => {
            let rise = ease(t, 0.1, 1.0);
            p.up = 60.0 * rise;
            p.turn = [-12.0 * ease(t, 0.0, 0.3), 180.0 * rise, 0.0];
            p.head[0] = -30.0 * ease(t, 0.0, 0.3);
            let wings = ease(t, 0.0, 0.25) * (90.0 + 18.0 * wave(t, 3.0));
            p.arms = [limb(0.0, wings, 0.0); 2];
            p.legs = [
                limb(0.0, 0.0, 15.0 * rise),
                limb(8.0 * rise, 0.0, 40.0 * rise),
            ];
        }
        Shutdown => {
            // In jerks, as a machine whose power goes.
            let jerks = [0.05, 0.16, 0.27, 0.38];
            let off = jerks.iter().map(|at| ease(t, *at, at + 0.03)).sum::<f32>() / 4.0;
            let flop = fall(t, 0.46, 0.62);
            p.bow = 80.0 * off * (1.0 - flop);
            p.turn[0] = 90.0 * flop;
            p.head = [30.0 * off * (1.0 - flop), 0.0, 25.0 * off];
            p.arms = [limb(80.0 * off * (1.0 - flop), 12.0 * flop, 0.0); 2];
            p.legs = [limb(12.0 * off, 0.0, 24.0 * off * (1.0 - flop)); 2];
        }
        Cartwheel => {
            let (roll, open) = (ease(t, 0.05, 0.5), hop(t, 0.0, 0.6));
            p.slide[0] = 40.0 * roll;
            p.turn[2] = 360.0 * roll + 90.0 * fall(t, 0.5, 0.64);
            p.arms = [limb(0.0, 150.0 * open, 0.0); 2];
            p.legs = [limb(0.0, 45.0 * open, 0.0); 2];
        }
        Puppet => {
            // Yanked up by its strings, shaken, then the strings are cut.
            let (held, cut) = (ease(t, 0.03, 0.1), fall(t, 0.46, 0.6));
            let hung = held * (1.0 - cut).clamp(0.0, 1.0);
            p.up = (18.0 + 5.0 * wave(t, 5.0)) * hung;
            p.turn = [80.0 * cut, 30.0 * wave(t, 2.0) * hung, 0.0];
            p.head = [40.0 * hung, 0.0, 20.0 * wave(t, 3.0) * hung];
            p.arms = [
                limb(
                    0.0,
                    (120.0 + 25.0 * wave(t, 5.0)) * hung + 40.0 * cut,
                    70.0 * hung,
                ),
                limb(
                    0.0,
                    (120.0 - 25.0 * wave(t, 5.0)) * hung + 40.0 * cut,
                    70.0 * hung,
                ),
            ];
            p.legs = [
                limb(45.0 * wave(t, 4.0) * hung, 0.0, 40.0 * hung),
                limb(-45.0 * wave(t, 4.0) * hung, 0.0, 40.0 * hung),
            ];
        }
        Helicopter => {
            let level = ease(t, 0.03, 0.22);
            p.up = 45.0 * ease(t, 0.1, 1.0);
            p.turn = [90.0 * level, 2520.0 * t * t, 0.0];
            p.arms = [limb(0.0, 90.0 * level, 0.0); 2];
            p.legs = [limb(0.0, 30.0 * level, 0.0); 2];
        }
        Headspin => {
            let (over, end) = (ease(t, 0.03, 0.2), fall(t, 0.52, 0.66));
            p.up = 12.0 * hop(t, 0.03, 0.2);
            p.turn = [180.0 * over + 90.0 * end, 1800.0 * ease(t, 0.12, 0.56), 0.0];
            p.arms = [limb(0.0, 70.0 * over * (1.0 - end), 60.0 * over * (1.0 - end)); 2];
            p.legs = [
                limb(20.0 * over, 65.0 * over * (1.0 - end), 0.0),
                limb(
                    -20.0 * over,
                    65.0 * over * (1.0 - end),
                    50.0 * over * (1.0 - end),
                ),
            ];
        }
        Drill => {
            let (over, dig) = (ease(t, 0.03, 0.25), ease(t, 0.25, 0.75));
            p.up = 16.0 * over - 64.0 * dig;
            p.turn = [180.0 * over, 2880.0 * dig, 0.0];
            p.arms = [limb(180.0 * over, 0.0, 0.0); 2];
            p.legs = [limb(0.0, 0.0, 0.0); 2];
        }
        Lotus => {
            let sit = ease(t, 0.02, 0.2);
            p.up = 34.0 * ease(t, 0.1, 1.0) + 2.0 * wave(t, 2.0) * sit * ease(t, 0.15, 0.3);
            p.turn[1] = 360.0 * ease(t, 0.3, 1.0);
            p.head[0] = 12.0 * sit;
            p.arms = [limb(35.0 * sit, 30.0 * sit, 45.0 * sit); 2];
            p.legs = [limb(80.0 * sit, 40.0 * sit, 115.0 * sit); 2];
        }
        Butterfly => {
            let fly = ease(t, 0.03, 0.18);
            let flap = 85.0 + 60.0 * wave(t, 7.0);
            p.up = fly * (60.0 * ease(t, 0.05, 1.0) + 4.0 + 4.0 * wave(t, 7.0));
            p.slide[0] = 14.0 * wave(t, 1.5) * fly;
            p.turn = [35.0 * fly, 0.0, 14.0 * wave(t, 1.5) * fly];
            p.head[0] = -25.0 * fly;
            p.arms = [limb(0.0, flap * fly, 0.0); 2];
            p.legs = [limb(-10.0 * fly, 6.0 * fly, 25.0 * fly); 2];
        }
        Dab => {
            let (dab, flop) = (ease(t, 0.03, 0.12), fall(t, 0.46, 0.62));
            p.turn = [0.0, 0.0, 90.0 * flop];
            p.bow = 12.0 * dab * (1.0 - flop);
            p.head = [40.0 * dab, 25.0 * dab, 0.0];
            p.arms = [
                limb(0.0, 125.0 * dab * (1.0 - flop), 0.0),
                limb(100.0 * dab, -35.0 * dab * (1.0 - flop), 75.0 * dab),
            ];
            p.legs = [
                limb(0.0, 10.0 * dab, 0.0),
                limb(12.0 * dab, 6.0 * dab, 24.0 * dab),
            ];
        }
        Timber => {
            p.turn = [
                -90.0 * fall(t, 0.12, 0.5),
                0.0,
                3.0 * wave(t, 6.0) * hop(t, 0.0, 0.25),
            ];
        }
        Shrink => {
            // Tiny, running in circles.
            let (small, lap) = (ease(t, 0.02, 0.22), ease(t, 0.2, 0.9) * 2.0);
            let step = 55.0 * wave(lap, 5.0);
            p.size = [(1.0 - 0.72 * small) * (1.0 - 0.95 * ease(t, 0.85, 1.0)); 3];
            p.slide = [12.0 * wave(lap, 1.0), 12.0 * (1.0 - (lap * TAU).cos())];
            p.turn = [12.0 * small, -90.0 * small + 360.0 * lap, 0.0];
            p.arms = [
                limb(150.0 * small + 0.4 * step, 20.0 * small, 0.0),
                limb(150.0 * small - 0.4 * step, 20.0 * small, 0.0),
            ];
            p.legs = [
                limb(step, 0.0, 30.0 * small),
                limb(-step, 0.0, 30.0 * small),
            ];
        }
        Superman => {
            let (level, off) = (ease(t, 0.05, 0.28), ease(t, 0.2, 1.0));
            p.up = 20.0 * level + 50.0 * off * off;
            p.slide[1] = -200.0 * off * off;
            p.turn = [80.0 * level, 0.0, 360.0 * ease(t, 0.35, 0.6)];
            p.head[0] = -50.0 * level;
            p.arms = [limb(178.0 * level, 0.0, 0.0), limb(0.0, 6.0 * level, 0.0)];
            p.legs = [limb(0.0, 3.0, 0.0), limb(0.0, 3.0, 50.0 * level)];
        }
        Shock => {
            let (live, flop) = (ease(t, 0.0, 0.06), fall(t, 0.46, 0.6));
            let on = live * (1.0 - flop).clamp(0.0, 1.0);
            let shake = |turns| wave(t, turns) * on;
            p.up = (5.0 + shake(17.0)) * on;
            p.slide = [1.2 * shake(23.0), 1.2 * shake(19.0)];
            p.turn = [-90.0 * flop, 10.0 * shake(13.0), 0.0];
            p.head = [-20.0 * on, 18.0 * shake(21.0), 0.0];
            p.arms = [
                limb(
                    20.0 * shake(20.0),
                    70.0 * on + 14.0 * shake(22.0),
                    40.0 * on,
                ),
                limb(
                    20.0 * shake(18.0),
                    70.0 * on - 14.0 * shake(22.0),
                    40.0 * on,
                ),
            ];
            p.legs = [
                limb(12.0 * shake(21.0), 25.0 * on, 20.0 * on),
                limb(-12.0 * shake(21.0), 25.0 * on, 20.0 * on),
            ];
        }
        Ragdoll => {
            // Thrown back, limp.
            let (thrown, limp) = (ease(t, 0.0, 0.5), hop(t, 0.0, 0.7));
            p.up = 24.0 * hop(t, 0.0, 0.42) + 6.0 * hop(t, 0.42, 0.58);
            p.slide = [8.0 * thrown, 38.0 * thrown];
            p.turn = [-450.0 * thrown, 70.0 * thrown, 35.0 * limp];
            p.bow = 30.0 * limp;
            p.head = [35.0 * limp, 30.0 * thrown, 20.0 * limp];
            p.arms = [
                limb(110.0 * limp, 50.0 * thrown, 50.0 * limp),
                limb(-60.0 * limp, 80.0 * thrown, 20.0 * thrown),
            ];
            p.legs = [
                limb(70.0 * limp, 15.0 * thrown, 60.0 * thrown),
                limb(-30.0 * limp, 20.0 * thrown, 80.0 * limp),
            ];
        }
        Matrix => {
            let (lean, end) = (ease(t, 0.02, 0.2), fall(t, 0.5, 0.62));
            let round = 360.0 * ease(t, 0.12, 0.5);
            p.turn[0] = -62.0 * lean - 28.0 * end;
            p.head[0] = 25.0 * lean * (1.0 - end);
            p.arms = [
                limb(round, 35.0 * lean, 0.0),
                limb(round - 60.0 * hop(t, 0.12, 0.5), 35.0 * lean, 0.0),
            ];
            p.legs = [limb(-8.0 * lean, 10.0 * lean, 62.0 * lean * (1.0 - end)); 2];
        }
        Melt => {
            let melt = ease(t, 0.04, 0.6);
            p.size = [1.0 + 0.5 * melt, 1.0 - 0.96 * melt, 1.0 + 0.5 * melt];
            p.turn[2] = 7.0 * wave(t, 2.0) * hop(t, 0.0, 0.6);
            p.head = [30.0 * melt, 0.0, 25.0 * melt];
            p.arms = [
                limb(20.0 * melt, 8.0 * melt, 0.0),
                limb(-15.0 * melt, 25.0 * melt, 0.0),
            ];
            p.legs = [limb(0.0, 15.0 * melt, 0.0); 2];
        }
        Glitch => {
            // From place to place, each held a moment: x, z, turn, stretch.
            const AT: [[f32; 4]; 8] = [
                [0.0, 0.0, 0.0, 0.0],
                [9.0, -4.0, 40.0, 0.3],
                [-11.0, 3.0, -70.0, -0.4],
                [4.0, 10.0, 160.0, 0.6],
                [-6.0, -9.0, -120.0, -0.6],
                [12.0, 2.0, 90.0, 0.8],
                [-3.0, 5.0, -30.0, -0.7],
                [0.0, 0.0, 180.0, -0.95],
            ];
            let at = (t / 0.085).min(6.999);
            let (from, to) = (AT[at as usize], AT[at as usize + 1]);
            let jump = ease(at.fract(), 0.6, 1.0);
            let [x, z, turn, tall] = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * jump);
            p.slide = [x, z];
            p.up = 6.0 * tall.abs();
            p.turn = [0.4 * turn, turn, 0.3 * turn];
            p.size = [1.0 - 0.4 * tall, 1.0 + tall, 1.0 - 0.4 * tall];
            p.head[1] = -turn;
            p.arms = [
                limb(turn, 30.0 * tall.abs(), 0.0),
                limb(-turn, 90.0 * tall.abs(), 0.0),
            ];
        }
        Voodoo => {
            // Each limb wrung in turn, then folded in two.
            let hurt = |at: f32| ease(t, at, at + 0.04);
            let end = fall(t, 0.5, 0.64);
            let up = 1.0 - end.clamp(0.0, 1.0);
            p.up = 10.0 * ease(t, 0.0, 0.1) * up;
            p.turn = [-90.0 * end, 25.0 * wave(t, 2.0) * hop(t, 0.0, 0.5), 0.0];
            p.arms = [
                limb(-70.0 * hurt(0.06), 60.0 * hurt(0.06), -90.0 * hurt(0.06)),
                limb(120.0 * hurt(0.14), 60.0 * hurt(0.14), -80.0 * hurt(0.14)),
            ];
            p.legs = [
                limb(-50.0 * hurt(0.22), 30.0 * hurt(0.22), -70.0 * hurt(0.22)),
                limb(80.0 * hurt(0.3), 25.0 * hurt(0.3), -60.0 * hurt(0.3)),
            ];
            p.head = [0.0, 170.0 * hurt(0.38), 20.0 * hurt(0.38)];
            p.bow = -60.0 * hurt(0.44) * up;
        }
        Dragged => {
            // Pulled under, arms up, grabbing at the air.
            let down = ease(t, 0.06, 0.66);
            let grab = wave(t, 5.0);
            p.up = -44.0 * down;
            p.turn = [10.0 * grab * down, 12.0 * grab * down, 0.0];
            p.head[0] = -40.0 * ease(t, 0.0, 0.12);
            let raised = ease(t, 0.0, 0.12);
            p.arms = [
                limb((165.0 + 20.0 * grab) * raised, 12.0 * raised, 25.0 * raised),
                limb((165.0 - 20.0 * grab) * raised, 12.0 * raised, 25.0 * raised),
            ];
        }
        Fireworks => {
            let off = ease(t, 0.12, 0.58);
            let tuck = ease(t, 0.02, 0.2);
            p.up = 72.0 * off * off;
            p.turn[1] = 1080.0 * off * off;
            p.head[0] = -30.0 * tuck;
            p.arms = [limb(170.0 * tuck, 6.0 * tuck, 0.0); 2];
            p.size = [(1.0 + 0.4 * hop(t, 0.5, 0.62)) * (1.0 - 0.98 * ease(t, 0.56, 0.63)); 3];
        }
        BlackHole => {
            // Drawn out as it is swallowed.
            let (lift, gone) = (ease(t, 0.0, 0.25), ease(t, 0.25, 0.75));
            let left = 1.0 - 0.98 * gone;
            p.up = 18.0 * lift + 14.0 * gone;
            p.turn = [540.0 * gone * gone, 1080.0 * gone * gone, 0.0];
            p.size = [left, left * (1.0 + 0.7 * hop(t, 0.25, 0.75)), left];
            p.bow = -25.0 * lift;
            p.arms = [limb(-30.0 * lift, 60.0 * lift, 20.0 * lift); 2];
            p.legs = [
                limb(-20.0 * lift, 12.0 * lift, 50.0 * lift),
                limb(-35.0 * lift, 8.0 * lift, 25.0 * lift),
            ];
        }
        Meteor => {
            // Up and up, then down like a stone.
            let (rise, drop) = (ease(t, 0.03, 0.4), fall(t, 0.4, 0.56));
            let tuck = ease(t, 0.05, 0.25) * (1.0 - ease(t, 0.42, 0.56));
            p.up = 72.0 * rise * (1.0 - drop);
            p.turn[0] = 450.0 * ease(t, 0.1, 0.56);
            let flat = hop(t, 0.56, 0.7);
            p.size = [1.0 + 0.25 * flat, 1.0 + 0.1 * flat, 1.0 - 0.5 * flat];
            p.arms = [limb(80.0 * tuck, 70.0 * ease(t, 0.42, 0.56), 90.0 * tuck); 2];
            p.legs = [limb(100.0 * tuck, 25.0 * ease(t, 0.42, 0.56), 120.0 * tuck); 2];
        }
        Moonwalk => {
            let (on, flop) = (ease(t, 0.0, 0.08), fall(t, 0.62, 0.78));
            let step = wave(t, 4.0) * on * (1.0 - flop).clamp(0.0, 1.0);
            p.slide[1] = 46.0 * ease(t, 0.05, 0.62);
            p.turn[0] = 10.0 * on - 100.0 * flop;
            p.head = [18.0 * on * (1.0 - flop), 0.0, 0.0];
            // One foot slides flat, the other is up on its toes.
            p.legs = [
                limb(28.0 * step, 0.0, 45.0 * (-step).max(0.0)),
                limb(-28.0 * step, 0.0, 45.0 * step.max(0.0)),
            ];
            p.arms = [
                limb(-30.0 * step, 8.0, 25.0 * on),
                limb(30.0 * step, 8.0, 25.0 * on),
            ];
        }
        Worm => {
            // Flat on its front, a wave running from the arms to the feet.
            let (down, on) = (
                fall(t, 0.02, 0.16),
                ease(t, 0.14, 0.24) * (1.0 - ease(t, 0.8, 0.92)),
            );
            let ripple = |lag: f32| wave(t - lag, 3.5) * on;
            p.turn[0] = 90.0 * down;
            p.slide[1] = -34.0 * ease(t, 0.16, 0.9);
            p.bow = 38.0 * ripple(0.0);
            p.head[0] = -35.0 * on + 20.0 * ripple(-0.04);
            p.arms = [limb(60.0 * on + 35.0 * ripple(-0.05), 20.0 * down, 40.0 * on); 2];
            p.legs = [limb(-24.0 * ripple(0.08), 4.0, 26.0 * on + 24.0 * ripple(0.14)); 2];
        }
        Floss => {
            let (on, flop) = (ease(t, 0.0, 0.08), fall(t, 0.62, 0.78));
            let up = (1.0 - flop).clamp(0.0, 1.0);
            let beat = wave(t, 5.0) * on * up;
            // Both arms to one side, in front then behind; the hips to the other.
            let front = 28.0 * wave(t, 2.5) * on * up;
            p.slide[0] = 3.0 * beat;
            p.turn = [0.0, 0.0, 7.0 * beat + 90.0 * flop];
            p.head[2] = -8.0 * beat;
            p.arms = [
                limb(front, -48.0 * beat, 0.0),
                limb(front, 48.0 * beat, 0.0),
            ];
            p.legs = [
                limb(10.0 * on * up, 8.0 + 8.0 * beat, 20.0 * on * up),
                limb(10.0 * on * up, 8.0 - 8.0 * beat, 20.0 * on * up),
            ];
            p.legs = p.legs.map(|leg| limb(leg.forward, leg.out * on, leg.bend));
        }
        Ballerina => {
            let (pose, flop) = (ease(t, 0.02, 0.14), fall(t, 0.66, 0.82));
            let up = pose * (1.0 - ease(t, 0.62, 0.74));
            p.up = 4.0 * up;
            p.turn = [90.0 * flop, 1440.0 * ease(t, 0.08, 0.62), 0.0];
            p.head[0] = -15.0 * up;
            p.arms = [limb(0.0, 150.0 * up + 20.0 * flop, -50.0 * up); 2];
            p.legs = [limb(0.0, 0.0, 0.0), limb(40.0 * up, 45.0 * up, 110.0 * up)];
        }
        Zombie => {
            let (risen, flop) = (ease(t, 0.0, 0.12), fall(t, 0.62, 0.78));
            let up = risen * (1.0 - flop).clamp(0.0, 1.0);
            let step = wave(t, 3.0) * up;
            p.slide[1] = -30.0 * ease(t, 0.06, 0.62);
            p.turn = [6.0 * up + 90.0 * flop, 0.0, 9.0 * step];
            p.head = [10.0 * up, 12.0 * step, 25.0 * up];
            p.arms = [
                limb((90.0 + 8.0 * step) * up + 175.0 * flop, 2.0, 0.0),
                limb((78.0 - 8.0 * step) * up + 160.0 * flop, 2.0, 12.0 * up),
            ];
            // One leg drags.
            p.legs = [
                limb(32.0 * step, 0.0, 12.0 * up),
                limb(-16.0 * step, 6.0 * up, 0.0),
            ];
        }
        Bouncy => {
            let ball = ease(t, 0.0, 0.12) * (1.0 - ease(t, 0.76, 0.92));
            let hops = [
                (0.1, 0.34, 46.0),
                (0.34, 0.54, 26.0),
                (0.54, 0.68, 12.0),
                (0.68, 0.77, 4.0),
            ];
            p.up = hops
                .iter()
                .map(|(from, to, high)| high * hop(t, *from, *to))
                .sum();
            let squash: f32 = [0.34, 0.54, 0.68]
                .iter()
                .map(|at| hop(t, at - 0.035, at + 0.035))
                .sum();
            p.size = [1.0 + 0.3 * squash, 1.0 - 0.4 * squash, 1.0 + 0.3 * squash];
            p.slide[1] = -34.0 * ease(t, 0.1, 0.8);
            p.turn[0] = 90.0 * ease(t, 0.74, 0.92);
            p.bow = 45.0 * ball;
            p.head[0] = 35.0 * ball;
            p.arms = [limb(70.0 * ball, 8.0, 95.0 * ball); 2];
            p.legs = [limb(115.0 * ball, 2.0, 140.0 * ball); 2];
            p.arms[1].out = 14.0;
        }
        Frozen => {
            // Caught mid-flinch, shivering, then in a thousand pieces.
            let (caught, burst) = (ease(t, 0.0, 0.08), ease(t, 0.6, 0.66));
            let shiver = wave(t, 22.0) * ease(t, 0.35, 0.6);
            p.slide[0] = 0.7 * shiver;
            p.turn = [-8.0 * caught, 0.0, 1.5 * shiver];
            p.head = [-10.0 * caught, 30.0 * caught, 0.0];
            p.arms = [
                limb(100.0 * caught, 10.0 * caught, 70.0 * caught),
                limb(60.0 * caught, 45.0 * caught, 40.0 * caught),
            ];
            p.legs = [
                limb(-15.0 * caught, 6.0 * caught, 20.0 * caught),
                limb(35.0 * caught, 0.0, 45.0 * caught),
            ];
            p.size = [1.0 - 0.98 * burst; 3];
        }
        Swim => {
            let (level, sink) = (ease(t, 0.02, 0.16), fall(t, 0.74, 0.92));
            let on = level * (1.0 - sink).clamp(0.0, 1.0);
            let kick = 22.0 * wave(t, 6.0) * on;
            let stroke = 1080.0 * ease(t, 0.06, 0.78);
            p.up = 24.0 * on;
            p.slide[1] = -75.0 * ease(t, 0.1, 0.85);
            p.turn = [90.0 * level, 0.0, 14.0 * wave(t, 3.0) * on];
            p.head = [-45.0 * on, 25.0 * wave(t, 3.0) * on, 0.0];
            p.arms = [
                limb(-stroke, 6.0 * level, 0.0),
                limb(180.0 * level - stroke, 6.0 * level, 0.0),
            ];
            p.arms[1].forward += 180.0 * ease(t, 0.8, 0.95);
            p.legs = [limb(kick, 2.0, 10.0 * on), limb(-kick, 2.0, 10.0 * on)];
        }
        Possessed => {
            let (taken, drop) = (ease(t, 0.02, 0.22), fall(t, 0.64, 0.78));
            let on = taken * (1.0 - drop).clamp(0.0, 1.0);
            p.up = (30.0 + 2.0 * wave(t, 3.0)) * on;
            p.turn[0] = -20.0 * on - 90.0 * drop;
            p.bow = -48.0 * on;
            p.head[1] = 1080.0 * ease(t, 0.18, 0.62);
            p.arms = [limb(-35.0 * on, 70.0 * on + 25.0 * drop, 25.0 * on); 2];
            p.legs = [
                limb(-12.0 * on, 6.0, 35.0 * on),
                limb(6.0 * on, 6.0, 20.0 * on),
            ];
        }
        SpinningTop => {
            // Steady, then wider and wider, then over.
            let (on, over) = (ease(t, 0.0, 0.1), fall(t, 0.66, 0.78));
            let wide = ease(t, 0.12, 0.66) * (1.0 - over).clamp(0.0, 1.0);
            p.turn[1] = 2160.0 * ease(t, 0.02, 0.8);
            p.turn[2] = 26.0 * wide * wave(t, 4.0) + 90.0 * over;
            p.slide = [
                14.0 * wide * wave(t, 2.0),
                14.0 * wide * wave(t + 0.125, 2.0),
            ];
            p.arms = [limb(55.0 * on, -18.0 * on, 95.0 * on); 2];
            p.legs = [limb(0.0, -3.0 * on, 0.0); 2];
        }
        Salute => {
            let (hand, timber) = (ease(t, 0.04, 0.16), fall(t, 0.5, 0.74));
            p.turn[0] = 90.0 * timber;
            p.head[0] = -8.0 * hand;
            p.bow = -5.0 * hand;
            p.arms = [
                limb(70.0 * hand, 70.0 * hand, 128.0 * hand),
                limb(0.0, 2.0, 0.0),
            ];
        }
        Thunder => {
            // Struck, thrown up stiff, smoking on its knees, then over.
            let (hit, down) = (ease(t, 0.0, 0.05), ease(t, 0.26, 0.38));
            let (kneel, over) = (down * (1.0 - ease(t, 0.66, 0.8)), fall(t, 0.66, 0.8));
            let stiff = hit * (1.0 - down);
            let shake = wave(t, 20.0) * hit * (1.0 - ease(t, 0.3, 0.6));
            p.up = 22.0 * hop(t, 0.02, 0.32);
            p.slide[0] = 0.8 * shake;
            p.turn = [-10.0 * stiff, 0.0, 90.0 * over];
            p.bow = -20.0 * stiff + 35.0 * kneel;
            p.head = [-30.0 * stiff + 35.0 * kneel, 10.0 * shake, 0.0];
            p.arms = [limb(10.0 * shake, 130.0 * stiff + 12.0 * down, 15.0 * kneel); 2];
            p.legs = [limb(0.0, 28.0 * stiff + 5.0 * down, 90.0 * kneel); 2];
        }
        JumpingJacks => {
            let (on, flop) = (ease(t, 0.0, 0.06), fall(t, 0.68, 0.84));
            let up = on * (1.0 - flop).clamp(0.0, 1.0);
            // Tired by the end.
            let beat = 0.5 * (1.0 - (t * 5.0 * TAU).cos()) * up * (1.0 - 0.45 * t);
            p.up = 9.0 * wave(t, 5.0).abs() * up * (1.0 - 0.8 * t);
            p.turn[0] = -90.0 * flop;
            p.arms = [limb(0.0, 165.0 * beat + 40.0 * flop, 0.0); 2];
            p.legs = [limb(0.0, 32.0 * beat + 10.0 * flop, 0.0); 2];
        }
    }
    p
}
