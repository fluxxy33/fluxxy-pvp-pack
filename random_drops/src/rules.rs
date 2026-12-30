//! What drops what, without the game.

/// Items nobody should win: they need cheats to work, or are empty without the data the game puts in.
const NEVER: [&str; 24] = [
    "air",
    "barrier",
    "bedrock",
    "light",
    "jigsaw",
    "command_block",
    "chain_command_block",
    "repeating_command_block",
    "command_block_minecart",
    "structure_block",
    "structure_void",
    "test_block",
    "test_instance_block",
    "debug_stick",
    "knowledge_book",
    "written_book",
    "enchanted_book",
    "filled_map",
    "potion",
    "splash_potion",
    "lingering_potion",
    "tipped_arrow",
    "suspicious_stew",
    "player_head",
];

pub fn may_drop(item: &str) -> bool {
    !item.is_empty()
        && item
            .strip_prefix("minecraft:")
            .is_none_or(|name| !NEVER.contains(&name))
}

/// One world's drops: another `seed` or `shuffle` gives other ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct World {
    pub seed: i64,
    pub shuffle: i32,
}

/// What `source` drops, as an index in `items`. Each item draws a number for this source and the
/// highest wins, so a mod that adds items only changes the drops it wins.
pub fn pick(world: World, source: &str, items: &[String]) -> Option<usize> {
    let start = mix(mix(0, &world.seed.to_le_bytes()), &world.shuffle.to_le_bytes());
    let start = mix(start, source.as_bytes());
    (0..items.len()).max_by_key(|i| finish(mix(start, items[*i].as_bytes())))
}

/// The world's `count`th random number.
pub fn draw(world: World, count: u64) -> u64 {
    finish(mix(mix(0, &world.seed.to_le_bytes()), &count.to_le_bytes()))
}

/// FNV-1a, whose start says what came before.
fn mix(start: u64, bytes: &[u8]) -> u64 {
    let start = start ^ 0xcbf2_9ce4_8422_2325;
    bytes.iter().fold(start, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Spreads the last bytes over the whole number (`MurmurHash3`'s end).
const fn finish(mut hash: u64) -> u64 {
    hash = (hash ^ (hash >> 33)).wrapping_mul(0xff51_afd7_ed55_8ccd);
    hash = (hash ^ (hash >> 33)).wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    hash ^ (hash >> 33)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(count: usize) -> Vec<String> {
        (0..count).map(|i| format!("minecraft:item_{i}")).collect()
    }

    const WORLD: World = World {
        seed: 42,
        shuffle: 0,
    };

    #[test]
    fn a_block_always_drops_the_same_until_a_shuffle() {
        let items = items(1000);
        let all = |world| -> Vec<_> {
            (0..200)
                .map(|i| pick(world, &format!("minecraft:block_{i}"), &items).unwrap())
                .collect()
        };
        assert_eq!(all(WORLD), all(WORLD));
        let same = |other: World| {
            let (a, b) = (all(WORLD), all(other));
            a.iter().zip(b).filter(|(a, b)| *a == b).count()
        };
        assert!(same(World { seed: 43, ..WORLD }) < 5);
        assert!(same(World { shuffle: 1, ..WORLD }) < 5);
    }

    #[test]
    fn every_item_has_its_chance() {
        let items = items(50);
        let mut won = vec![0; 50];
        for i in 0..5000 {
            won[pick(WORLD, &format!("minecraft:block_{i}"), &items).unwrap()] += 1;
        }
        // 100 each on average, give or take 5 standard deviations.
        assert!(won.iter().all(|n| (50..150).contains(n)), "{won:?}");
    }

    #[test]
    fn a_new_item_changes_only_what_it_wins() {
        let (old, new) = (items(500), items(501));
        for i in 0..300 {
            let source = format!("minecraft:block_{i}");
            let now = pick(WORLD, &source, &new).unwrap();
            assert!(now == 500 || now == pick(WORLD, &source, &old).unwrap());
        }
    }

    #[test]
    fn cheat_items_and_empty_ones_never_drop() {
        for id in ["minecraft:air", "minecraft:command_block", "minecraft:potion", ""] {
            assert!(!may_drop(id), "{id}");
        }
        for id in ["minecraft:diamond", "minecraft:end_portal_frame", "other:light"] {
            assert!(may_drop(id), "{id}");
        }
        assert_eq!(pick(WORLD, "minecraft:dirt", &[]), None);
    }
}
