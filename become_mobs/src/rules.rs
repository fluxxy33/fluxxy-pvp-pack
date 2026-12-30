//! What each form can do, and how its body moves. No game in here.
//!
//! Sizes, health and strength are the game's own for each kind; only what a player gains is listed.

/// What being a kind of mob gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gift {
    Fly,
    Swim,
    Fireproof,
    /// Falls don't hurt.
    Light,
    Climb,
    Leap,
    Fast,
    NightSight,
}

impl Gift {
    pub const ALL: [Self; 8] = [
        Self::Fly,
        Self::Swim,
        Self::Fireproof,
        Self::Light,
        Self::Climb,
        Self::Leap,
        Self::Fast,
        Self::NightSight,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Fly => "fly",
            Self::Swim => "swim",
            Self::Fireproof => "fireproof",
            Self::Light => "light",
            Self::Climb => "climb",
            Self::Leap => "leap",
            Self::Fast => "fast",
            Self::NightSight => "night_sight",
        }
    }

    fn kinds(self) -> &'static [&'static str] {
        match self {
            Self::Fly => &[
                "allay", "bat", "bee", "blaze", "ghast", "happy_ghast", "parrot", "phantom", "vex",
                "wither",
            ],
            Self::Swim => &[
                "axolotl", "cod", "dolphin", "drowned", "elder_guardian", "frog", "glow_squid",
                "guardian", "nautilus", "pufferfish", "salmon", "squid", "tadpole",
                "tropical_fish", "turtle", "zombie_nautilus",
            ],
            Self::Fireproof => &[
                "blaze", "ghast", "magma_cube", "strider", "warden", "wither", "wither_skeleton",
                "zoglin", "zombified_piglin",
            ],
            Self::Light => &[
                "allay", "bat", "bee", "blaze", "breeze", "cat", "chicken", "ghast", "goat",
                "happy_ghast", "iron_golem", "magma_cube", "ocelot", "parrot", "phantom",
                "shulker", "slime", "snow_golem", "sulfur_cube", "vex", "wither",
            ],
            Self::Climb => &["cave_spider", "spider"],
            Self::Leap => &[
                "breeze", "camel", "donkey", "frog", "goat", "horse", "magma_cube", "mule",
                "rabbit", "skeleton_horse", "slime", "sulfur_cube", "zombie_horse",
            ],
            Self::Fast => &[
                "camel", "cat", "donkey", "enderman", "fox", "horse", "mule", "ocelot", "rabbit",
                "skeleton_horse", "wolf", "zombie_horse",
            ],
            Self::NightSight => &[
                "bat", "cat", "cave_spider", "enderman", "fox", "ocelot", "phantom", "spider",
                "warden",
            ],
        }
    }

    pub fn of(self, kind: &str) -> bool {
        self.kinds().contains(&name(kind))
    }
}

/// What the power key does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    Explode,
    Teleport,
    SmallFireball,
    Fireball,
    WitherSkull,
    Arrow,
    Snowball,
    WindCharge,
    Spit,
    Fangs,
    SonicBoom,
    LayEgg,
}

impl Power {
    pub fn of(kind: &str) -> Option<Self> {
        Some(match name(kind) {
            "creeper" => Self::Explode,
            "enderman" => Self::Teleport,
            "blaze" => Self::SmallFireball,
            "ghast" => Self::Fireball,
            "wither" => Self::WitherSkull,
            "skeleton" | "stray" | "bogged" | "parched" => Self::Arrow,
            "snow_golem" => Self::Snowball,
            "breeze" => Self::WindCharge,
            "llama" | "trader_llama" => Self::Spit,
            "evoker" => Self::Fangs,
            "warden" => Self::SonicBoom,
            "chicken" => Self::LayEgg,
            _ => return None,
        })
    }

    /// Ticks until the next.
    pub fn rest(self) -> u64 {
        match self {
            Self::Explode => 100,
            Self::Teleport => 20,
            Self::SmallFireball | Self::Arrow => 15,
            Self::Fireball | Self::WitherSkull | Self::Fangs => 40,
            Self::Snowball => 5,
            Self::WindCharge | Self::Spit => 20,
            Self::SonicBoom => 100,
            Self::LayEgg => 600,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Explode => "explode",
            Self::Teleport => "teleport",
            Self::SmallFireball | Self::Fireball => "fireball",
            Self::WitherSkull => "wither_skull",
            Self::Arrow => "arrow",
            Self::Snowball => "snowball",
            Self::WindCharge => "wind_charge",
            Self::Spit => "spit",
            Self::Fangs => "fangs",
            Self::SonicBoom => "sonic_boom",
            Self::LayEgg => "lay_egg",
        }
    }
}

/// The kind without its namespace.
pub fn name(kind: &str) -> &str {
    kind.strip_prefix("minecraft:").unwrap_or(kind)
}

/// Kinds that are no form: not mobs, or too big for any world to hold.
pub fn never(kind: &str) -> bool {
    !kind.starts_with("minecraft:")
        || matches!(
            name(kind),
            "player" | "mannequin" | "armor_stand" | "ender_dragon" | "giant"
        )
}

/// The form of a player who was killed, as one word a mob's id can't be mistaken for.
pub fn person_form(uuid: u128, name: &str) -> String {
    format!("player:{uuid:032x}:{name}")
}

/// Who a form is, when it is a player.
pub fn person(kind: &str) -> Option<(u128, &str)> {
    let (uuid, name) = kind.strip_prefix("player:")?.split_once(':')?;
    Some((u128::from_str_radix(uuid, 16).ok()?, name))
}

/// Adds a form to those won. A player who changed their name takes the place of the old one.
/// Whether it is new.
pub fn win(won: &mut Vec<String>, kind: &str) -> bool {
    let who = person(kind).map(|(uuid, _)| uuid);
    let same = |had: &&mut String| {
        *had == kind || who.is_some() && person(had).map(|(uuid, _)| uuid) == who
    };
    if let Some(had) = won.iter_mut().find(same) {
        kind.clone_into(had);
        return false;
    }
    won.push(kind.to_owned());
    true
}

/// The sound a kind makes on its own.
pub fn voice(kind: &str) -> String {
    let what = match name(kind) {
        "creeper" => "creeper.primed",
        "slime" => "slime.squish",
        "magma_cube" => "magma_cube.squish",
        "turtle" => "turtle.ambient_land",
        "cod" => "cod.flop",
        "salmon" => "salmon.flop",
        "tropical_fish" => "tropical_fish.flop",
        "pufferfish" => "puffer_fish.blow_up",
        "tadpole" => "tadpole.flop",
        "iron_golem" => "iron_golem.repair",
        "mooshroom" => "cow.ambient",
        "cave_spider" => "spider.ambient",
        "trader_llama" => "llama.ambient",
        "allay" => "allay.ambient_without_item",
        "bee" => "bee.loop",
        "axolotl" => "axolotl.idle_air",
        "camel" => "camel.ambient",
        "frog" => "frog.ambient",
        "goat" => "goat.ambient",
        other => return format!("minecraft:entity.{other}.ambient"),
    };
    format!("minecraft:entity.{what}")
}

/// A form's health for a player who had `now` of `most`: the same share of it.
pub fn share(now: f32, most: f32, next: f32) -> f32 {
    if most <= 0.0 {
        return next;
    }
    (now / most * next).clamp(1.0_f32.min(next), next)
}

/// Whether `text` finds a form: any part of its name in the player's language, or of its id.
pub fn finds(query: &str, title: &str, kind: &str) -> bool {
    let query = query.trim().to_lowercase();
    title.to_lowercase().contains(&query) || name(kind).replace('_', " ").contains(&query)
}

/// The models a kind is made of, and what each is painted with: what a player sees of their own
/// body from behind. Others see the game's own mob.
pub fn body(kind: &str) -> Vec<(String, String)> {
    let kind = name(kind);
    let skin = match kind {
        "cow" | "pig" | "chicken" => format!("{kind}/{kind}_temperate"),
        "frog" => "frog/frog_temperate".into(),
        "mooshroom" => "cow/mooshroom_red".into(),
        "axolotl" => "axolotl/axolotl_lucy".into(),
        "cat" => "cat/cat_tabby".into(),
        "ocelot" => "cat/ocelot".into(),
        "llama" | "trader_llama" => "llama/llama_creamy".into(),
        "parrot" => "parrot/parrot_red_blue".into(),
        "rabbit" => "rabbit/rabbit_brown".into(),
        "polar_bear" => "bear/polarbear".into(),
        "donkey" | "mule" => format!("horse/{kind}"),
        "horse" => "horse/horse_brown".into(),
        "skeleton_horse" => "horse/horse_skeleton".into(),
        "zombie_horse" => "horse/horse_zombie".into(),
        "camel_husk" => "camel/camel_husk".into(),
        "cod" | "salmon" | "pufferfish" => format!("fish/{kind}"),
        "tropical_fish" => "fish/tropical_a".into(),
        "elder_guardian" => "guardian/guardian_elder".into(),
        "happy_ghast" => "ghast/happy_ghast".into(),
        "glow_squid" => "squid/glow_squid".into(),
        "magma_cube" => "slime/magmacube".into(),
        "zoglin" => "hoglin/zoglin".into(),
        "zombie_nautilus" => "nautilus/zombie_nautilus".into(),
        "cave_spider" => "spider/cave_spider".into(),
        "stray" | "bogged" | "parched" | "wither_skeleton" => format!("skeleton/{kind}"),
        "drowned" | "husk" | "frostbite" => format!("zombie/{kind}"),
        "piglin_brute" | "zombified_piglin" => format!("piglin/{kind}"),
        "evoker" | "illusioner" | "pillager" | "ravager" | "vex" | "vindicator" => {
            format!("illager/{kind}")
        }
        "sulfur_cube" => "sulfur_cube/sulfur_cube_inner".into(),
        _ => format!("{kind}/{kind}"),
    };
    let layer = match kind {
        "pufferfish" => "pufferfish_big",
        "tropical_fish" => "tropical_fish_small",
        "camel_husk" => "camel",
        _ => kind,
    };
    let mut all = vec![(format!("minecraft:{layer}#main"), format!("entity/{skin}"))];
    if kind == "sheep" {
        all.push(("minecraft:sheep#wool".into(), "entity/sheep/sheep_wool".into()));
    }
    all
}

/// Parts drawn by something else, or only at times.
pub fn hides(kind: &str, path: &str) -> bool {
    let part = path.rsplit('/').next().unwrap_or(path);
    match name(kind) {
        "evoker" | "illusioner" | "vindicator" => matches!(part, "right_arm" | "left_arm"),
        "pillager" => part == "arms",
        "breeze" => part == "wind_body",
        "turtle" => part == "egg_belly",
        "donkey" | "mule" | "llama" | "trader_llama" => part.ends_with("_chest"),
        _ => false,
    }
}

/// Whether a part has no place of its own, but the one [`moves`] gives.
pub fn circles(kind: &str, part: &str) -> bool {
    name(kind) == "blaze" && part.starts_with("part")
}

/// How much bigger than its model a kind is drawn.
pub fn grows(kind: &str) -> f32 {
    if name(kind) == "wither" { 2.0 } else { 1.0 }
}

/// How far down a model is drawn from where it was made, in blocks.
pub fn drop(kind: &str) -> f32 {
    if name(kind) == "phantom" { 1.3125 } else { 0.0 }
}

/// What moves a body this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Motion {
    /// How far the legs have gone, and how fast they go.
    pub walked: f32,
    pub speed: f32,
    /// Ticks lived.
    pub age: f32,
    /// The head's turn and pitch, in radians.
    pub yaw: f32,
    pub pitch: f32,
    pub grounded: bool,
}

/// How far a part has moved and turned from where it rests: its place in texels, then its turns in
/// radians. None for a part that stays.
pub fn moves(kind: &str, path: &str, at: Motion) -> Option<([f32; 3], [f32; 3])> {
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
    let kind = name(kind);
    let part = path.rsplit('/').next().unwrap_or(path);
    let above = path.strip_suffix(part).unwrap_or_default();
    let step = at.walked * 0.6662;
    let swing = 1.4 * at.speed.min(1.0);
    let turn = |x: f32, y: f32, z: f32| Some(([0.0; 3], [x, y, z]));
    // Rods that circle a blaze, three rings of four.
    if kind == "blaze"
        && let Some(i) = part.strip_prefix("part").and_then(|i| i.parse::<u8>().ok())
    {
        let i = f32::from(i);
        let (angle, wide, high) = match i {
            0.0..4.0 => (-0.1 * PI * at.age, 9.0, -2.0 + ((i * 2.0 + at.age) * 0.25).cos()),
            4.0..8.0 => (
                FRAC_PI_4 + 0.03 * PI * at.age,
                7.0,
                2.0 + ((i * 2.0 + at.age) * 0.25).cos(),
            ),
            _ => (
                0.47 - 0.05 * PI * at.age,
                5.0,
                11.0 + ((i * 1.5 + at.age) * 0.5).cos(),
            ),
        };
        let angle = angle + i * FRAC_PI_2;
        return Some(([angle.cos() * wide, high, angle.sin() * wide], [0.0; 3]));
    }
    if part.starts_with("tentacle") {
        let i = f32::from(part.as_bytes().last().copied().unwrap_or(0) - b'0');
        return turn(0.2 * (at.age * 0.3 + i).sin() + 0.4, 0.0, 0.0);
    }
    if part.starts_with("segment") {
        let i = f32::from(part.as_bytes().last().copied().unwrap_or(0) - b'0');
        return turn(0.0, (at.age * 0.9 + i * 0.47).cos() * 0.15, 0.0);
    }
    let heads = ["head", "head_parts", "center_head", "left_head", "right_head"];
    if heads.contains(&part) && !above.contains("head") && kind != "shulker" {
        return turn(at.pitch, at.yaw, 0.0);
    }
    if let Some(side) = part.strip_suffix("_leg") {
        if kind.ends_with("spider") {
            // In turn along the body, each side against the other.
            let nth = match side {
                s if s.ends_with("middle_hind") => 1.0,
                s if s.ends_with("middle_front") => 2.0,
                s if s.ends_with("hind") => 0.0,
                _ => 3.0,
            };
            let phase = nth * FRAC_PI_2;
            let sign = if side.starts_with("right") { 1.0 } else { -1.0 };
            let y = -(step * 2.0 + phase).cos() * 0.4 * at.speed.min(1.0) * sign;
            let z = (step + phase).sin().abs() * 0.4 * at.speed.min(1.0) * sign;
            return turn(0.0, y, z);
        }
        let first = matches!(side, "right" | "right_hind" | "left_front" | "right_mid");
        let phase = if first { 0.0 } else { PI };
        return turn((step + phase).cos() * swing, 0.0, 0.0);
    }
    if part == "right_arm" || part == "left_arm" {
        let right = part == "right_arm";
        let phase = if right { PI } else { 0.0 };
        let undead = matches!(kind, "zombie" | "husk" | "drowned" | "zombie_villager" | "frostbite");
        let sway = (at.age * 0.09).cos() * 0.05 + 0.05;
        let sway = if right { sway } else { -sway };
        return if undead {
            turn(-FRAC_PI_2 + (at.age * 0.067).sin() * 0.05, 0.0, sway)
        } else {
            turn((step + phase).cos() * swing * 0.7, 0.0, sway)
        };
    }
    if part.contains("wing") && !part.ends_with("_tip") {
        let sign = if part.starts_with("right") { 1.0 } else { -1.0 };
        let beat = match kind {
            "bat" | "allay" | "vex" => {
                return turn(0.0, sign * ((at.age * 1.3).cos() * 0.6 - 0.3), 0.0);
            }
            "phantom" => return turn(0.0, 0.0, sign * (at.age * 0.13).cos() * 0.28),
            "bee" if !at.grounded => (at.age * 2.1).cos() * 0.47,
            _ if at.grounded => return None,
            _ => (at.age * 1.0).sin() * 0.6 + 0.7,
        };
        return turn(0.0, 0.0, sign * beat);
    }
    if part.starts_with("tail") || part == "body_back" {
        let fish = matches!(
            kind,
            "cod" | "salmon" | "tropical_fish" | "tadpole" | "axolotl" | "guardian"
                | "elder_guardian"
        );
        if above.contains("tail") && !fish || kind == "phantom" {
            return None;
        }
        return if fish {
            turn(0.0, -0.35 * (at.age * 0.6).sin(), 0.0)
        } else if kind == "dolphin" {
            turn(-0.1 - 0.2 * (at.age * 0.3).cos(), 0.0, 0.0)
        } else {
            turn(0.0, (at.age * 0.1).sin() * 0.08 + step.cos() * 0.3 * at.speed, 0.0)
        };
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gifts_are_what_the_mobs_do() {
        let has = |kind: &str| -> Vec<&str> {
            let all = Gift::ALL.into_iter().filter(|gift| gift.of(kind));
            all.map(Gift::key).collect()
        };
        assert_eq!(has("minecraft:parrot"), ["fly", "light"]);
        assert_eq!(has("minecraft:spider"), ["climb", "night_sight"]);
        assert_eq!(has("minecraft:dolphin"), ["swim"]);
        assert!(has("minecraft:cow").is_empty());
        assert_eq!(Power::of("minecraft:creeper"), Some(Power::Explode));
        assert_eq!(Power::of("minecraft:cow"), None);
    }

    #[test]
    fn who_flies_never_falls_to_death() {
        for kind in Gift::Fly.kinds() {
            assert!(Gift::Light.of(kind), "{kind}");
        }
    }

    #[test]
    fn a_change_of_form_heals_and_kills_no_one() {
        assert_eq!(share(20.0, 20.0, 4.0), 4.0);
        assert_eq!(share(10.0, 20.0, 100.0), 50.0);
        assert_eq!(share(1.0, 100.0, 4.0), 1.0);
    }

    #[test]
    fn players_and_dragons_are_no_forms() {
        assert!(never("minecraft:player") && never("minecraft:ender_dragon"));
        assert!(never("mymod:robot"));
        assert!(!never("minecraft:zombie"));
    }

    #[test]
    fn a_form_is_found_by_its_name_or_its_id() {
        assert!(finds("vach", "Vache", "minecraft:cow"));
        assert!(finds("cow", "Vache", "minecraft:cow"));
        assert!(finds("", "Vache", "minecraft:cow"));
        assert!(!finds("pig", "Vache", "minecraft:cow"));
        assert!(finds("iron g", "Golem de fer", "minecraft:iron_golem"));
    }

    #[test]
    fn legs_go_in_pairs_and_stand_still() {
        let walks = Motion {
            walked: 1.0,
            speed: 0.8,
            ..Motion::default()
        };
        let leg = |part, at| moves("minecraft:cow", part, at).unwrap().1[0];
        let (a, b) = (leg("right_hind_leg", walks), leg("left_front_leg", walks));
        assert_eq!(a, b);
        assert!((a + leg("left_hind_leg", walks)).abs() < 1e-5 && a.abs() > 0.5);
        assert_eq!(leg("right_hind_leg", Motion::default()), 0.0);
    }

    #[test]
    fn a_head_in_a_head_turns_once() {
        let looks = Motion {
            yaw: 1.0,
            ..Motion::default()
        };
        assert!(moves("minecraft:horse", "head_parts", looks).is_some());
        assert_eq!(moves("minecraft:horse", "head_parts/head", looks), None);
        assert!(moves("minecraft:warden", "bone/body/head", looks).is_some());
    }

    #[test]
    fn a_player_is_a_form_once() {
        let steve = person_form(0xab, "Steve");
        assert_eq!(person(&steve), Some((0xab, "Steve")));
        assert_eq!(person("minecraft:cow"), None);
        assert_eq!(person("player:zz:Steve"), None);
        assert!(never(&steve), "no mob is a player");
        assert!(Gift::ALL.into_iter().all(|gift| !gift.of(&steve)));
        assert_eq!(Power::of(&steve), None);
        let mut won = vec!["minecraft:cow".to_owned()];
        assert!(win(&mut won, &steve));
        assert!(!win(&mut won, "minecraft:cow"));
        assert!(!win(&mut won, &person_form(0xab, "Alex")));
        assert_eq!(won, ["minecraft:cow", &person_form(0xab, "Alex")]);
    }
}
