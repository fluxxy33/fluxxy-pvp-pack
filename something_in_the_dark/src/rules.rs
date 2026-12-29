//! What it does and when, without the game.

pub type V3 = [f64; 3];

/// What a player's surroundings are, once a second.
#[derive(Clone, Copy, Debug)]
pub struct Around {
    /// No sky above, and below the ground.
    pub buried: bool,
    pub depth: f64,
    /// Light of blocks where they stand, 0 to 15.
    pub light: i32,
    /// Another player within a room's length.
    pub company: bool,
    /// A ward burns near, or a quiet lantern is in hand.
    pub warded: bool,
}

/// What it can do to a player, from the mildest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Act {
    /// A noise behind them.
    Noise,
    /// It stands where their light ends, and is gone.
    Glimpse,
    /// Their torches go out, one after another.
    Snuff,
    /// It walks behind them whenever they look away.
    Follow,
    /// It comes.
    Chase,
}

impl Act {
    pub const ALL: [Self; 5] = [
        Self::Noise,
        Self::Glimpse,
        Self::Snuff,
        Self::Follow,
        Self::Chase,
    ];

    pub fn name(self) -> &'static str {
        ["noise", "glimpse", "snuff", "follow", "chase"][self as usize]
    }
    /// The dread from which it may happen.
    fn from(self) -> f64 {
        [18.0, 35.0, 50.0, 62.0, 82.0][self as usize]
    }
}

/// How dread moves in one second. `appetite` is the game rule, 1 for 100 %.
pub fn dread(now: f64, around: Around, appetite: f64) -> f64 {
    let by = if !around.buried {
        -1.5
    } else if around.warded {
        -2.0
    } else {
        let dark = match around.light {
            ..=2 => 0.55,
            3..=7 => 0.3,
            8..=11 => 0.08,
            _ => -0.35,
        };
        let deep = if around.depth > 64.0 { 1.5 } else { 1.0 };
        let company = if around.company { 0.6 } else { 1.0 };
        if dark > 0.0 {
            dark * deep * company * appetite
        } else {
            dark
        }
    };
    (now + by).clamp(0.0, 100.0)
}

/// The act for that dread, or none this time. `dice` and `which` are 0 to 1; `may_chase` is false
/// for a while after a chase.
pub fn choose(dread: f64, dice: f64, which: f64, may_chase: bool) -> Option<Act> {
    let open: Vec<Act> = Act::ALL
        .into_iter()
        .filter(|act| dread >= act.from() && (*act != Act::Chase || may_chase))
        .collect();
    // About every fifteen seconds at the first noises, every seven at the worst.
    if open.is_empty() || dice >= 0.05 + dread / 1000.0 {
        return None;
    }
    // The worst open act half the time, any milder one otherwise.
    let last = open.len() - 1;
    let at = if which < 0.5 {
        last
    } else {
        ((which - 0.5) * 2.0 * last as f64) as usize
    };
    open.get(at.min(last)).copied()
}

pub fn sub(a: V3, b: V3) -> V3 {
    std::array::from_fn(|i| a[i] - b[i])
}
pub fn len(v: V3) -> f64 {
    v[0].hypot(v[1]).hypot(v[2])
}
/// Where the game's yaw and pitch, in degrees, look.
pub fn look(yaw: f32, pitch: f32) -> V3 {
    let (yaw, pitch) = (f64::from(yaw).to_radians(), f64::from(pitch).to_radians());
    [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ]
}
/// The yaw that faces from one place to another.
pub fn facing(from: V3, to: V3) -> f32 {
    let [dx, _, dz] = sub(to, from);
    (-dx).atan2(dz).to_degrees() as f32
}
/// The angle, in degrees, between where one looks and a thing.
pub fn off_sight(eye: V3, look: V3, thing: V3) -> f64 {
    let to = sub(thing, eye);
    let far = len(to).max(1e-6);
    let cos = (0..3).map(|i| look[i] * to[i] / far).sum::<f64>();
    cos.clamp(-1.0, 1.0).acos().to_degrees()
}

/// Is it on the screen? Wider than high, as screens are.
pub fn on_screen(eye: V3, look: V3, thing: V3) -> bool {
    off_sight(eye, look, thing) < 55.0
}

/// Places to try to stand at, `far` blocks away: in front when `ahead`, behind otherwise.
pub fn spots(
    at: V3,
    look: V3,
    far: [f64; 2],
    ahead: bool,
    dice: &mut impl FnMut() -> f64,
) -> Vec<[i32; 3]> {
    let front = look[2].atan2(look[0]) + if ahead { 0.0 } else { std::f64::consts::PI };
    (0..24)
        .map(|_| {
            let turn = front + (dice() - 0.5) * 1.5;
            let far = far[0] + dice() * (far[1] - far[0]);
            let up = (dice() - 0.5) * 8.0;
            [
                at[0] + turn.cos() * far,
                at[1] + up,
                at[2] + turn.sin() * far,
            ]
            .map(|v| v.floor() as i32)
        })
        .collect()
}

/// How loud and how fast a heart beats with it `far` blocks away: volume, and ticks to the next
/// beat. None when it is too far.
pub fn heart(far: f64) -> Option<(f32, u64)> {
    let near = 1.0 - far / 40.0;
    (near > 0.0).then_some({
        (
            (0.35 + near * 0.65) as f32,
            (11.0 + (1.0 - near) * 14.0) as u64,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DARK: Around = Around {
        buried: true,
        depth: 30.0,
        light: 0,
        company: false,
        warded: false,
    };

    fn after(seconds: u32, around: Around) -> f64 {
        (0..seconds).fold(0.0, |now, _| dread(now, around, 1.0))
    }

    #[test]
    fn the_dark_frightens_within_minutes_and_a_lit_cave_slowly() {
        assert!(
            (100.0..200.0).contains(
                &(1..999)
                    .find(|s| after(*s, DARK) >= 82.0)
                    .map_or(0.0, f64::from)
            )
        );
        assert!(after(300, Around { light: 9, ..DARK }) < 30.0);
        assert_eq!(after(600, Around { light: 14, ..DARK }), 0.0);
        assert_eq!(
            after(
                600,
                Around {
                    buried: false,
                    ..DARK
                }
            ),
            0.0
        );
        assert_eq!(
            after(
                600,
                Around {
                    warded: true,
                    ..DARK
                }
            ),
            0.0
        );
        let deep = Around {
            depth: 100.0,
            ..DARK
        };
        assert!(after(60, deep) > after(60, DARK));
        assert!(
            after(
                60,
                Around {
                    company: true,
                    ..DARK
                }
            ) < after(60, DARK)
        );
        assert_eq!(dread(50.0, DARK, 0.0), 50.0);
    }

    #[test]
    fn it_does_nothing_early_and_never_chases_twice() {
        assert_eq!(choose(10.0, 0.0, 0.0, true), None);
        assert_eq!(choose(20.0, 0.0, 0.0, true), Some(Act::Noise));
        assert_eq!(choose(100.0, 0.0, 0.0, true), Some(Act::Chase));
        assert_eq!(choose(100.0, 0.0, 0.0, false), Some(Act::Follow));
        assert_eq!(choose(100.0, 0.99, 0.0, true), None);
        for which in 0..100 {
            let act = choose(60.0, 0.0, f64::from(which) / 100.0, true).unwrap();
            assert!(act <= Act::Snuff, "{act:?}");
        }
    }

    #[test]
    fn it_knows_when_it_is_seen() {
        let south = look(0.0, 0.0);
        assert!(on_screen([0.0; 3], south, [0.0, 0.0, 9.0]));
        assert!(on_screen([0.0; 3], south, [6.0, 0.0, 9.0]));
        assert!(!on_screen([0.0; 3], south, [0.0, 0.0, -9.0]));
        assert!(!on_screen([0.0; 3], south, [9.0, 0.0, 0.0]));
        assert!((off_sight([0.0; 3], south, [5.0, 0.0, 0.0]) - 90.0).abs() < 1e-6);
        // West is 90.
        assert!((facing([0.0; 3], [-4.0, 0.0, 0.0]) - 90.0).abs() < 1e-3);
    }

    #[test]
    fn it_appears_on_the_side_asked_for() {
        let mut state = 7u32;
        let mut dice = || {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12345);
            f64::from(state >> 16 & 0x7FFF) / 32768.0
        };
        for ahead in [true, false] {
            for [x, y, z] in spots(
                [0.0, 50.0, 0.0],
                [0.0, 0.0, 1.0],
                [14.0, 24.0],
                ahead,
                &mut dice,
            ) {
                assert_eq!(z > 0, ahead, "{x} {y} {z}");
                assert!((12.0..26.0).contains(&f64::from(x).hypot(f64::from(z))));
                assert!((45..=55).contains(&y));
            }
        }
    }

    #[test]
    fn hearts_beat_faster_as_it_nears() {
        let (far, near) = (heart(30.0).unwrap(), heart(3.0).unwrap());
        assert!(near.0 > far.0 && near.1 < far.1);
        assert_eq!(heart(41.0), None);
    }
}
