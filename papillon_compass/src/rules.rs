//! The compass's rules, with nothing of the game in them: which places to try and in what order,
//! when a find is the nearest, and how ids and distances read.

/// What a compass looks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Biome,
    Structure,
}

impl Kind {
    pub const ALL: [Kind; 2] = [Kind::Biome, Kind::Structure];

    /// The number it has in a payload and in a saved compass.
    pub fn code(self) -> i32 {
        match self {
            Kind::Biome => 1,
            Kind::Structure => 2,
        }
    }

    pub fn from_code(code: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.code() == code)
    }
}

/// How far a search goes, in blocks (`/locate biome` goes 6,400).
pub const BIOME_REACH: i32 = 6_400;
pub const STRUCTURE_REACH: i32 = 10_000;
/// Structures packed tighter than this many rings of their own grid stop here: a mineshaft's grid
/// is a chunk wide, and 10,000 blocks of it would be 1.5 million places to try.
const MOST_RINGS: i32 = 64;

/// One biome step looks at a tile this far around its middle, a sample every `BIOME_GAP` blocks
/// (every `BIOME_RISE` up): 81 columns, a few milliseconds, so a step never holds a tick up.
pub const BIOME_RADIUS: i32 = 128;
pub const BIOME_GAP: i32 = 32;
pub const BIOME_RISE: i32 = 64;
/// The next tile starts one gap after the last one's edge.
const BIOME_STEP: i32 = 2 * BIOME_RADIUS + BIOME_GAP;

/// A found place: its position and the id that matched.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub id: String,
    pub pos: [i32; 3],
}

/// One grid walked outwards in square rings from the origin's own cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Grid {
    /// Blocks from a cell to the next.
    step: i32,
    rings: i32,
    ring: i32,
    at: i32,
}

/// The cell `at` along ring `ring`, in cells from the middle: ring 0 is one cell, ring r is 8r.
fn ring_cell(ring: i32, at: i32) -> [i32; 2] {
    if ring == 0 {
        return [0, 0];
    }
    let (side, off) = (at / (2 * ring), at % (2 * ring));
    match side {
        0 => [-ring + off, -ring],
        1 => [ring, -ring + off],
        2 => [ring - off, ring],
        _ => [-ring, ring - off],
    }
}

/// A search in steps small enough for a server tick: `next` says where to look, `found` hands back
/// what was there, and `next` is `None` once the nearest place is known or the reach is walked.
#[derive(Clone, Debug)]
pub struct Search {
    origin: [i32; 3],
    grids: Vec<Grid>,
    reach: i32,
    best: Option<(i64, Place)>,
}

impl Search {
    pub fn biome(origin: [i32; 3]) -> Self {
        Self::over(origin, [BIOME_STEP], BIOME_REACH)
    }

    /// `spacings` are the structure's placement grids, in chunks; with none (a stronghold's rings,
    /// a mod's own placement) one look at the origin asks the game for all it knows.
    pub fn structure(origin: [i32; 3], spacings: &[i32]) -> Self {
        let steps = spacings
            .iter()
            .filter(|s| **s > 0)
            .map(|s| s.saturating_mul(16));
        let mut search = Self::over(origin, steps, STRUCTURE_REACH);
        if search.grids.is_empty() {
            search.reach = i32::MAX;
            search.grids.push(Grid {
                step: 1,
                rings: 0,
                ring: 0,
                at: 0,
            });
        }
        search
    }

    fn over(origin: [i32; 3], steps: impl IntoIterator<Item = i32>, reach: i32) -> Self {
        let mut grids: Vec<Grid> = steps
            .into_iter()
            .map(|step| Grid {
                step,
                rings: (reach / step + 1).min(MOST_RINGS),
                ring: 0,
                at: 0,
            })
            .collect();
        grids.sort_by_key(|g| g.step);
        grids.dedup();
        Self {
            origin,
            grids,
            reach,
            best: None,
        }
    }

    /// Where to look next.
    pub fn next(&mut self) -> Option<[i32; 3]> {
        while let Some(grid) = self.grids.last_mut() {
            // Ring r's cells are at least r - 1 whole cells away: past the best find, none is nearer.
            let near = i64::from(grid.ring - 1) * i64::from(grid.step);
            let beaten = self
                .best
                .as_ref()
                .is_some_and(|(d, _)| near > 0 && *d <= near * near);
            if grid.ring > grid.rings || beaten {
                self.grids.pop();
                continue;
            }
            let [x, z] = ring_cell(grid.ring, grid.at);
            let step = grid.step;
            grid.at += 1;
            if grid.at >= (8 * grid.ring).max(1) {
                grid.ring += 1;
                grid.at = 0;
            }
            let [ox, oy, oz] = self.origin;
            return Some([
                ox.saturating_add(x.saturating_mul(step)),
                oy,
                oz.saturating_add(z.saturating_mul(step)),
            ]);
        }
        None
    }

    /// The place the last look found.
    pub fn found(&mut self, place: Place) {
        let distance = flat_distance_squared(self.origin, place.pos);
        let reach = i64::from(self.reach);
        if distance <= reach * reach && self.best.as_ref().is_none_or(|(d, _)| distance < *d) {
            self.best = Some((distance, place));
        }
    }

    pub fn into_best(self) -> Option<Place> {
        self.best.map(|(_, place)| place)
    }
}

fn flat_distance_squared(a: [i32; 3], b: [i32; 3]) -> i64 {
    let (dx, dz) = (
        i64::from(a[0]) - i64::from(b[0]),
        i64::from(a[2]) - i64::from(b[2]),
    );
    // Only a position far outside the world's border gets near the limit.
    dx.saturating_mul(dx).saturating_add(dz.saturating_mul(dz))
}

/// Blocks from `from` to the middle of block `to`, whatever the height.
pub fn flat_distance(from: [f64; 3], to: [i32; 3]) -> i64 {
    let (dx, dz) = (
        f64::from(to[0]) + 0.5 - from[0],
        f64::from(to[2]) + 0.5 - from[2],
    );
    dx.hypot(dz).round() as i64
}

/// `minecraft:village_plains` as `Village Plains`, for a place no language file names.
pub fn pretty(id: &str) -> String {
    let path = id.split_once(':').map_or(id, |(_, path)| path);
    let mut out = String::new();
    for word in path.split(['_', '/', '.', '-']).filter(|w| !w.is_empty()) {
        if !out.is_empty() {
            out.push(' ');
        }
        let mut letters = word.chars();
        out.extend(letters.next().into_iter().flat_map(char::to_uppercase));
        out.push_str(letters.as_str());
    }
    out
}

/// The language key of a place: vanilla's own for a biome, this mod's for a structure.
pub fn name_key(kind: Kind, id: &str) -> String {
    let (namespace, path) = id.split_once(':').unwrap_or(("minecraft", id));
    let path = path.replace('/', ".");
    match kind {
        Kind::Biome => format!("biome.{namespace}.{path}"),
        Kind::Structure => format!("papillon_compass.structure.{namespace}.{path}"),
    }
}

/// Whether a biome shows in the list of `dimension`, from the two vanilla dimension tags it is in.
/// A dimension a mod or pack adds shows them all.
pub fn biome_lives_in(dimension: &str, biome: &str, nether: bool, end: bool) -> bool {
    match dimension {
        "minecraft:the_nether" => nether,
        "minecraft:the_end" => end,
        "minecraft:overworld" => !nether && !end && biome != "minecraft:the_void",
        _ => biome != "minecraft:the_void",
    }
}

/// The placement spacings, in chunks, of `structure` among the structure sets' JSON files.
pub fn spacings<'a>(sets: impl IntoIterator<Item = &'a [u8]>, structure: &str) -> Vec<i32> {
    let mut out: Vec<i32> = sets
        .into_iter()
        .filter_map(|bytes| serde_json::from_slice::<serde_json::Value>(bytes).ok())
        .filter(|set| {
            set["structures"].as_array().is_some_and(|all| {
                all.iter()
                    .any(|s| s["structure"].as_str().map(full_id).as_deref() == Some(structure))
            })
        })
        .filter(|set| {
            set["placement"]["type"].as_str().map(full_id).as_deref()
                == Some("minecraft:random_spread")
        })
        .filter_map(|set| set["placement"]["spacing"].as_i64())
        .filter_map(|spacing| i32::try_from(spacing).ok())
        .filter(|spacing| (1..=4096).contains(spacing))
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// `plains` as `minecraft:plains`; an id with its namespace as it is.
pub fn full_id(id: &str) -> String {
    if id.contains(':') {
        id.to_owned()
    } else {
        format!("minecraft:{id}")
    }
}

/// The biomes a structure's JSON names: ids, and tags as `#id`.
pub fn structure_biomes(json: &[u8]) -> Option<Vec<String>> {
    let value: serde_json::Value = serde_json::from_slice(json).ok()?;
    let one = |s: &str| match s.strip_prefix('#') {
        Some(tag) => format!("#{}", full_id(tag)),
        None => full_id(s),
    };
    match &value["biomes"] {
        serde_json::Value::String(s) => Some(vec![one(s)]),
        serde_json::Value::Array(all) => {
            Some(all.iter().filter_map(|v| v.as_str()).map(one).collect())
        }
        _ => None,
    }
}

/// The places whose name or id holds what was typed, whatever the case.
pub fn matches(query: &str, name: &str, id: &str) -> bool {
    let query = query.trim().to_lowercase();
    query.is_empty() || name.to_lowercase().contains(&query) || id.contains(&query)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn place(x: i32, z: i32) -> Place {
        Place {
            id: "a:b".into(),
            pos: [x, 0, z],
        }
    }

    #[test]
    fn rings_cover_the_square_once_from_the_middle_out() {
        let mut seen = BTreeSet::new();
        for ring in 0..=5 {
            for at in 0..(8 * ring).max(1) {
                let cell = ring_cell(ring, at);
                assert_eq!(cell[0].abs().max(cell[1].abs()), ring);
                assert!(seen.insert(cell), "{cell:?} twice");
            }
        }
        assert_eq!(seen.len(), 11 * 11);
    }

    #[test]
    fn biome_tiles_leave_no_gap_and_reach_the_whole_range() {
        let mut search = Search::biome([0, 64, 0]);
        let mut xs = BTreeSet::new();
        let mut looks = 0;
        while let Some([x, y, _]) = search.next() {
            assert_eq!(y, 64);
            xs.insert(x);
            looks += 1;
        }
        let xs: Vec<i32> = xs.into_iter().collect();
        for pair in xs.windows(2) {
            assert_eq!(pair[1] - pair[0], BIOME_STEP);
        }
        assert!(xs[0] - BIOME_RADIUS <= -BIOME_REACH);
        assert!(looks < 2_500, "{looks}");
        assert_eq!(search.into_best(), None);
    }

    /// Against every place on the map: the search stops early and still has the nearest.
    #[test]
    fn a_search_answers_the_nearest_structure() {
        // One place somewhere in each 34-chunk cell, as random_spread puts them, some missing.
        let step = 34 * 16;
        let spot = |cx: i32, cz: i32| {
            let h = (cx.wrapping_mul(73_856_093) ^ cz.wrapping_mul(19_349_663)).unsigned_abs();
            h.is_multiple_of(5).then(|| {
                let (dx, dz) = ((h / 5 % 26) as i32, (h / 131 % 26) as i32);
                [(cx * 34 + dx) * 16, (cz * 34 + dz) * 16]
            })
        };
        for origin in [
            [0, 70, 0],
            [-700, 70, 9_000],
            [543, 70, -543],
            [12_345, 70, 1],
        ] {
            let mut search = Search::structure(origin, &[34]);
            let mut looks = 0;
            while let Some([x, _, z]) = search.next() {
                looks += 1;
                if let Some([x, z]) = spot(x.div_euclid(step), z.div_euclid(step)) {
                    search.found(place(x, z));
                }
            }
            let mut nearest = i64::MAX;
            for cx in -60..60 {
                for cz in -60..60 {
                    if let Some([x, z]) = spot(cx, cz) {
                        nearest = nearest.min(flat_distance_squared(origin, [x, 0, z]));
                    }
                }
            }
            let best = search.into_best().unwrap();
            assert_eq!(flat_distance_squared(origin, best.pos), nearest);
            assert!(looks < 200, "{looks} looks from {origin:?}");
        }
    }

    #[test]
    fn a_find_past_the_reach_is_none() {
        let mut search = Search::structure([0, 0, 0], &[80]);
        search.found(place(STRUCTURE_REACH + 1, 0));
        assert_eq!(search.clone().into_best(), None);
        search.found(place(0, -STRUCTURE_REACH));
        assert_eq!(search.into_best(), Some(place(0, -STRUCTURE_REACH)));
    }

    #[test]
    fn without_a_grid_the_game_is_asked_once_and_believed() {
        let mut search = Search::structure([5, 6, 7], &[]);
        assert_eq!(search.next(), Some([5, 6, 7]));
        // A stronghold may be past 10,000 blocks; the game answered it.
        search.found(place(20_000, 0));
        assert_eq!(search.next(), None);
        assert_eq!(search.into_best(), Some(place(20_000, 0)));
    }

    #[test]
    fn tight_grids_stay_bounded() {
        let mut search = Search::structure([0, 0, 0], &[1]);
        let looks = std::iter::from_fn(|| search.next()).count();
        assert_eq!(looks, 129 * 129);
    }

    #[test]
    fn the_edge_of_the_numbers_does_not_overflow() {
        let mut search = Search::structure([i32::MAX, 0, i32::MIN], &[4096]);
        while search.next().is_some() {}
        search.found(place(i32::MIN, i32::MAX));
        assert_eq!(search.into_best(), None);
    }

    #[test]
    fn ids_read_as_names() {
        assert_eq!(pretty("minecraft:village_plains"), "Village Plains");
        assert_eq!(
            pretty("terralith:cave/frostfire_caves"),
            "Cave Frostfire Caves"
        );
        assert_eq!(pretty("no_namespace"), "No Namespace");
        assert_eq!(
            name_key(Kind::Biome, "minecraft:cherry_grove"),
            "biome.minecraft.cherry_grove"
        );
        assert_eq!(
            name_key(Kind::Structure, "a:b/c"),
            "papillon_compass.structure.a.b.c"
        );
    }

    #[test]
    fn each_vanilla_dimension_lists_its_own_biomes() {
        let lives = |d, b, n, e| biome_lives_in(d, b, n, e);
        assert!(lives(
            "minecraft:overworld",
            "minecraft:plains",
            false,
            false
        ));
        assert!(!lives(
            "minecraft:overworld",
            "minecraft:basalt_deltas",
            true,
            false
        ));
        assert!(lives(
            "minecraft:the_nether",
            "minecraft:basalt_deltas",
            true,
            false
        ));
        assert!(!lives(
            "minecraft:the_end",
            "minecraft:plains",
            false,
            false
        ));
        assert!(!lives(
            "minecraft:overworld",
            "minecraft:the_void",
            false,
            false
        ));
        assert!(lives("mod:moon", "minecraft:plains", false, false));
    }

    #[test]
    fn spacings_come_from_the_sets_that_place_the_structure() {
        let villages = br#"{"placement":{"type":"minecraft:random_spread","spacing":34,"separation":8,"salt":1},
            "structures":[{"structure":"minecraft:village_plains","weight":1},{"structure":"village_desert","weight":1}]}"#;
        let rings = br#"{"placement":{"type":"minecraft:concentric_rings","distance":32,"spread":3,"count":128},
            "structures":[{"structure":"minecraft:stronghold","weight":1}]}"#;
        let absurd = br#"{"placement":{"type":"random_spread","spacing":-5},"structures":[{"structure":"x:y"}]}"#;
        let sets: [&[u8]; 4] = [villages, rings, absurd, b"not json"];
        assert_eq!(spacings(sets, "minecraft:village_desert"), vec![34]);
        assert!(spacings(sets, "minecraft:stronghold").is_empty());
        assert!(spacings(sets, "x:y").is_empty());
        assert!(spacings(sets, "minecraft:mansion").is_empty());
    }

    #[test]
    fn a_structures_biomes_are_an_id_a_tag_or_a_list() {
        let read = |s: &str| structure_biomes(s.as_bytes());
        assert_eq!(
            read(r##"{"biomes":"#has_structure/igloo"}"##).unwrap(),
            ["#minecraft:has_structure/igloo"]
        );
        assert_eq!(
            read(r#"{"biomes":["plains","a:b"]}"#).unwrap(),
            ["minecraft:plains", "a:b"]
        );
        assert_eq!(read("{}"), None);
        assert_eq!(read("nope"), None);
    }

    #[test]
    fn typing_finds_by_name_or_id() {
        assert!(matches("", "Plaines", "minecraft:plains"));
        assert!(matches(" PLAI ", "Plaines", "minecraft:plains"));
        assert!(matches("minecraft:pl", "Plaines", "minecraft:plains"));
        assert!(matches("forêt", "Forêt", "minecraft:forest"));
        assert!(!matches("desert", "Plaines", "minecraft:plains"));
    }

    #[test]
    fn distance_ignores_height() {
        assert_eq!(flat_distance([0.5, 300.0, 0.5], [30, -60, 40]), 50);
        assert_eq!(flat_distance([10.5, 0.0, -3.5], [10, 0, -4]), 0);
    }
}
