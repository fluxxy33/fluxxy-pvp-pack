//! The hooks and their rope: plain numbers, without the game.

pub type V3 = [f64; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hook {
    Iron,
    Golden,
    Diamond,
    Netherite,
}

/// What a hook can do. Lengths in blocks, speeds in blocks a tick.
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub reach: f64,
    /// How fast it flies, and reels its rope in.
    pub flies: f64,
    pub reels: f64,
    /// The speed over which swinging gives no more.
    pub fastest: f64,
    pub uses: i32,
}

impl Hook {
    pub const ALL: [Self; 4] = [Self::Iron, Self::Golden, Self::Diamond, Self::Netherite];

    pub fn name(self) -> &'static str {
        match self {
            Self::Iron => "iron_hook",
            Self::Golden => "golden_hook",
            Self::Diamond => "diamond_hook",
            Self::Netherite => "netherite_hook",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|hook| hook.name() == name)
    }

    pub fn spec(self) -> Spec {
        let of = |reach, flies, reels, fastest, uses| Spec {
            reach,
            flies,
            reels,
            fastest,
            uses,
        };
        match self {
            Self::Iron => of(28.0, 2.5, 0.32, 1.3, 400),
            // Gold is quick and wears out.
            Self::Golden => of(32.0, 4.5, 0.75, 2.0, 150),
            Self::Diamond => of(48.0, 3.5, 0.55, 1.8, 1600),
            Self::Netherite => of(72.0, 5.0, 0.8, 2.4, 3200),
        }
    }
}

pub fn sub(a: V3, b: V3) -> V3 {
    std::array::from_fn(|i| a[i] - b[i])
}

pub fn len(v: V3) -> f64 {
    v[0].hypot(v[1]).hypot(v[2])
}

/// `at` moved `far` along `way`.
pub fn along(at: V3, way: V3, far: f64) -> V3 {
    std::array::from_fn(|i| at[i] + way[i] * far)
}

/// The rope gets no shorter than this.
pub const SHORTEST: f64 = 1.3;

/// What the player asks of the rope this tick.
#[derive(Clone, Copy, Debug, Default)]
pub struct Keys {
    pub reel: bool,
    pub loosen: bool,
}

/// One tick on a rope of length `rope` from `at` to `anchor`: the speed and the length after it.
///
/// `speed` is what the game would move the player by, after its gravity and its drag. The air's drag
/// is given back, or no swing would come up again.
pub fn swing(
    at: V3,
    speed: V3,
    anchor: V3,
    rope: f64,
    keys: Keys,
    spec: Spec,
    in_air: bool,
) -> (V3, f64) {
    let mut rope = rope;
    if keys.reel {
        // From where the player is: one who climbed has slack to take in first.
        rope = rope.min(len(sub(at, anchor))) - spec.reels;
    } else if keys.loosen {
        rope += 0.35;
    }
    rope = rope.clamp(SHORTEST, spec.reach);
    let mut speed = speed;
    if in_air {
        let level = speed[0].hypot(speed[2]);
        if level > 0.02 && level < spec.fastest {
            let kept = 1.0 / 0.91 * 0.995;
            (speed[0], speed[2]) = (speed[0] * kept, speed[2] * kept);
        }
    }
    let next = along(at, speed, 1.0);
    let out = sub(next, anchor);
    let far = len(out);
    if far > rope {
        // Onto the sphere the rope allows, no faster than the hook reels.
        let least = (len(sub(at, anchor)) - spec.reels.max(0.6)).max(rope);
        let held = out.map(|v| v / far * least.min(far));
        let to: V3 = std::array::from_fn(|i| anchor[i] + held[i]);
        speed = sub(to, at);
    }
    let fast = len(speed);
    let most = spec.fastest * 1.25;
    if fast > most {
        speed = speed.map(|v| v / fast * most);
    }
    (speed, rope)
}

/// The tug a hook gives as it bites.
pub fn tug(at: V3, speed: V3, anchor: V3) -> V3 {
    let to = sub(anchor, at);
    let far = len(to).max(0.01);
    let pull = (0.25 + far * 0.012).min(0.7);
    [
        speed[0] + to[0] / far * pull,
        (speed[1] + to[1] / far * pull).max(0.32),
        speed[2] + to[2] / far * pull,
    ]
}

/// Off the rope with a jump: over the ledge the hook is on when hanging right under it.
pub fn leap(speed: V3, look: V3, hanging: bool) -> V3 {
    let (up, ahead) = if hanging { (0.62, 0.22) } else { (0.42, 0.08) };
    [
        speed[0] + look[0] * ahead,
        speed[1].max(0.0) + up,
        speed[2] + look[2] * ahead,
    ]
}

/// How far along a look a box is met, up to `reach`.
pub fn meets(eye: V3, way: V3, [min, max]: [V3; 2], reach: f64) -> Option<f64> {
    let (mut near, mut far) = (0.0_f64, reach);
    for i in 0..3 {
        if way[i].abs() < 1e-9 {
            if eye[i] < min[i] || eye[i] > max[i] {
                return None;
            }
            continue;
        }
        let (a, b) = ((min[i] - eye[i]) / way[i], (max[i] - eye[i]) / way[i]);
        near = near.max(a.min(b));
        far = far.min(a.max(b));
    }
    (near <= far).then_some(near)
}

/// The speed that brings what is caught at `at` to its catcher.
pub fn haul(at: V3, to: V3) -> Option<V3> {
    let way = sub(to, at);
    let far = len(way);
    (far > 2.0).then(|| {
        let fast = (0.35 + far * 0.03).min(1.1);
        [
            way[0] / far * fast,
            way[1] / far * fast + 0.08,
            way[2] / far * fast,
        ]
    })
}

/// Two directions across `way`, square to it and to each other.
pub fn across(way: V3) -> [V3; 2] {
    let far = len(way).max(1e-9);
    let way = way.map(|v| v / far);
    let side = if way[1].abs() > 0.99 {
        [1.0, 0.0, 0.0]
    } else {
        [-way[2], 0.0, way[0]]
    };
    let wide = len(side).max(1e-9);
    let side = side.map(|v| v / wide);
    let up = [
        way[1] * side[2] - way[2] * side[1],
        way[2] * side[0] - way[0] * side[2],
        way[0] * side[1] - way[1] * side[0],
    ];
    [side, up]
}

/// Where a rope hangs, `t` of the way: slack ones sag.
pub fn hangs(from: V3, to: V3, slack: f64, t: f64) -> V3 {
    let mut at: V3 = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t);
    at[1] -= (slack.max(0.0) * 0.6).min(4.0) * 4.0 * t * (1.0 - t);
    at
}

/// Where a look goes: yaw 0 is south, pitch 90 is down.
pub fn look(yaw: f32, pitch: f32) -> V3 {
    let (yaw, pitch) = (f64::from(yaw).to_radians(), f64::from(pitch).to_radians());
    [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ]
}

/// Blocks a click opens or presses: it doesn't throw the hook over them.
pub fn answers_a_click(id: &str) -> bool {
    const WORDS: [&str; 21] = [
        "chest",
        "barrel",
        "shulker_box",
        "door",
        "fence_gate",
        "button",
        "lever",
        "crafting_table",
        "furnace",
        "smoker",
        "_bed",
        "anvil",
        "enchanting",
        "hopper",
        "dispenser",
        "dropper",
        "brewing",
        "loom",
        "grindstone",
        "stonecutter",
        "smithing",
    ];
    WORDS.iter().any(|word| id.contains(word))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANCHOR: V3 = [0.0, 100.0, 0.0];

    /// Falls for `ticks` on a rope, as the game moves a player in the air.
    fn fall(mut at: V3, ticks: u32, hook: Hook, keys: Keys) -> (V3, f64, f64) {
        let mut speed = [0.0; 3];
        let mut rope = len(sub(at, ANCHOR));
        let mut top = f64::MIN;
        for tick in 0..ticks {
            (speed, rope) = swing(at, speed, ANCHOR, rope, keys, hook.spec(), true);
            at = along(at, speed, 1.0);
            // Vanilla: gravity 0.08, drag 0.98 up and down, 0.91 sideways.
            speed = [speed[0] * 0.91, (speed[1] - 0.08) * 0.98, speed[2] * 0.91];
            if tick > ticks / 2 {
                top = top.max(at[1]);
            }
        }
        (at, rope, top)
    }

    #[test]
    fn a_rope_holds_and_a_swing_comes_up_the_other_side() {
        let start = [10.0, 92.0, 0.0];
        let rope = len(sub(start, ANCHOR));
        let mut lowest = f64::MAX;
        let mut other_side = f64::MIN;
        for ticks in 1..60 {
            let (at, _, _) = fall(start, ticks, Hook::Diamond, Keys::default());
            assert!(len(sub(at, ANCHOR)) <= rope + 1e-6, "tick {ticks}");
            lowest = lowest.min(at[1]);
            if at[0] < -1.0 {
                other_side = other_side.max(at[1]);
            }
        }
        assert!(lowest < 88.0, "{lowest}");
        // It keeps enough of its way to be fun.
        assert!(other_side - lowest > 1.5, "{other_side} from {lowest}");
    }

    #[test]
    fn reeling_brings_one_up_to_the_hook() {
        let keys = Keys {
            reel: true,
            loosen: false,
        };
        let (at, rope, _) = fall([3.0, 75.0, 0.0], 120, Hook::Iron, keys);
        assert_eq!(rope, SHORTEST);
        assert!(len(sub(at, ANCHOR)) < 2.0, "{at:?}");
    }

    #[test]
    fn no_tick_is_faster_than_the_hook_allows() {
        let spec = Hook::Netherite.spec();
        let keys = Keys {
            reel: true,
            loosen: false,
        };
        let (speed, _) = swing(
            [60.0, 60.0, 0.0],
            [9.0, 9.0, 9.0],
            ANCHOR,
            72.0,
            keys,
            spec,
            true,
        );
        assert!(len(speed) <= spec.fastest * 1.25 + 1e-9);
        // A rope far too long for where one is doesn't yank.
        let (speed, _) = swing(
            [30.0, 100.0, 0.0],
            [0.0; 3],
            ANCHOR,
            5.0,
            Keys::default(),
            spec,
            true,
        );
        assert!(len(speed) <= 0.81, "{speed:?}");
    }

    #[test]
    fn a_look_meets_a_box_or_passes_it() {
        let cube = [[4.0, 0.0, -1.0], [5.0, 2.0, 1.0]];
        assert_eq!(
            meets([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], cube, 20.0),
            Some(4.0)
        );
        assert_eq!(meets([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], cube, 3.0), None);
        assert_eq!(meets([0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], cube, 20.0), None);
        assert_eq!(meets([0.0, 5.0, 0.0], [1.0, 0.0, 0.0], cube, 20.0), None);
        // Yaw 0 looks south, 90 looks west.
        assert!(look(0.0, 0.0)[2] > 0.99 && look(90.0, 0.0)[0] < -0.99);
    }

    #[test]
    fn a_catch_comes_closer_and_stops_near() {
        let way = haul([10.0, 64.0, 0.0], [0.0, 64.0, 0.0]).unwrap();
        assert!(way[0] < -0.5);
        assert_eq!(haul([1.0, 64.0, 0.0], [0.0, 64.0, 0.0]), None);
    }

    #[test]
    fn a_better_hook_reaches_farther() {
        assert!(Hook::Iron.spec().reach < Hook::Diamond.spec().reach);
        assert!(Hook::Diamond.spec().reach < Hook::Netherite.spec().reach);
        for hook in Hook::ALL {
            assert_eq!(Hook::named(hook.name()), Some(hook));
        }
        assert!(answers_a_click("minecraft:oak_door") && !answers_a_click("minecraft:oak_log"));
    }
}
