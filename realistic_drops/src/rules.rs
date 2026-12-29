//! How a dropped item falls and lies: no game types here.

/// Degrees an item turns in a tick of falling.
const TUMBLE: f32 = 23.0;
/// Blocks up or down in a tick under which an item lies still, or floats.
const STILL: f64 = 0.035;

/// How an item is turned about its lying axis: falling it tumbles, landed it settles on a side.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Tilt {
    pub before: f32,
    pub now: f32,
}

impl Tilt {
    /// One tick in which the item went `drop` blocks up or down.
    pub fn tick(&mut self, drop: f64) {
        self.before = self.now;
        if drop.abs() > STILL {
            self.now += TUMBLE;
            return;
        }
        // On to the side it is falling on, never back.
        let side = (self.now / 180.0).ceil() * 180.0;
        self.now += (side - self.now) * 0.45;
        if side - self.now < 0.5 {
            // Each side is the same as the first: small numbers stay exact.
            self.before -= side;
            self.now = 0.0;
        }
    }

    pub fn at(&self, partial: f32) -> f32 {
        self.before + (self.now - self.before) * partial
    }
}

/// How many copies stand for a stack of `count`, as the game has it.
pub fn copies(count: u32) -> usize {
    match count {
        0..=1 => 1,
        2..=16 => 2,
        17..=32 => 3,
        33..=48 => 4,
        _ => 5,
    }
}

/// A number from -1 to 1 that is always the same for `seed`.
pub fn roll(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ 0x5BD1_E995;
    x = (x ^ x >> 15).wrapping_mul(0x2C1B_3C6D);
    x = (x ^ x >> 12).wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x >> 8) as f32 / 8_388_607.5 - 1.0
}

/// Where copy `copy` of a flat item lies in its pile, in blocks, and its turn in degrees.
pub fn sheet(id: u32, copy: usize) -> ([f32; 3], f32) {
    let seed = id.wrapping_mul(31).wrapping_add(copy as u32 * 7);
    let apart = if copy == 0 { 0.0 } else { 0.13 };
    let place = [
        roll(seed) * apart,
        // A model is half a sixteenth of a block thick; a hair more, and none shine through.
        0.018 + copy as f32 * 0.034 + (id % 8) as f32 * 0.0006,
        roll(seed + 1) * apart,
    ];
    (place, roll(seed + 2) * 180.0)
}

/// The same for a block: three on the ground and the others on top.
pub fn cube(id: u32, copy: usize) -> ([f32; 3], f32) {
    const PILE: [[f32; 3]; 5] = [
        [0.0, 0.0, 0.0],
        [0.29, 0.0, 0.07],
        [0.1, 0.0, 0.3],
        [0.13, 0.25, 0.1],
        [-0.2, 0.0, 0.2],
    ];
    let turn = (roll(id) + 1.0) * 180.0;
    let (sin, cos) = turn.to_radians().sin_cos();
    let [x, y, z] = PILE[copy];
    let place = [x * cos + z * sin, y + 0.003, z * cos - x * sin];
    (place, turn + roll(id.wrapping_add(copy as u32)) * 14.0)
}

/// The first string `key` has in a JSON file, as the game's item and model files write it.
pub fn string<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let quoted = format!("\"{key}\"");
    json.match_indices(&quoted).find_map(|(at, _)| {
        let rest = json[at + quoted.len()..].trim_start().strip_prefix(':')?;
        let value = rest.trim_start().strip_prefix('"')?;
        Some(&value[..value.find('"')?])
    })
}

/// Whether the item `id` is a flat picture, as opposed to a block or another solid shape: whether
/// its model comes from the game's `item/generated`. `file` reads a file of the assets.
pub fn is_flat(id: &str, file: impl Fn(&str, &str) -> Option<String>) -> bool {
    let split = |id: &str| {
        let (space, path) = id.split_once(':').unwrap_or(("minecraft", id));
        (space.to_string(), path.to_string())
    };
    let (space, path) = split(id);
    let Some(item) = file(&space, &format!("items/{path}.json")) else {
        return true;
    };
    let named = string(&item, "model").or_else(|| string(&item, "base"));
    let Some(mut model) = named.map(str::to_string) else {
        return true;
    };
    // A model has a handful of ancestors; one that is its own never ends.
    for _ in 0..16 {
        let (space, path) = split(&model);
        if matches!(path.as_str(), "item/generated" | "builtin/generated") {
            return true;
        }
        let parent = file(&space, &format!("models/{path}.json"))
            .and_then(|json| string(&json, "parent").map(str::to_string));
        match parent {
            Some(parent) => model = parent,
            None => return false,
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_falling_item_tumbles_and_lands_flat() {
        let mut tilt = Tilt::default();
        for _ in 0..5 {
            tilt.tick(-0.4);
        }
        assert!((tilt.now - 115.0).abs() < 1e-3);
        assert!((tilt.at(0.5) - 103.5).abs() < 1e-3);
        let mut last = tilt.now;
        let mut ticks = 0;
        while tilt.now != 0.0 {
            tilt.tick(0.0);
            assert!(tilt.now == 0.0 || tilt.now > last, "never back");
            last = tilt.now;
            ticks += 1;
        }
        assert!(ticks < 15);
        // The last step ends on the side it was falling on, not half a turn away.
        assert!(tilt.before.abs() < 2.0, "{tilt:?}");
        tilt.tick(0.01);
        assert_eq!(tilt, Tilt::default());
    }

    /// `ItemEntityRenderer.getRenderedAmount`.
    #[test]
    fn a_stack_shows_as_many_copies_as_the_game() {
        let shown = [1, 2, 16, 17, 32, 33, 48, 49, 64].map(copies);
        assert_eq!(shown, [1, 2, 2, 3, 3, 4, 4, 5, 5]);
    }

    #[test]
    fn a_pile_stays_above_the_ground_and_together() {
        for id in 0..500 {
            for copy in 0..5 {
                for ([x, y, z], _) in [sheet(id, copy), cube(id, copy)] {
                    assert!(y > 0.0 && y < 0.3 && x.abs() < 0.4 && z.abs() < 0.4);
                }
            }
            assert_eq!(sheet(id, 0).0[0], 0.0);
        }
    }

    #[test]
    fn rolls_differ_and_stay_within_one() {
        let rolls: Vec<f32> = (0..1000).map(roll).collect();
        assert!(rolls.iter().all(|r| (-1.0..=1.0).contains(r)));
        let mean = rolls.iter().sum::<f32>() / 1000.0;
        assert!(mean.abs() < 0.1, "{mean}");
    }

    #[test]
    fn pictures_and_blocks_are_told_apart() {
        let files = |space: &str, path: &str| {
            let text = match (space, path) {
                ("minecraft", "items/iron_axe.json") => {
                    r#"{"model": {"type": "minecraft:model", "model": "minecraft:item/iron_axe"}}"#
                }
                ("minecraft", "models/item/iron_axe.json") => {
                    r#"{"parent": "minecraft:item/handheld"}"#
                }
                ("minecraft", "models/item/handheld.json") => r#"{"parent":"item/generated"}"#,
                ("minecraft", "items/stone.json") => {
                    r#"{"model":{"model":"minecraft:block/stone"}}"#
                }
                ("minecraft", "models/block/stone.json") => r#"{"parent": "block/cube_all"}"#,
                ("minecraft", "models/block/cube_all.json") => r#"{"parent": "block/block"}"#,
                ("minecraft", "models/block/block.json") => r#"{"gui_light": "side"}"#,
                ("minecraft", "items/chest.json") => {
                    r#"{"model": {"type":"minecraft:special","base":"minecraft:item/chest","model":{"type":"minecraft:chest"}}}"#
                }
                ("minecraft", "models/item/chest.json") => r#"{"gui_light": "side"}"#,
                ("mod", "items/loop.json") => r#"{"model":{"model":"mod:item/loop"}}"#,
                ("mod", "models/item/loop.json") => r#"{"parent": "mod:item/loop"}"#,
                _ => return None,
            };
            Some(text.to_string())
        };
        assert!(is_flat("minecraft:iron_axe", files));
        assert!(!is_flat("minecraft:stone", files));
        assert!(!is_flat("minecraft:chest", files));
        assert!(!is_flat("mod:loop", files));
        assert!(is_flat("mod:unknown", files));
    }
}
