//! Which colour an item has: no game types here.

/// The game's own rarity colours: uncommon, rare and epic.
pub const RARITY: [u32; 3] = [0xFFFF55, 0x55FFFF, 0xFF55FF];

/// The best enchanted: gold.
const LEGENDARY: u32 = 0xFFAA00;
/// From how many levels in all an enchanted item is epic, and legendary.
const STRONG: u32 = 10;
const SUPERB: u32 = 16;

/// The colour of an item of rarity `own` (0 common to 3 epic) with that many levels of
/// enchantments: the same item with the same enchantments has the same one everywhere.
pub fn grade(own: usize, levels: u32) -> Option<u32> {
    match levels {
        SUPERB.. => Some(LEGENDARY),
        STRONG.. => Some(RARITY[2]),
        _ => RARITY.get(own.checked_sub(1)?).copied(),
    }
}

/// The ornaments of a tooltip whose text is at `[x, y, w, h]`: rectangles and their colours. They
/// are outside of the text, however small it is.
pub fn corners([x, y, w, h]: [f32; 4], color: u32) -> Vec<([f32; 4], u32)> {
    let ink = shade(color, 0.15);
    let (body, light) = (shade(color, 1.0), 0xFF << 24 | lighter(color));
    // From the corner of the box, 4 out of the text, outwards along each side.
    let arm = 9.0_f32.min(w / 2.0 + 4.0).min(h / 2.0 + 4.0);
    let marks = [
        ([-2.0, -2.0, arm + 1.0, 3.0], ink),
        ([-2.0, -2.0, 3.0, arm + 1.0], ink),
        ([-1.0, -1.0, arm - 1.0, 1.0], body),
        ([-1.0, -1.0, 1.0, arm - 1.0], body),
        ([-1.0, -1.0, 4.0, 1.0], light),
        ([-1.0, -1.0, 1.0, 4.0], light),
        ([0.0, 0.0, 2.0, 1.0], light),
        ([0.0, 0.0, 1.0, 2.0], light),
        ([-1.0, -1.0, 1.0, 1.0], 0xFFFF_FFFF),
    ];
    let [left, top, right, bottom] = [x - 4.0, y - 4.0, x + w + 4.0, y + h + 4.0];
    let mut all = Vec::with_capacity(marks.len() * 4);
    for ([dx, dy, width, height], color) in marks {
        for at_x in [left + dx, right - dx - width] {
            for at_y in [top + dy, bottom - dy - height] {
                all.push(([at_x, at_y, width, height], color));
            }
        }
    }
    all
}

/// Halfway to white.
fn lighter(color: u32) -> u32 {
    (color >> 1 & 0x7F7F7F) + 0x7F7F7F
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

    #[test]
    fn enchantments_raise_a_rarity_and_never_lower_it() {
        assert_eq!(grade(0, 0), None);
        assert_eq!(grade(2, 5), Some(0x55FFFF));
        assert_eq!(grade(2, 10), Some(0xFF55FF));
        assert_eq!(grade(3, 9), Some(0xFF55FF));
        assert_eq!(grade(2, 17), Some(0xFFAA00));
    }

    #[test]
    fn ornaments_go_round_the_text_and_never_over_it() {
        for [w, h] in [[128.0, 42.0], [6.0, 8.0], [300.0, 200.0]] {
            let all = corners([50.0, 60.0, w, h], 0x55FFFF);
            for ([x, y, wide, high], _) in &all {
                assert!(*wide > 0.0 && *high > 0.0);
                let clear =
                    x + wide <= 50.0 || y + high <= 60.0 || *x >= 50.0 + w || *y >= 60.0 + h;
                assert!(clear, "{x} {y} {wide} {high} in {w} {h}");
                assert!(*x >= 44.0 && x + wide <= 56.0 + w);
            }
        }
    }

    #[test]
    fn a_shade_keeps_the_hue() {
        assert_eq!(shade(0xFF8040, 0.5), 0xFF7F4020);
        assert_eq!(shade(0xFF8040, 2.0), 0xFFFFFF80);
    }
}
