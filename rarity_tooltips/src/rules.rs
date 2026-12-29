//! Which colour an item has: no game types here.

/// The game's own rarity colours: uncommon, rare and epic.
pub const RARITY: [u32; 3] = [0xFFFF55, 0x55FFFF, 0xFF55FF];

/// The colours there is a drawn frame for, by `tools/draw_frames.py`: any other gets the plain
/// coloured border.
fn frames() -> impl Iterator<Item = u32> {
    let listed = NAMED.iter().chain(&VALUABLE).map(|(_, color)| *color);
    listed.chain(RARITY).map(bright)
}

pub fn framed(color: u32) -> bool {
    frames().any(|drawn| drawn == color)
}

/// `color` with its light times `by`, opaque.
pub fn shade(color: u32, by: f32) -> u32 {
    let part = |at: u32| ((color >> at & 0xFF) as f32 * by).min(255.0) as u32;
    0xFF << 24 | part(16) << 16 | part(8) << 8 | part(0)
}

/// The game's sixteen text colours, by their `§` code.
const NAMED: [(&str, u32); 16] = [
    ("black", 0x000000),
    ("dark_blue", 0x0000AA),
    ("dark_green", 0x00AA00),
    ("dark_aqua", 0x00AAAA),
    ("dark_red", 0xAA0000),
    ("dark_purple", 0xAA00AA),
    ("gold", 0xFFAA00),
    ("gray", 0xAAAAAA),
    ("dark_gray", 0x555555),
    ("blue", 0x5555FF),
    ("green", 0x55FF55),
    ("aqua", 0x55FFFF),
    ("red", 0xFF5555),
    ("light_purple", 0xFF55FF),
    ("yellow", 0xFFFF55),
    ("white", 0xFFFFFF),
];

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
    let found = NAMED.iter().find(|(named, _)| *named == name);
    found.map(|(_, color)| *color)
}

/// The colour a name starts in when it is written with the old `§` codes, as servers still do.
pub fn legacy_color(name: &str) -> Option<u32> {
    let mut chars = name.chars();
    let mut color = None;
    while let Some('§') = chars.next() {
        match chars.next()?.to_digit(16) {
            Some(code) => color = Some(NAMED[code as usize].1),
            // Bold and the like, in front of or behind the colour.
            None => continue,
        }
    }
    color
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valuables_are_found_by_name() {
        assert_eq!(valuable("minecraft:diamond_sword"), Some(0x4AEDD9));
        assert_eq!(valuable("minecraft:cobblestone"), None);
        // The mod's name is not the item's.
        assert_eq!(valuable("diamonds:mud"), None);
    }

    #[test]
    fn server_names_give_their_colour() {
        assert_eq!(legacy_color("§6§lHyperion"), Some(0xFFAA00));
        assert_eq!(legacy_color("§l§dAspect"), Some(0xFF55FF));
        assert_eq!(legacy_color("Sword §6gold"), None);
        assert_eq!(text_color("light_purple"), Some(0xFF55FF));
        assert_eq!(text_color("#12ab34"), Some(0x12AB34));
        assert_eq!(text_color("#1234567"), None);
    }

    /// The game leaves its missing texture where a frame isn't there.
    #[test]
    fn every_framed_colour_has_its_pictures() {
        let folder = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/rarity_tooltips/textures/gui/sprites/tooltip"
        );
        for color in frames() {
            for part in [
                "background.png",
                "background.png.mcmeta",
                "frame.png",
                "frame.png.mcmeta",
            ] {
                let file = format!("{folder}/{color:06x}_{part}");
                assert!(std::path::Path::new(&file).is_file(), "{file}");
            }
        }
        assert!(!framed(0x123456));
    }

    #[test]
    fn a_shade_keeps_the_hue() {
        assert_eq!(shade(0xFF8040, 0.5), 0xFF7F4020);
        assert_eq!(shade(0xFF8040, 2.0), 0xFFFFFF80);
    }
}
