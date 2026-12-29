//! What glows, in which colour and how far: no game types here.

/// Which items the player wants to see glow.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wanted {
    Rare,
    Valuable,
    All,
}

/// How much an item matters: the taller its beam.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Worth {
    Plain,
    Valuable,
    Uncommon,
    Rare,
    Epic,
}

impl Worth {
    /// The beam's height in blocks at 100 %. A plain item only glows on the ground.
    pub fn height(self) -> f64 {
        match self {
            Self::Plain => 0.0,
            Self::Valuable => 2.2,
            Self::Uncommon => 2.8,
            Self::Rare => 4.0,
            Self::Epic => 5.5,
        }
    }

    pub fn wanted(self, wanted: Wanted) -> bool {
        match wanted {
            Wanted::Rare => self >= Self::Uncommon,
            Wanted::Valuable => self > Self::Plain,
            Wanted::All => true,
        }
    }
}

/// Items the game calls common that nobody wants to leave behind, by a part of their name.
const VALUABLE: [(&str, u32); 13] = [
    ("netherite", 0xB48CD2),
    ("ancient_debris", 0xC98A6B),
    ("diamond", 0x4AEDD9),
    ("emerald", 0x3EE46D),
    ("shulker", 0xC77DD8),
    ("golden_apple", 0xFFC83D),
    ("ender_pearl", 0x2FB8A0),
    ("ender_eye", 0x7FD96B),
    ("obsidian", 0x8A5CD6),
    ("end_crystal", 0xF2A6E8),
    ("respawn_anchor", 0xA05CFF),
    ("blaze_rod", 0xFFB02E),
    ("spawner", 0x6FA8FF),
];

/// The colour of the item `id` if it is one of the valuable ones.
pub fn valuable(id: &str) -> Option<u32> {
    let path = id.rsplit(':').next().unwrap_or(id);
    let found = VALUABLE.iter().find(|(part, _)| path.contains(part));
    found.map(|(_, color)| *color)
}

/// A text component's colour: one of the game's sixteen names, or `#RRGGBB`.
pub fn text_color(name: &str) -> Option<u32> {
    if let Some(hex) = name.strip_prefix('#') {
        return u32::from_str_radix(hex, 16).ok().filter(|c| *c <= 0xFFFFFF);
    }
    Some(match name {
        "black" => 0x000000,
        "dark_blue" => 0x0000AA,
        "dark_green" => 0x00AA00,
        "dark_aqua" => 0x00AAAA,
        "dark_red" => 0xAA0000,
        "dark_purple" => 0xAA00AA,
        "gold" => 0xFFAA00,
        "gray" => 0xAAAAAA,
        "dark_gray" => 0x555555,
        "blue" => 0x5555FF,
        "green" => 0x55FF55,
        "aqua" => 0x55FFFF,
        "red" => 0xFF5555,
        "light_purple" => 0xFF55FF,
        "yellow" => 0xFFFF55,
        "white" => 0xFFFFFF,
        _ => return None,
    })
}

/// The colour a name starts in when it is written with the old `§` codes, as servers still do.
pub fn legacy_color(name: &str) -> Option<u32> {
    const NAMES: [&str; 16] = [
        "black",
        "dark_blue",
        "dark_green",
        "dark_aqua",
        "dark_red",
        "dark_purple",
        "gold",
        "gray",
        "dark_gray",
        "blue",
        "green",
        "aqua",
        "red",
        "light_purple",
        "yellow",
        "white",
    ];
    let mut chars = name.chars();
    let mut color = None;
    while let Some('§') = chars.next() {
        match chars.next()?.to_digit(16) {
            Some(code) => color = text_color(NAMES[code as usize]),
            // Bold and the like, in front of or behind the colour.
            None => continue,
        }
    }
    color
}

/// Without the `§` codes, which world text would show as they are.
pub fn without_codes(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut chars = name.chars();
    while let Some(c) = chars.next() {
        if c == '§' {
            chars.next();
        } else {
            out.push(c);
        }
    }
    out
}

/// Lightened until it reads as light: a beam of black or dark blue would be invisible.
pub fn bright(color: u32) -> u32 {
    let parts = [16, 8, 0].map(|by| (color >> by & 0xFF) as f32);
    let most = parts.iter().copied().fold(0.0, f32::max);
    if most >= 200.0 {
        return color;
    }
    let lift = 200.0 - most;
    parts
        .iter()
        .fold(0, |rgb, part| rgb << 8 | (part + lift) as u32)
}

/// How solid something `far` blocks away is drawn: whole up close, gone at `end`.
pub fn fade(far: f64, end: f64) -> f64 {
    ((end - far) / (end * 0.25)).clamp(0.0, 1.0)
}

/// A beam's four corners, turned about the vertical to face `camera`: top left, bottom left,
/// bottom right, top right.
pub fn beam(foot: [f64; 3], camera: [f64; 3], half: f64, height: f64) -> [[f64; 3]; 4] {
    let (x, z) = (camera[0] - foot[0], camera[2] - foot[2]);
    let far = x.hypot(z);
    // From straight above any side will do.
    let (x, z) = if far < 1e-6 {
        (0.0, 1.0)
    } else {
        (x / far, z / far)
    };
    let corner = |side: f64, up: f64| [foot[0] + z * side, foot[1] + up, foot[2] - x * side];
    [
        corner(-half, height),
        corner(-half, 0.0),
        corner(half, 0.0),
        corner(half, height),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_choice_takes_the_items_it_names() {
        let glow = |wanted| {
            [
                Worth::Plain,
                Worth::Valuable,
                Worth::Uncommon,
                Worth::Rare,
                Worth::Epic,
            ]
            .map(|worth| worth.wanted(wanted))
        };
        assert_eq!(glow(Wanted::Rare), [false, false, true, true, true]);
        assert_eq!(glow(Wanted::Valuable), [false, true, true, true, true]);
        assert_eq!(glow(Wanted::All), [true; 5]);
    }

    #[test]
    fn valuables_are_found_by_name() {
        assert_eq!(valuable("minecraft:diamond_sword"), Some(0x4AEDD9));
        assert_eq!(valuable("minecraft:netherite_ingot"), Some(0xB48CD2));
        assert_eq!(valuable("minecraft:cobblestone"), None);
        // The mod's name is not the item's.
        assert_eq!(valuable("diamonds:mud"), None);
    }

    #[test]
    fn server_names_give_their_colour() {
        assert_eq!(legacy_color("§6§lHyperion"), Some(0xFFAA00));
        assert_eq!(legacy_color("§l§dAspect"), Some(0xFF55FF));
        assert_eq!(legacy_color("Sword §6gold"), None);
        assert_eq!(legacy_color("§"), None);
        assert_eq!(without_codes("§6§lHyperion §r✪"), "Hyperion ✪");
        assert_eq!(text_color("#12ab34"), Some(0x12AB34));
        assert_eq!(text_color("#1234567"), None);
        assert_eq!(text_color("mauve"), None);
    }

    #[test]
    fn dark_colours_are_lifted_and_light_ones_kept() {
        assert_eq!(bright(0x4AEDD9), 0x4AEDD9);
        assert_eq!(bright(0x000000), 0xC8C8C8);
        assert_eq!(bright(0x0000AA), 0x1E1EC8);
    }

    #[test]
    fn a_beam_stands_up_and_faces_the_camera() {
        let foot = [10.0, 64.0, 10.0];
        for camera in [[10.0, 66.0, 0.0], [20.0, 80.0, 17.0], [10.0, 90.0, 10.0]] {
            let [top, left, right, other] = beam(foot, camera, 0.5, 4.0);
            assert_eq!(
                [top[1], left[1], right[1], other[1]],
                [68.0, 64.0, 64.0, 68.0]
            );
            let (x, z) = (right[0] - left[0], right[2] - left[2]);
            assert!((x.hypot(z) - 1.0).abs() < 1e-9);
            let towards = x * (camera[0] - foot[0]) + z * (camera[2] - foot[2]);
            assert!(towards.abs() < 1e-9, "{camera:?}");
        }
    }

    #[test]
    fn far_items_fade_out() {
        assert_eq!(fade(10.0, 48.0), 1.0);
        assert_eq!(fade(48.0, 48.0), 0.0);
        assert!((fade(42.0, 48.0) - 0.5).abs() < 1e-9);
    }
}
