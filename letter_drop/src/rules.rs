//! The rules of the game, without the game: names and letters, the draw, and what falls.
use std::collections::BTreeSet;

/// How far under a jumping player the ground still counts.
pub const JUMP: i32 = 4;

/// Words that are no name of their own: "Block of Gold" is no O.
const LITTLE: [&str; 6] = ["of", "and", "the", "with", "on", "a"];

/// The letter a word starts with: a capital, without its accent.
fn first(word: &str) -> Option<char> {
    let letter = word.chars().find(|c| c.is_alphanumeric())?;
    Some(match letter.to_uppercase().next()? {
        'À'..='Å' => 'A',
        'È'..='Ë' => 'E',
        'Ì'..='Ï' => 'I',
        'Ò'..='Ö' => 'O',
        'Ù'..='Ü' => 'U',
        'Ç' => 'C',
        'Ñ' => 'N',
        'Œ' => 'O',
        letter => letter,
    })
}

/// The letters a block called `name` is good for.
pub fn letters(name: &str, any_word: bool) -> BTreeSet<char> {
    let words = name.split([' ', '-', '\'', '’']);
    if any_word {
        words
            .filter(|word| !LITTLE.contains(&word.to_lowercase().as_str()))
            .filter_map(first)
            .collect()
    } else {
        first(name).into_iter().collect()
    }
}

/// A name for a block the language has none for: `modded:red_sand` is Red Sand.
pub fn name_of_id(id: &str) -> String {
    let path = id.rsplit_once(':').map_or(id, |(_, path)| path);
    path.split(['_', '/'])
        .filter_map(|word| {
            let mut letters = word.chars();
            let first = letters.next()?;
            Some(first.to_uppercase().chain(letters).collect::<String>())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// What a player has around, and under the feet.
#[derive(Clone, Debug, Default)]
pub struct Around {
    pub near: BTreeSet<char>,
    pub under: BTreeSet<char>,
}

/// Draws a letter everyone can find, if there is one: not one all of them stand on already, nor one
/// of the `recent` ones, while others are left. `roll` goes from 0 to 1.
pub fn draw(players: &[Around], recent: &[char], roll: f64) -> Option<char> {
    let everyone = |test: &dyn Fn(&Around) -> bool| players.iter().filter(|p| test(p)).count();
    let all: BTreeSet<char> = players.iter().flat_map(|p| &p.near).copied().collect();
    let found = |letter: char| everyone(&|p| p.near.contains(&letter));
    let most = all.iter().map(|&letter| found(letter)).max()?;
    let fair: Vec<char> = all.into_iter().filter(|&l| found(l) == most).collect();
    let idle = |l: char| everyone(&|p| p.under.contains(&l)) == players.len();
    let pick = |test: &dyn Fn(char) -> bool| {
        let some: Vec<char> = fair.iter().copied().filter(|&l| test(l)).collect();
        (!some.is_empty()).then_some(some)
    };
    let from = pick(&|l| !idle(l) && !recent.contains(&l))
        .or_else(|| pick(&|l| !idle(l)))
        .unwrap_or(fair);
    let at = (roll.clamp(0.0, 1.0) * from.len() as f64) as usize;
    from.get(at.min(from.len().checked_sub(1)?)).copied()
}

/// How high the column `at` goes, if the ground goes there: where any of the players, by their
/// `feet`, is within `radius`. The sky and roofs far above stay.
pub fn top(at: [i32; 2], feet: &[[i32; 3]], radius: i32) -> Option<i32> {
    feet.iter()
        .filter(|[x, _, z]| (at[0] - x).pow(2) + (at[1] - z).pow(2) <= radius * radius)
        .map(|[_, y, _]| y + 20)
        .max()
}

/// How far the column `at` is from the nearest of the `feet`.
pub fn far(at: [i32; 2], feet: &[[i32; 3]]) -> i32 {
    feet.iter()
        .map(|[x, _, z]| (at[0] - x).pow(2) + (at[1] - z).pow(2))
        .min()
        .map_or(0, i32::isqrt)
}

/// Whether a block goes though it has the letter: around who is `safe` only what is underfoot stays,
/// or a meadow would stay whole when the letter is G.
pub fn goes_too([x, y, z]: [i32; 3], safe: &[[i32; 3]], radius: i32) -> bool {
    top([x, z], safe, radius).is_some()
        && !safe.iter().any(|[px, py, pz]| {
            (x - px).abs() <= 1 && (z - pz).abs() <= 1 && (-1 - JUMP..=0).contains(&(y - py))
        })
}

/// A block's place in its chunk and which of the palette's it is, in one number.
pub fn pack(x: i32, y: i32, z: i32, floor: i32, state: usize) -> Option<i32> {
    let high = u32::try_from(y - floor).ok().filter(|y| *y < 4096)?;
    let state = u32::try_from(state).ok().filter(|s| *s < 4096)?;
    let flat = ((x & 15) as u32) << 4 | (z & 15) as u32;
    Some((state << 20 | high << 8 | flat) as i32)
}

/// The place in the world, in `chunk`, and the palette's number of a packed block.
pub fn unpack(cell: i32, chunk: [i32; 2], floor: i32) -> ([i32; 3], usize) {
    let cell = cell as u32;
    let x = chunk[0] * 16 + (cell >> 4 & 15) as i32;
    let z = chunk[1] * 16 + (cell & 15) as i32;
    (
        [x, floor + (cell >> 8 & 4095) as i32, z],
        (cell >> 20) as usize,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(letters: &str) -> BTreeSet<char> {
        letters.chars().collect()
    }
    fn around(near: &str, under: &str) -> Around {
        Around {
            near: set(near),
            under: set(under),
        }
    }

    #[test]
    fn a_name_is_good_for_its_first_letter_or_for_each_word() {
        assert_eq!(letters("Crafting Table", false), set("C"));
        assert_eq!(letters("Crafting Table", true), set("CT"));
        assert_eq!(letters("Block of Gold", true), set("BG"));
        assert_eq!(letters("Échafaudage", false), set("E"));
        assert_eq!(letters("Jack o'Lantern", false), set("J"));
        assert_eq!(letters("", true), set(""));
        assert_eq!(name_of_id("modded:red_sand"), "Red Sand");
    }

    #[test]
    fn the_letter_drawn_is_near_everyone() {
        let players = [around("DGS", "G"), around("DOS", "O")];
        for roll in [0.0, 0.3, 0.6, 0.99, 1.0] {
            assert!("DS".contains(draw(&players, &[], roll).unwrap()));
        }
        assert_eq!(draw(&players, &['D'], 0.0), Some('S'));
        // Only recent ones left: better one of them than none.
        assert!(draw(&players, &['D', 'S'], 0.0).is_some());
        assert_eq!(draw(&[], &[], 0.5), None);
    }

    #[test]
    fn a_letter_all_stand_on_waits_for_a_last_resort() {
        let players = [around("GD", "G"), around("GD", "G")];
        assert_eq!(draw(&players, &['D'], 0.0), Some('D'));
        assert_eq!(draw(&[around("G", "G")], &['G'], 0.5), Some('G'));
        // Players with nothing in common: one that somebody has.
        assert!(draw(&[around("A", ""), around("B", "")], &[], 0.0).is_some());
    }

    #[test]
    fn the_ground_goes_around_each_player() {
        let hole = |at| top(at, &[[0, 70, 0], [6, 72, 0]], 8);
        assert_eq!(hole([-8, 0]), Some(90));
        assert_eq!(hole([3, 0]), Some(92));
        assert_eq!(hole([-8, 1]), None);
    }

    #[test]
    fn around_a_safe_player_only_what_is_underfoot_stays() {
        let goes = |at| goes_too(at, &[[0, 70, 0]], 8);
        assert!(!goes([0, 69, 0]) && !goes([-1, 69, 1]));
        assert!(goes([2, 69, 0]) && goes([0, 60, 0]) && goes([0, 74, 0]));
        // Out of the hole, or with nobody safe: what has the letter stays.
        assert!(!goes([9, 69, 0]) && !goes_too([2, 69, 0], &[], 8));
    }

    #[test]
    fn a_block_is_found_again_where_it_was() {
        for (x, y, z, state) in [(-1, -64, -17, 0), (31, 319, 5, 4095), (0, 0, 15, 7)] {
            let cell = pack(x, y, z, -64, state).unwrap();
            let chunk = [x >> 4, z >> 4];
            assert_eq!(unpack(cell, chunk, -64), ([x, y, z], state));
        }
        assert_eq!(pack(0, -65, 0, -64, 0), None);
        assert_eq!(pack(0, 0, 0, -64, 4096), None);
    }
}
