//! The server's side from the click to the needle, in a small world of its own: a village every
//! few 34-chunk cells, plains everywhere but one far desert.
use super::*;
use mod_api::prelude::*;
use mod_api::testing::FakeHost;

const PLAYER: u128 = 7;

struct World {
    inner: FakeHost,
    hands: [Option<ItemStack>; 2],
    at: [f64; 3],
    dimension: &'static str,
    has_time: bool,
    messages: Vec<Text>,
    looks: std::cell::Cell<usize>,
}

/// The village in the 34-chunk cell `at` is in, if that cell has one.
fn village(at: [i32; 3]) -> Option<[i32; 3]> {
    let step = 34 * 16;
    let (x, z) = (at[0].div_euclid(step), at[2].div_euclid(step));
    let has = (x * 3 + z * 5).rem_euclid(4) == 3;
    has.then_some([x * step + 160, 0, z * step + 320])
}

const DESERT: [i32; 3] = [2_000, 64, -1_500];

impl World {
    fn new() -> Self {
        let mut inner = FakeHost::default();
        let level = inner.level.level();
        inner.players.join(PLAYER, 1, level);
        Self {
            inner,
            hands: [Some(new_compass(tests::compass()).unwrap()), None],
            at: [8.5, 70.0, 8.5],
            dimension: "minecraft:overworld",
            has_time: true,
            messages: Vec::new(),
            looks: std::cell::Cell::new(0),
        }
    }

    fn order(&mut self, job: Job) {
        lock(&SERVER).jobs.insert((PLAYER, Lane::Search), job);
    }

    /// Ticks until nothing is left to do, and how many that took.
    fn run(&mut self) -> usize {
        for tick in 0..5_000 {
            if lock(&SERVER).jobs.is_empty() {
                return tick;
            }
            work(self);
        }
        panic!("still searching after 5,000 ticks");
    }

    fn last_message(&self) -> String {
        self.messages
            .last()
            .map(|text| format!("{text:?}"))
            .unwrap_or_default()
    }

    fn target(&self) -> Option<Target> {
        target(self.hands[0].as_ref()?)
    }
}

impl Host for World {
    fn backend(&self) -> Option<BackendRef<'_>> {
        Some(mod_api::__private::backend_ref(self))
    }
}
impl PlayersHost for World {
    fn player(&self, uuid: u128) -> Option<PlayerRef> {
        self.inner.player(uuid)
    }
}
impl LivingHost for World {
    fn living(&self, entity: EntityRef) -> Option<LivingRef> {
        Some(LivingRef::new(entity))
    }
}
impl KeysHost for World {
    fn registry_entries(&self, registry: &str) -> Option<Vec<Identifier>> {
        let ids: &[&str] = match registry {
            BIOMES => &[
                "minecraft:plains",
                "minecraft:desert",
                "minecraft:basalt_deltas",
            ],
            STRUCTURES => &[
                "minecraft:village_plains",
                "minecraft:fortress",
                "minecraft:stronghold",
            ],
            _ => return None,
        };
        Some(
            ids.iter()
                .map(|id| Identifier::parse(id).unwrap())
                .collect(),
        )
    }
    fn registry_entry(&self, registry: &str, id: &str) -> Option<RegistryEntry> {
        let id = Identifier::parse(id).ok()?;
        self.registry_entries(registry)?
            .contains(&id)
            .then(|| RegistryEntry::new(Identifier::parse(registry).unwrap(), id))
    }
}
impl ResourcesHost for World {
    fn resource(&self, pack: PackType, file: &Identifier) -> Option<Vec<u8>> {
        assert_eq!(pack, PackType::ServerData);
        let json = match file.to_string().as_str() {
            "minecraft:worldgen/structure/village_plains.json" => {
                r##"{"biomes":"#minecraft:has_village"}"##
            }
            "minecraft:worldgen/structure/fortress.json" => {
                r##"{"biomes":"#minecraft:is_nether"}"##
            }
            "minecraft:worldgen/structure_set/villages.json" => {
                r#"{"structures":[{"structure":"minecraft:village_plains"}],
                    "placement":{"type":"minecraft:random_spread","spacing":34,"separation":8}}"#
            }
            _ => return None,
        };
        Some(json.into())
    }
    fn list_resources(&self, _: PackType, folder: &str, _: &str) -> Vec<Identifier> {
        assert_eq!(folder, "worldgen/structure_set");
        vec![Identifier::parse("minecraft:worldgen/structure_set/villages.json").unwrap()]
    }
}
impl ConfigHost for World {
    fn server_has_time(&self) -> bool {
        self.has_time
    }
}
impl_host_areas!(World, except(players, living, keys, resources, config));
impl ServerHost for World {
    fn backend_mut(&mut self) -> Option<BackendMutRef<'_>> {
        Some(mod_api::__private::parts_installation::backend_mut_ref(
            self,
        ))
    }
}
impl_server_host_areas!(World);

impl Backend for World {}
impl PlayersClientBackend for World {}
impl LivingClientBackend for World {}
impl LevelsClientBackend for World {}
impl PlayersBackend for World {
    fn player_level(&self, _: PlayerRef) -> Option<LevelRef> {
        Some(self.inner.level.level())
    }
    fn player_dimension(&self, _: PlayerRef) -> Option<Identifier> {
        Identifier::parse(self.dimension).ok()
    }
}
impl LivingBackend for World {
    fn living_hand_item(&self, _: LivingRef, hand: Hand) -> Option<ItemStack> {
        self.hands[usize::from(hand == Hand::Off)].clone()
    }
}
impl EntitiesBackend for World {
    fn entity_position(&self, _: EntityRef) -> Option<[f64; 3]> {
        Some(self.at)
    }
}
impl LevelsBackend for World {
    fn level_biome_in_tag(&self, _: LevelRef, biome: &str, tag: &str) -> Option<bool> {
        Some(match tag {
            "minecraft:is_nether" => biome == "minecraft:basalt_deltas",
            "minecraft:has_village" => biome == "minecraft:plains",
            _ => false,
        })
    }
    fn level_find_closest_biome(
        &self,
        _: LevelRef,
        biome: &str,
        tile: BiomeSearch,
    ) -> Option<BiomeSearchResult> {
        self.looks.set(self.looks.get() + 1);
        let across = 2 * (tile.radius / tile.horizontal_step) as u64 + 1;
        assert!(
            across * across * (383 / tile.vertical_step as u64 + 1) <= BiomeSearch::MAX_SAMPLES
        );
        let [x, y, z] = tile.origin;
        match biome {
            "minecraft:plains" => Some(BiomeSearchResult::new(biome.into(), tile.origin)),
            "minecraft:desert" => ((x - DESERT[0]).abs() <= tile.radius
                && (z - DESERT[2]).abs() <= tile.radius)
                .then(|| BiomeSearchResult::new(biome.into(), [DESERT[0], y, DESERT[2]])),
            _ => None,
        }
    }
    fn level_find_nearest_structure(
        &self,
        _: LevelRef,
        structure: &str,
        search: StructureSearch,
    ) -> Option<StructureSearchResult> {
        self.looks.set(self.looks.get() + 1);
        assert_eq!(search.radius, 0);
        let at = match structure {
            "minecraft:village_plains" => village(search.origin)?,
            "minecraft:stronghold" => [-14_000, 0, 3_000],
            _ => return None,
        };
        Some(StructureSearchResult::new(structure.into(), at))
    }
}
impl_backend_areas!(World, except(players, living, entities, levels));
impl BackendMut for World {}
impl PlayersBackendMut for World {
    fn player_action_bar(&mut self, _: PlayerRef, line: Text) -> Result<bool, TextFormError> {
        self.messages.push(line);
        Ok(true)
    }
}
impl LivingBackendMut for World {
    fn living_set_hand_item(
        &mut self,
        _: LivingRef,
        hand: Hand,
        stack: Option<ItemStack>,
    ) -> Result<bool, StackWriteError> {
        self.hands[usize::from(hand == Hand::Off)] = stack;
        Ok(true)
    }
}
impl_backend_mut_areas!(World, except(players, living));

/// The searches share the mod's one state, as they do in the game: one world at a time.
#[test]
fn from_the_click_to_the_needle() {
    // A village: the nearest of them all.
    let mut world = World::new();
    world.order(Job::Find(
        Kind::Structure,
        "minecraft:village_plains".into(),
    ));
    world.run();
    let found = world.target().expect("a village");
    let mut nearest = i64::MAX;
    for x in -40..40 {
        for z in -40..40 {
            if let Some(at) = village([x * 544, 0, z * 544]) {
                nearest = nearest.min(rules::flat_distance(world.at, at));
            }
        }
    }
    assert_eq!(rules::flat_distance(world.at, found.place.pos), nearest);
    assert_eq!(found.dimension, "minecraft:overworld");
    assert!(world.last_message().contains("message.found"));

    // Again from elsewhere: the old target is replaced.
    world.at = [-5_000.0, 70.0, 12_000.0];
    world.order(Job::Find(Kind::Biome, "minecraft:plains".into()));
    world.run();
    assert_eq!(world.target().unwrap().place.pos, [-5_000, 70, 12_000]);

    // A biome far off, on a server with no time to spare: one step a tick, and it still ends.
    world.at = [8.5, 70.0, 8.5];
    world.has_time = false;
    world.looks.set(0);
    world.order(Job::Find(Kind::Biome, "minecraft:desert".into()));
    let ticks = world.run();
    assert_eq!(world.target().unwrap().place.pos, [2_000, 70, -1_500]);
    assert!(ticks >= world.looks.get());
    world.has_time = true;

    // Strongholds have no grid: the game is asked once.
    world.looks.set(0);
    world.order(Job::Find(Kind::Structure, "minecraft:stronghold".into()));
    world.run();
    assert_eq!(world.looks.get(), 1);
    assert_eq!(world.target().unwrap().place.pos, [-14_000, 0, 3_000]);

    // Nothing there: the message says so and the old target stays.
    let before = world.target();
    world.order(Job::Find(Kind::Biome, "minecraft:basalt_deltas".into()));
    world.run();
    assert_eq!(world.target(), before);
    assert!(world.last_message().contains("message.not_found"));

    // An id the world doesn't have, as a tampered client would send, does nothing.
    let said = world.messages.len();
    for id in ["minecraft:nope", "not an id", "", "#minecraft:is_nether"] {
        world.order(Job::Find(Kind::Biome, id.into()));
        world.run();
    }
    assert_eq!(world.messages.len(), said);

    // Clearing makes the held compass a new one.
    world.order(Job::Clear);
    world.run();
    assert_eq!(world.hands[0], new_compass(tests::compass()));

    // The compass put away mid-search is not written to, nor is what replaced it.
    world.order(Job::Find(Kind::Biome, "minecraft:desert".into()));
    work(&mut world);
    let stone = ItemStack::of(tests::compass());
    world.hands[0] = Some(stone.clone());
    world.run();
    assert_eq!(world.hands[0], Some(stone));
    assert!(world.last_message().contains("message.not_held"));

    // Through a portal mid-search: it stops.
    world.hands = [None, new_compass(tests::compass())];
    world.order(Job::Find(Kind::Biome, "minecraft:desert".into()));
    work(&mut world);
    world.dimension = "minecraft:the_nether";
    world.run();
    assert!(world.last_message().contains("message.moved"));
    world.dimension = "minecraft:overworld";

    // From the off hand.
    world.order(Job::Find(Kind::Biome, "minecraft:plains".into()));
    world.run();
    assert!(target(world.hands[1].as_ref().unwrap()).is_some());

    // The list: this dimension's biomes, and the structures that start in them.
    let stack = world.hands[1].clone().unwrap();
    ask_list(&mut world, PLAYER, &stack);
    let seen = loop {
        let job = lock(&SERVER).jobs.remove(&(PLAYER, Lane::List)).unwrap();
        if let Job::List {
            places, unchecked, ..
        } = &job
            && unchecked.is_empty()
        {
            break (places.biomes.clone(), places.structures.clone());
        }
        let next = step(&mut world, PLAYER, job).unwrap();
        lock(&SERVER).jobs.insert((PLAYER, Lane::List), next);
    };
    assert_eq!(seen.0, ["minecraft:plains", "minecraft:desert"]);
    assert_eq!(seen.1, ["minecraft:stronghold", "minecraft:village_plains"]);
    // A held button asks again at once: nothing starts.
    ask_list(&mut world, PLAYER, &stack);
    assert!(lock(&SERVER).jobs.is_empty());
}
