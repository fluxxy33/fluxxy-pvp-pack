//! The server's side of a flight, in a small world of its own: flat ground at 64 and one wall.
use super::*;
use mod_api::prelude::*;
use mod_api::testing::FakeHost;
use std::cell::RefCell;

const PILOT: u128 = 7;
const PILOT_ID: u32 = 1;
const PLANE: u32 = 50;
const WHAT: (Craft, Parts) = (Craft::Racer, Parts(1 << Part::Hull as u8));
const RACER: Made = Made::Aircraft(WHAT.0, WHAT.1);
/// Nothing but the pilot gets past this x.
const WALL: f64 = 20.0;

#[derive(Default)]
struct World {
    inner: FakeHost,
    at: BTreeMap<u32, [f64; 3]>,
    pickable: BTreeMap<u32, bool>,
    dropped: Vec<ItemStack>,
    hurt: Vec<f32>,
    held: RefCell<Option<ItemStack>>,
    messages: Vec<Text>,
}

impl World {
    /// The pilot at the controls of the plane, high up.
    fn flying() -> Self {
        *lock(&SERVER) = Server::NEW;
        let mut world = Self::default();
        let level = world.inner.level.level();
        world.inner.players.join(PILOT, PILOT_ID, level);
        world.inner.level.entity(PLANE, "papillon_aircraft:racer");
        world.at = [(PILOT_ID, [0.0, 100.0, 0.0]), (PLANE, [0.0, 100.0, 0.0])].into();
        FITTED
            .set(
                &mut world as &mut dyn ServerHost,
                Holder::Entity(PLANE),
                WHAT.1,
            )
            .unwrap();
        let flight = Flight {
            plane: PLANE,
            craft: Craft::Racer,
            parts: Parts::default().with(Part::Hull),
            level,
            at: [0.0, 100.0, 0.0],
            stands: Attitude::default(),
        };
        let mut server = lock(&SERVER);
        server.planes.insert(PLANE);
        server.flights.insert(PILOT, flight);
        world
    }

    fn tick_at(&mut self, pilot: [f64; 3]) {
        self.at.insert(PILOT_ID, pilot);
        let level = self.inner.level.level();
        tick(self, level);
    }

    /// The one plane there is.
    fn plane(&self) -> Option<(u32, [f64; 3])> {
        let mut planes = self.at.iter().filter(|(id, _)| **id != PILOT_ID);
        let plane = planes.next().map(|(id, at)| (*id, *at));
        assert!(planes.next().is_none(), "two planes");
        plane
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
impl EntitiesHost for World {
    fn entity(&self, id: u32) -> Option<EntityRef> {
        self.at.contains_key(&id).then(|| self.inner.entity(id))?
    }
}
impl ItemsHost for World {
    fn item_key(&self, id: &Identifier) -> Option<ItemKey> {
        (id.to_string() == ITEM).then(tests::minecart)
    }
}
impl_host_areas!(World, except(players, living, entities, items, mod_state));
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
    fn player_is_spectator(&self, _: PlayerRef) -> Option<bool> {
        Some(false)
    }
    fn player_has_infinite_materials(&self, _: PlayerRef) -> Option<bool> {
        Some(false)
    }
}
impl LivingBackend for World {
    fn living_hand_item(&self, _: LivingRef, _: Hand) -> Option<ItemStack> {
        self.held.borrow().clone()
    }
}
impl EntitiesBackend for World {
    fn entity_kind(&self, _: EntityRef) -> Option<EntityTypeKey> {
        Some(mod_api::__private::parts_installation::entity_type_key(0))
    }
    fn entity_vehicle(&self, _: EntityRef) -> Option<EntityRef> {
        None
    }
    fn entity_position(&self, entity: EntityRef) -> Option<[f64; 3]> {
        self.at.get(&entity.id()).copied()
    }
    fn entity_rotation(&self, _: EntityRef) -> Option<[f32; 2]> {
        Some([30.0, 0.0])
    }
    fn entity_level(&self, _: EntityRef) -> Option<LevelRef> {
        Some(self.inner.level.level())
    }
    fn entity_is_alive(&self, _: EntityRef) -> Option<bool> {
        Some(true)
    }
    fn entity_on_ground(&self, entity: EntityRef) -> Option<bool> {
        Some(self.at.get(&entity.id())?[1] <= 64.0)
    }
}
impl LevelsBackend for World {
    fn level_online_players(&self, _: LevelRef) -> Option<Vec<PlayerRef>> {
        Some(self.inner.player(PILOT).into_iter().collect())
    }
    fn level_collision_boxes(&self, _: LevelRef, room: [f64; 6]) -> Option<Vec<[f64; 6]>> {
        let blocked = room[3] > WALL;
        Some(
            blocked
                .then_some([WALL, 0.0, 0.0, WALL + 1.0, 300.0, 1.0])
                .into_iter()
                .collect(),
        )
    }
}
impl KeysBackend for World {
    /// Every entity asked for is a plane.
    fn entity_type_key_id(&self, _: EntityTypeKey) -> String {
        "papillon_aircraft:racer".into()
    }
}
impl ModStateHost for World {
    fn attachments(&mut self) -> &mut dyn mod_api::AttachmentStore {
        self.inner.attachments()
    }
}
impl_backend_areas!(
    World,
    except(players, living, entities, levels, keys, mod_state)
);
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
        _: Hand,
        stack: Option<ItemStack>,
    ) -> Result<bool, StackWriteError> {
        *self.held.borrow_mut() = stack;
        Ok(true)
    }
}
impl EntitiesClientBackendMut for World {}
impl EntitiesBackendMut for World {
    fn entity_displace(
        &mut self,
        entity: EntityRef,
        delta: [f64; 3],
        _: MoveCause,
    ) -> Option<[f64; 3]> {
        let at = self.at.get_mut(&entity.id())?;
        let from = *at;
        *at = [0, 1, 2].map(|i| from[i] + delta[i]);
        at[1] = at[1].max(64.0);
        if from[0] < WALL {
            at[0] = at[0].min(WALL - 0.5);
        }
        Some([0, 1, 2].map(|i| at[i] - from[i]))
    }
    fn entity_set_rotation(&mut self, _: EntityRef, _: f32, _: f32) -> bool {
        true
    }
    fn entity_set_pickable(&mut self, entity: EntityRef, pickable: bool) -> bool {
        self.pickable.insert(entity.id(), pickable);
        true
    }
    fn entity_set_dimensions(&mut self, _: EntityRef, _: f64, _: f64) -> bool {
        true
    }
    fn entity_set_fall_distance(&mut self, _: EntityRef, _: f64) -> bool {
        true
    }
    fn entity_hurt(
        &mut self,
        entity: EntityRef,
        kind: &str,
        amount: f32,
        _: Option<EntityRef>,
        _: Option<EntityRef>,
    ) -> Option<bool> {
        assert_eq!((entity.id(), kind), (PILOT_ID, "minecraft:fly_into_wall"));
        self.hurt.push(amount);
        Some(true)
    }
    fn entity_discard(&mut self, entity: EntityRef) -> bool {
        lock(&SERVER).planes.remove(&entity.id());
        self.at.remove(&entity.id()).is_some()
    }
    fn entity_spawn_at_location(
        &mut self,
        entity: EntityRef,
        stack: ItemStack,
        _: f32,
    ) -> Result<Option<EntityRef>, StackWriteError> {
        self.dropped.push(stack);
        Ok(Some(entity))
    }
}
impl LevelsBackendMut for World {
    fn level_spawn_entity(
        &mut self,
        _: LevelRef,
        kind: &str,
        at: [f64; 3],
        _: &EntitySpawn,
    ) -> Option<EntityRef> {
        let id = PLANE + 1;
        self.inner.level.entity(id, kind);
        self.at.insert(id, at);
        lock(&SERVER).planes.insert(id);
        self.inner.entity(id)
    }
    fn level_play_sound(
        &mut self,
        _: LevelRef,
        _: &str,
        _: [f64; 3],
        _: SoundSource,
        _: f32,
        _: f32,
    ) -> bool {
        true
    }
}
impl_backend_mut_areas!(World, except(players, living, entities, levels));

/// The flights share the mod's one state, as they do in the game: one world at a time.
#[test]
fn from_take_off_to_the_ground() {
    // The plane stays on its pilot, and nobody else can take it.
    let mut world = World::flying();
    world.tick_at([1.0, 100.5, 0.0]);
    assert_eq!(world.plane(), Some((PLANE, [1.0, 100.5, 0.0])));
    // Past a wall it can't cross, the pilot gets a new one rather than falling.
    world.tick_at([15.0, 100.0, 0.0]);
    world.tick_at([25.0, 100.0, 0.0]);
    assert_eq!(world.plane(), Some((PLANE + 1, [25.0, 100.0, 0.0])));
    assert!(!world.pickable[&(PLANE + 1)]);
    assert!(world.dropped.is_empty());

    // Getting off leaves it there: it falls to the ground and can be taken again.
    lock(&SERVER).leaves.insert(PILOT, 0.0);
    world.tick_at([25.0, 100.0, 0.0]);
    assert!(lock(&SERVER).flights.is_empty());
    for _ in 0..200 {
        world.tick_at([25.0, 100.0, 0.0]);
    }
    assert_eq!(world.plane(), Some((PLANE + 1, [25.0, 64.0, 0.0])));
    assert!(world.pickable[&(PLANE + 1)]);
    assert!(world.hurt.is_empty());

    // A crash hurts the pilot and leaves the plane as its item.
    let mut world = World::flying();
    lock(&SERVER).leaves.insert(PILOT, 9.0);
    world.tick_at([0.0, 100.0, 0.0]);
    assert_eq!((world.plane(), &world.hurt[..]), (None, &[9.0][..]));
    assert!(world.dropped.len() == 1 && made(&world.dropped[0]) == Some(RACER));

    // Teleported away, the pilot leaves the plane where it was.
    let mut world = World::flying();
    world.tick_at([500.0, 100.0, 0.0]);
    assert_eq!(world.plane().unwrap().1[0], 0.0);
    assert!(lock(&SERVER).flights.is_empty());

    // Set down from the hand, where there is room.
    let click = |x| BlockHit::new([x, 64.0, 0.0], [0, 1, 0], false);
    let mut world = World::flying();
    world.at.remove(&PLANE);
    *world.held.borrow_mut() = stack_of(tests::minecart(), RACER);
    assert!(!set_down(&mut world, PILOT, Hand::Main, click(WALL), WHAT));
    assert!(world.held.borrow().is_some() && world.messages.len() == 1);
    assert!(set_down(&mut world, PILOT, Hand::Main, click(5.0), WHAT));
    assert_eq!(world.plane().unwrap().1, [5.0, 64.0, 0.0]);
    assert!(world.held.borrow().is_none());

    // It is what the item was, and takes one more of each part from the hand.
    let plane = world.entity(PLANE + 1).unwrap();
    assert_eq!(aircraft(&mut world, plane), Some(WHAT));
    let pilot = world.inner.player(PILOT).unwrap();
    for (part, takes) in [
        (Part::Hull, false),
        (Part::Engine, true),
        (Part::Engine, false),
    ] {
        *world.held.borrow_mut() = stack_of(tests::minecart(), Made::Part(part));
        fit(&mut world, pilot, Hand::Main, plane, part);
        assert_eq!(world.held.borrow().is_none(), takes, "{part:?}");
    }
    let both = WHAT.1.with(Part::Engine);
    assert_eq!(aircraft(&mut world, plane), Some((Craft::Racer, both)));
}
