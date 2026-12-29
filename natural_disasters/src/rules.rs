//! How each disaster behaves: plain numbers, without the game.

pub type V3 = [f64; 3];

/// Each disaster rolls its own, so the same seed makes the same one.
#[derive(Clone, Copy, Debug)]
pub struct Dice(pub u64);

impl Dice {
    /// From 0 to 1, without 1.
    pub fn roll(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) as f64 / (u64::MAX as f64 + 1.0)
    }

    pub fn between(&mut self, low: f64, high: f64) -> f64 {
        low + self.roll() * (high - low)
    }

    pub fn one_in(&mut self, n: u32) -> bool {
        self.roll() * f64::from(n) < 1.0
    }

    pub fn pick<T: Copy>(&mut self, from: &[T]) -> Option<T> {
        from.get((self.roll() * from.len() as f64) as usize)
            .copied()
    }

    /// A place on the ground `low` to `high` away.
    pub fn around(&mut self, [x, y, z]: V3, low: f64, high: f64) -> V3 {
        let turn = self.between(0.0, std::f64::consts::TAU);
        let far = self.between(low, high);
        [x + turn.cos() * far, y, z + turn.sin() * far]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Tornado,
    Meteors,
    Earthquake,
    Volcano,
    BloodMoon,
    Superstorm,
    Blizzard,
}

impl Kind {
    pub const ALL: [Self; 7] = [
        Self::Tornado,
        Self::Meteors,
        Self::Earthquake,
        Self::Volcano,
        Self::BloodMoon,
        Self::Superstorm,
        Self::Blizzard,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Tornado => "tornado",
            Self::Meteors => "meteors",
            Self::Earthquake => "earthquake",
            Self::Volcano => "volcano",
            Self::BloodMoon => "blood_moon",
            Self::Superstorm => "superstorm",
            Self::Blizzard => "blizzard",
        }
    }

    pub fn number(self) -> i32 {
        Self::ALL.iter().position(|kind| *kind == self).unwrap_or(0) as i32
    }

    pub fn numbered(number: i32) -> Option<Self> {
        Self::ALL.get(usize::try_from(number).ok()?).copied()
    }

    /// Its colour in texts.
    pub fn color(self) -> &'static str {
        match self {
            Self::Tornado => "gray",
            Self::Meteors => "gold",
            Self::Earthquake => "yellow",
            Self::Volcano => "red",
            Self::BloodMoon => "dark_red",
            Self::Superstorm => "blue",
            Self::Blizzard => "aqua",
        }
    }

    /// Ticks between the warning and the thing itself.
    pub fn warning(self) -> i64 {
        match self {
            Self::BloodMoon => 60,
            Self::Earthquake => 200,
            Self::Volcano => 400,
            _ => 500,
        }
    }

    /// Ticks it lasts.
    pub fn life(self) -> i64 {
        match self {
            Self::Tornado => 1800,
            Self::Meteors => 1200,
            Self::Earthquake => 500,
            Self::Volcano => 2400,
            // Until dawn, which ends it sooner.
            Self::BloodMoon => 11_000,
            Self::Superstorm => 2000,
            Self::Blizzard => 2400,
        }
    }

    /// Is it at a place, which players may be far from?
    pub fn has_place(self) -> bool {
        matches!(self, Self::Tornado | Self::Earthquake | Self::Volcano)
    }

    /// How far from a player it starts, in blocks.
    pub fn distance(self) -> [f64; 2] {
        match self {
            Self::Tornado => [70.0, 110.0],
            Self::Volcano => [55.0, 85.0],
            Self::Earthquake => [8.0, 22.0],
            _ => [0.0, 0.0],
        }
    }

    /// Is there anything left of it when blocks may not change?
    pub fn spares_blocks(self) -> bool {
        self != Self::Volcano
    }
}

/// How strong it is `age` ticks after the start, from 0 to 1: it comes and goes smoothly.
pub fn strength(kind: Kind, age: i64) -> f64 {
    let (rise, fall) = match kind {
        Kind::Tornado => (160.0, 160.0),
        Kind::Earthquake => (40.0, 120.0),
        _ => (100.0, 100.0),
    };
    let age = age as f64;
    let left = kind.life() as f64 - age;
    (age / rise).min(left / fall).clamp(0.0, 1.0)
}

/// Whether a disaster comes in this minute, when one comes every `days` days on average.
pub fn comes(days: i32, roll: f64) -> bool {
    days > 0 && roll * f64::from(days) * 20.0 < 1.0
}

/// Which one, by day or by night.
pub fn which(night: bool, blocks: bool, dice: &mut Dice) -> Kind {
    let all: Vec<Kind> = Kind::ALL
        .into_iter()
        .filter(|kind| *kind != Kind::BloodMoon || night)
        .filter(|kind| kind.spares_blocks() || blocks)
        // A volcano stays for good: it is the rare one.
        .filter(|kind| *kind != Kind::Volcano || dice.one_in(3))
        .collect();
    dice.pick(&all).unwrap_or(Kind::Superstorm)
}

/// The eight winds from the one who looks to a place: x is east and z south.
pub fn wind_rose(dx: f64, dz: f64) -> &'static str {
    const NAMES: [&str; 8] = [
        "east",
        "south_east",
        "south",
        "south_west",
        "west",
        "north_west",
        "north",
        "north_east",
    ];
    let eighth = (dz.atan2(dx) / std::f64::consts::FRAC_PI_4).round() as i32;
    NAMES[eighth.rem_euclid(8) as usize]
}

/// How high a tornado reaches, and how far its wind does.
pub const TALL: f64 = 62.0;
pub const REACH: f64 = 26.0;

/// The funnel's radius `up` blocks over its foot.
pub fn funnel(up: f64, power: f64) -> f64 {
    let h = (up / TALL).clamp(0.0, 1.0);
    (1.8 + 15.0 * h.powf(1.6)) * (0.35 + 0.65 * power)
}

/// The speed the wind of a tornado gives, in blocks a tick, to what is at `rel` from its foot.
pub fn wind(rel: V3, power: f64) -> Option<V3> {
    let [x, y, z] = rel;
    let far = x.hypot(z);
    let reach = REACH * (0.5 + 0.5 * power);
    if far > reach || !(-6.0..TALL).contains(&y) {
        return None;
    }
    let near = 1.0 - far / reach;
    let (ox, oz) = if far < 0.01 {
        (1.0, 0.0)
    } else {
        (x / far, z / far)
    };
    // Towards the funnel's wall, whichever side of it this is on: in below, thrown out above.
    let wall = funnel(y.max(0.0), power) + 1.5;
    let pull = if y > TALL * 0.55 {
        0.9
    } else {
        ((wall - far) * 0.09).clamp(-0.5, 0.35)
    };
    let turn = 0.25 + 0.85 * near;
    let lift = if far < wall + 5.0 {
        0.18 + 0.5 * near
    } else {
        0.02
    };
    Some([
        (ox * pull - oz * turn) * power,
        lift * power,
        (oz * pull + ox * turn) * power,
    ])
}

/// How easily the wind takes a block, by its id: the tornado's power above which it goes, none for
/// what stays.
pub fn looseness(id: &str) -> Option<f64> {
    let id = id.strip_prefix("minecraft:")?;
    let has = |words: &[&str]| words.iter().any(|word| id.contains(word));
    if kept(id)
        || has(&[
            "ore",
            "stone",
            "slate",
            "brick",
            "concrete",
            "terracotta",
            "_block",
        ]) && !has(&["grass_block"])
    {
        return None;
    }
    if has(&[
        "leaves", "vine", "wool", "carpet", "hay", "bamboo", "cactus", "pumpkin", "melon",
    ]) {
        return Some(0.15);
    }
    if has(&["glass", "fence", "door", "sand", "gravel", "snow"]) {
        return Some(0.45);
    }
    if has(&[
        "planks",
        "_log",
        "_wood",
        "stairs",
        "slab",
        "dirt",
        "grass_block",
        "podzol",
    ]) {
        return Some(0.7);
    }
    None
}

/// Blocks no disaster takes: what holds a player's things, and what the game needs.
pub fn kept(id: &str) -> bool {
    const KEPT: [&str; 22] = [
        "chest",
        "barrel",
        "shulker_box",
        "furnace",
        "smoker",
        "hopper",
        "dispenser",
        "dropper",
        "bedrock",
        "obsidian",
        "portal",
        "spawner",
        "vault",
        "command",
        "barrier",
        "beacon",
        "_bed",
        "enchanting",
        "anvil",
        "lectern",
        "structure",
        "jigsaw",
    ];
    KEPT.iter().any(|word| id.contains(word))
}

/// A piece of the crack an earthquake opens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crack {
    pub x: i32,
    pub z: i32,
    pub deep: i32,
}

/// The columns of a crack from `at`, in the order they open.
pub fn crack(at: V3, dice: &mut Dice) -> Vec<Crack> {
    let mut yaw = dice.between(0.0, std::f64::consts::TAU);
    let steps = dice.between(34.0, 52.0) as i32;
    let [mut x, _, mut z] = at;
    // Its middle is what is near the place.
    x -= yaw.cos() * f64::from(steps) / 2.0;
    z -= yaw.sin() * f64::from(steps) / 2.0;
    let mut all: Vec<Crack> = Vec::new();
    for step in 0..steps {
        let along = f64::from(step) / f64::from(steps - 1);
        // Widest and deepest in its middle.
        let open = (along * std::f64::consts::PI).sin();
        let half = 0.5 + 1.9 * open;
        for side in -3..=3 {
            let side = f64::from(side);
            if side.abs() > half {
                continue;
            }
            let (cx, cz) = (x - yaw.sin() * side, z + yaw.cos() * side);
            let deep = 4.0 + 20.0 * open * (1.0 - side.abs() / 5.0) + dice.between(0.0, 3.0);
            let found = Crack {
                x: cx.floor() as i32,
                z: cz.floor() as i32,
                deep: deep as i32,
            };
            if !all.iter().any(|c| (c.x, c.z) == (found.x, found.z)) {
                all.push(found);
            }
        }
        yaw += dice.between(-0.38, 0.38);
        x += yaw.cos();
        z += yaw.sin();
    }
    all
}

pub const CRATER: f64 = 3.2;

/// A column of a volcano: where from its middle, and how high it ends over the ground there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Column {
    pub x: i32,
    pub z: i32,
    pub high: i32,
    pub crater: bool,
}

/// A cone with uneven slopes and a crater.
pub fn volcano(dice: &mut Dice) -> Vec<Column> {
    let wide = dice.between(15.0, 19.0);
    let peak = dice.between(17.0, 22.0);
    let bumps = [dice.roll() * 6.0, dice.roll() * 6.0];
    let reach = wide.ceil() as i32 + 3;
    let mut all = Vec::new();
    for x in -reach..=reach {
        for z in -reach..=reach {
            let far = f64::from(x).hypot(f64::from(z));
            let turn = f64::from(z).atan2(f64::from(x));
            let edge = wide
                * (1.0
                    + 0.09 * (turn * 3.0 + bumps[0]).sin()
                    + 0.06 * (turn * 7.0 + bumps[1]).sin());
            if far >= edge {
                continue;
            }
            let crater = far < CRATER;
            let slope = (1.0 - (far - CRATER).max(0.0) / (edge - CRATER)).powf(1.35);
            let high = if crater {
                peak - 4.0
            } else {
                peak * slope + dice.roll()
            };
            all.push(Column {
                x,
                z,
                high: (high as i32).max(1),
                crater,
            });
        }
    }
    all
}

/// How much of the cone stands `age` ticks after the start: it grows in the first half.
pub fn grown(age: i64) -> f64 {
    let t = (age as f64 / (Kind::Volcano.life() as f64 * 0.4)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What a volcano is made of, `up` blocks over the ground of a column `high` tall.
pub fn rock(column: Column, up: i32, dice: &mut Dice) -> &'static str {
    let top = up + 1 >= column.high;
    if column.crater && top {
        return "minecraft:lava";
    }
    let roll = dice.roll();
    if top {
        return match roll {
            r if r < 0.12 => "minecraft:magma_block",
            r if r < 0.55 => "minecraft:basalt",
            _ => "minecraft:blackstone",
        };
    }
    match roll {
        r if r < 0.012 => "minecraft:diamond_ore",
        r if r < 0.04 => "minecraft:gold_ore",
        r if r < 0.08 => "minecraft:iron_ore",
        r if r < 0.16 => "minecraft:magma_block",
        r if r < 0.4 => "minecraft:tuff",
        _ => "minecraft:blackstone",
    }
}

/// How hard the ground shakes for one `far` blocks away.
pub fn shaking(kind: Kind, far: f64, power: f64) -> f64 {
    let (reach, most) = match kind {
        Kind::Earthquake => (180.0, 1.0),
        Kind::Volcano => (140.0, 0.4),
        Kind::Tornado => (60.0, 0.45),
        _ => return 0.0,
    };
    most * power * (1.0 - far / reach).clamp(0.0, 1.0)
}

/// A meteor on its way: from where, to where, and when it lands.
#[derive(Clone, Copy, Debug)]
pub struct Meteor {
    pub from: V3,
    pub to: V3,
    pub lands: i64,
    pub size: f64,
}

/// Ticks a meteor flies.
pub const FLIGHT: i64 = 50;

pub fn meteor(to: V3, now: i64, great: bool, dice: &mut Dice) -> Meteor {
    let mut from = dice.around(to, 60.0, 100.0);
    from[1] += 130.0;
    let size = if great { 5.0 } else { dice.between(1.4, 3.0) };
    Meteor {
        from,
        to,
        lands: now + FLIGHT,
        size,
    }
}

/// What is left in the crater, `far` blocks from its middle (0 to 1 of its radius).
pub fn meteorite(far: f64, great: bool, dice: &mut Dice) -> Option<&'static str> {
    let roll = dice.roll();
    if far < 0.35 {
        return Some(match roll {
            r if great && r < 0.3 => "minecraft:ancient_debris",
            r if great && r < 0.5 => "minecraft:diamond_ore",
            r if r < 0.55 => "minecraft:raw_iron_block",
            r if r < 0.7 => "minecraft:gold_ore",
            _ => "minecraft:magma_block",
        });
    }
    match roll {
        r if r < 0.35 => Some("minecraft:magma_block"),
        r if r < 0.7 => Some("minecraft:blackstone"),
        _ => None,
    }
}

/// The monsters of a blood moon.
pub const MONSTERS: [&str; 6] = [
    "minecraft:zombie",
    "minecraft:zombie",
    "minecraft:skeleton",
    "minecraft:spider",
    "minecraft:creeper",
    "minecraft:husk",
];
/// What some of them drop.
pub const TREASURES: [(&str, u32); 6] = [
    ("minecraft:emerald", 3),
    ("minecraft:gold_ingot", 4),
    ("minecraft:iron_ingot", 6),
    ("minecraft:diamond", 1),
    ("minecraft:golden_apple", 1),
    ("minecraft:experience_bottle", 6),
];

/// Is it night, for a blood moon?
pub fn night(day_time: i64) -> bool {
    (13_000..23_000).contains(&day_time.rem_euclid(24_000))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wind_turns_lifts_and_stops_at_its_reach() {
        // East of the funnel, it pushes south (+z) and up.
        let v = wind([6.0, 2.0, 0.0], 1.0).unwrap();
        assert!(v[2] > 0.4 && v[1] > 0.2, "{v:?}");
        // Outside the wall it is pulled in, high up it is thrown out.
        assert!(v[0] < 0.0);
        assert!(wind([10.0, 50.0, 0.0], 1.0).unwrap()[0] > 0.5);
        assert_eq!(wind([40.0, 2.0, 0.0], 1.0), None);
        assert_eq!(wind([0.0, 80.0, 0.0], 1.0), None);
        assert!(
            wind([0.0, 1.0, 0.0], 1.0)
                .unwrap()
                .iter()
                .all(|v| v.is_finite())
        );
    }

    #[test]
    fn it_takes_leaves_before_logs_and_never_a_chest() {
        assert!(looseness("minecraft:oak_leaves") < looseness("minecraft:oak_log"));
        for id in [
            "chest",
            "stone",
            "deepslate_iron_ore",
            "red_bed",
            "bedrock",
            "iron_block",
            "stone_brick_stairs",
            "sandstone",
        ] {
            assert_eq!(looseness(&format!("minecraft:{id}")), None, "{id}");
        }
        assert_eq!(looseness("minecraft:grass_block"), Some(0.7));
        assert_eq!(looseness("some_mod:machine"), None);
    }

    #[test]
    fn directions_follow_the_map() {
        // Minecraft: +x is east, +z is south.
        assert_eq!(wind_rose(5.0, 0.0), "east");
        assert_eq!(wind_rose(0.0, 5.0), "south");
        assert_eq!(wind_rose(-5.0, -5.0), "north_west");
        assert_eq!(wind_rose(-5.0, 0.1), "west");
    }

    #[test]
    fn a_crack_is_one_long_line_of_columns() {
        let all = crack([100.0, 64.0, -50.0], &mut Dice(7));
        assert!((40..400).contains(&all.len()), "{}", all.len());
        // Each touches one opened before it.
        for (i, c) in all.iter().enumerate().skip(1) {
            assert!(
                all[..i]
                    .iter()
                    .any(|b| (b.x - c.x).abs() <= 2 && (b.z - c.z).abs() <= 2)
            );
            assert!((4..=28).contains(&c.deep));
        }
        let middle = all
            .iter()
            .map(|c| f64::from(c.x - 100).hypot(f64::from(c.z + 50)))
            .fold(99.0, f64::min);
        assert!(middle < 20.0, "{middle}");
    }

    #[test]
    fn a_volcano_is_a_cone_with_lava_on_top() {
        let all = volcano(&mut Dice(3));
        let at = |x, z| *all.iter().find(|c| (c.x, c.z) == (x, z)).unwrap();
        assert!(at(0, 0).crater && at(0, 0).high < at(4, 0).high);
        assert!(at(4, 0).high > at(10, 0).high && at(10, 0).high > at(14, 0).high);
        assert_eq!(
            rock(at(0, 0), at(0, 0).high - 1, &mut Dice(1)),
            "minecraft:lava"
        );
        assert_ne!(rock(at(0, 0), 1, &mut Dice(1)), "minecraft:lava");
        assert_eq!((grown(0), grown(Kind::Volcano.life())), (0.0, 1.0));
    }

    #[test]
    fn they_come_as_often_as_asked() {
        let mut dice = Dice(42);
        // Every 3 days of 20 minutes: one minute in 60.
        let came = (0..60_000).filter(|_| comes(3, dice.roll())).count();
        assert!((850..1150).contains(&came), "{came}");
        assert!(!comes(0, 0.0));
        for _ in 0..500 {
            assert_ne!(which(false, true, &mut dice), Kind::BloodMoon);
            assert_ne!(which(true, false, &mut dice), Kind::Volcano);
        }
    }

    #[test]
    fn it_comes_and_goes() {
        for kind in Kind::ALL {
            assert_eq!((strength(kind, 0), strength(kind, kind.life())), (0.0, 0.0));
            assert_eq!(strength(kind, kind.life() / 2), 1.0);
            assert_eq!(Kind::numbered(kind.number()), Some(kind));
        }
        assert_eq!(Kind::numbered(-1), None);
        assert!(shaking(Kind::Earthquake, 10.0, 1.0) > shaking(Kind::Earthquake, 100.0, 1.0));
    }
}
