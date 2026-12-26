//! The server's side from the click to the hits, against a small world standing in for the game.
use super::*;
use mod_api::__private::parts_installation;
use mod_api::prelude::*;
use mod_api::testing::FakeHost;

const UUID: u128 = 7;
const ME: u32 = 1;
const WEAPONS: [&str; 6] = [
    "minecraft:diamond_sword",
    "minecraft:iron_axe",
    "minecraft:mace",
    "minecraft:trident",
    "minecraft:iron_hoe",
    "minecraft:stick",
];
const KINDS: [&str; 6] = [
    "minecraft:zombie",
    "minecraft:cow",
    "minecraft:enderman",
    "minecraft:wolf",
    "minecraft:player",
    "minecraft:ender_dragon",
];

fn item(id: &str) -> ItemKey {
    static ITEMS: OnceLock<Vec<ItemKey>> = OnceLock::new();
    let items = ITEMS.get_or_init(|| {
        let ids: Vec<_> = WEAPONS
            .iter()
            .map(|id| Identifier::parse(id).unwrap())
            .collect();
        let mut host = FakeHost::default();
        host.registries.resolve_items(ids.clone()).unwrap();
        ids.iter().map(|id| host.item_key(id).unwrap()).collect()
    });
    items[WEAPONS.iter().position(|weapon| *weapon == id).unwrap()]
}

#[derive(Clone)]
struct Being {
    id: u32,
    kind: &'static str,
    at: [f64; 3],
    hunts_me: bool,
    hidden: bool,
}

struct World {
    inner: FakeHost,
    beings: Vec<Being>,
    held: &'static str,
    look: [f32; 2],
    ticker: i32,
    pvp: bool,
    wall: bool,
    /// Who was hit, with the charge the game read.
    hits: Vec<(u32, i32)>,
    sounds: usize,
    particles: usize,
    /// Links opened.
    opened: std::cell::RefCell<Vec<String>>,
    /// The weapon breaks after this many hits.
    breaks_after: Option<usize>,
}

/// Ticks the fake weapon takes to charge.
const DELAY: f32 = 12.5;

fn being(id: u32, kind: &'static str, x: f64, z: f64) -> Being {
    Being {
        id,
        kind,
        at: [x, 64.0, z],
        hunts_me: false,
        hidden: false,
    }
}

impl World {
    /// A player facing south, sword in hand, among `beings`.
    fn new(beings: Vec<Being>) -> Self {
        lock(&FIGHTERS).clear();
        let mut inner = FakeHost::default();
        let level = inner.level.level();
        inner.players.join(UUID, ME, level);
        inner.players.acting = Some(UUID);
        for being in &beings {
            if being.kind == "minecraft:player" {
                inner.players.join(u128::from(being.id), being.id, level);
            }
        }
        Self {
            inner,
            beings,
            held: "minecraft:diamond_sword",
            look: [0.0, 0.0],
            ticker: 0,
            pvp: true,
            wall: false,
            hits: Vec::new(),
            sounds: 0,
            particles: 0,
            opened: Default::default(),
            breaks_after: None,
        }
    }

    fn tick(&mut self) {
        self.ticker += 1;
        let level = self.inner.level.level();
        PapillonCombat.level_tick_post(HostSide::Server(self), &mut LevelTickPostEvent { level });
    }

    fn charge(&mut self) {
        for _ in 0..13 {
            self.tick();
        }
    }

    /// The game hits `target`: the hook, then the charge is spent.
    fn aim_at(&mut self, target: u32) {
        let kind = self
            .being(target)
            .map_or("minecraft:boat", |being| being.kind);
        let mut event = AttackEntityEvent {
            dimension: "minecraft:overworld",
            entity: target as i32,
            kind,
            pos: [0.0; 3],
            cancelled: false,
        };
        let _ = PapillonCombat.attack_entity(self, &mut event);
        self.ticker = 0;
    }

    fn punch(&mut self) {
        self.ticker = 0;
        let mut event = PlayerAttackCooldownResetEvent {
            player: UUID,
            name: "Player",
        };
        PapillonCombat.player_attack_cooldown_reset(self, &mut event);
    }

    fn being(&self, id: u32) -> Option<&Being> {
        self.beings.iter().find(|being| being.id == id)
    }

    /// Who the next tick hits.
    fn hit(&mut self) -> Vec<u32> {
        self.hits.clear();
        self.tick();
        self.hits.iter().map(|(id, _)| *id).collect()
    }

    fn step(&self) -> Option<usize> {
        let mut combo = lock(&FIGHTERS).get(&UUID)?.combo;
        let ticks = lock(&FIGHTERS).get(&UUID)?.ticks;
        Some((combo.swing(item(self.held), ticks) + rules::STEPS - 1) % rules::STEPS)
    }
}

impl Host for World {
    fn backend(&self) -> Option<BackendRef<'_>> {
        Some(mod_api::__private::backend_ref(self))
    }
}
impl PlayersHost for World {
    fn acting_player(&self) -> Option<PlayerRef> {
        self.inner.player(UUID)
    }
    fn player(&self, uuid: u128) -> Option<PlayerRef> {
        self.inner.player(uuid)
    }
}
impl LivingHost for World {
    fn living(&self, entity: EntityRef) -> Option<LivingRef> {
        let known = entity.id() == ME || self.being(entity.id()).is_some();
        known.then(|| LivingRef::new(entity))
    }
}
impl MobsHost for World {
    fn mob(&self, entity: EntityRef) -> Option<MobRef> {
        let being = self.being(entity.id())?;
        (being.kind != "minecraft:player").then(|| MobRef::new(entity))
    }
}
impl EntitiesHost for World {
    fn entity(&self, id: u32) -> Option<EntityRef> {
        let me = self.inner.player(UUID)?.entity();
        // A boat is an entity too, though not a living one.
        Some(EntityRef::new(me.epoch(), id))
    }
}
impl ItemsHost for World {
    fn item_key(&self, id: &Identifier) -> Option<ItemKey> {
        self.inner.item_key(id)
    }
}
impl Tags for World {
    fn key(&self, id: &Identifier) -> Option<TagKey> {
        self.inner.tags().key(id)
    }
    fn is_in_tag(&self, item: ItemKey, tag: TagKey) -> Option<bool> {
        let named = |id: &str| self.key(&Identifier::parse(id).unwrap()) == Some(tag);
        let is = |id: &str| self::item(id) == item;
        Some(
            named("minecraft:swords") && is("minecraft:diamond_sword")
                || named("minecraft:axes") && is("minecraft:iron_axe")
                || named("minecraft:hoes") && is("minecraft:iron_hoe"),
        )
    }
}
impl TagsHost for World {
    fn tags(&self) -> &dyn Tags {
        self
    }
}
impl_host_areas!(World, except(players, living, mobs, entities, items, tags));
impl ServerHost for World {
    fn backend_mut(&mut self) -> Option<BackendMutRef<'_>> {
        Some(parts_installation::backend_mut_ref(self))
    }
}
impl_server_host_areas!(World);

impl MenusClientHost for World {
    fn local_player(&self) -> Option<PlayerRef> {
        self.inner.player(UUID)
    }
}
impl ScreensClientHost for World {
    fn open_url(&self, url: &str) -> bool {
        self.opened.borrow_mut().push(url.into());
        true
    }
}
impl_client_host_areas!(World, except(menus, screens));
impl ClientHost for World {}

impl Backend for World {}
impl PlayersClientBackend for World {}
impl LivingClientBackend for World {}
impl LevelsClientBackend for World {}
impl KeysBackend for World {
    fn entity_type_key_id(&self, key: EntityTypeKey) -> String {
        KINDS[parts_installation::entity_type_key_slot(key) as usize].into()
    }
    fn entity_type_category(&self, key: EntityTypeKey) -> Option<MobCategory> {
        Some(
            match KINDS[parts_installation::entity_type_key_slot(key) as usize] {
                "minecraft:zombie" | "minecraft:enderman" | "minecraft:ender_dragon" => {
                    MobCategory::Monster
                }
                "minecraft:player" => MobCategory::Misc,
                _ => MobCategory::Creature,
            },
        )
    }
}
impl PlayersBackend for World {
    fn player_level(&self, _: PlayerRef) -> Option<LevelRef> {
        Some(self.inner.level.level())
    }
    fn player_attack_strength_scale(&self, _: PlayerRef, partial: f32) -> Option<f32> {
        Some(((self.ticker as f32 + partial) / DELAY).clamp(0.0, 1.0))
    }
    fn player_attack_strength_ticker(&self, _: PlayerRef) -> Option<i32> {
        Some(self.ticker)
    }
    fn player_is_spectator(&self, _: PlayerRef) -> Option<bool> {
        Some(false)
    }
    fn player_can_harm(&self, _: PlayerRef, _: PlayerRef) -> Option<bool> {
        Some(self.pvp)
    }
}
impl LivingBackend for World {
    fn living_hand_item(&self, _: LivingRef, _: Hand) -> Option<ItemStack> {
        let broken = self
            .breaks_after
            .is_some_and(|hits| self.hits.len() >= hits);
        (!broken).then(|| ItemStack::of(item(self.held)))
    }
    fn living_attribute_value(&self, _: LivingRef, id: &str) -> Option<f64> {
        match id {
            "minecraft:entity_interaction_range" => Some(3.0),
            "minecraft:block_interaction_range" => Some(4.5),
            "minecraft:attack_speed" => Some(1.6),
            _ => None,
        }
    }
    fn living_has_line_of_sight(&self, _: LivingRef, target: EntityRef) -> Option<bool> {
        Some(!self.being(target.id())?.hidden)
    }
    fn living_player(&self, living: LivingRef) -> Option<PlayerRef> {
        self.inner
            .player(u128::from(living.id()))
            .filter(|_| living.id() != ME)
    }
}
impl MobsBackend for World {
    fn mob_target(&self, mob: MobRef) -> Option<LivingRef> {
        let me = self.inner.player(UUID)?.entity();
        self.being(mob.entity().id())?
            .hunts_me
            .then(|| LivingRef::new(me))
    }
}
impl EntitiesBackend for World {
    fn entity_position(&self, entity: EntityRef) -> Option<[f64; 3]> {
        if entity.id() == ME {
            return Some([0.0, 64.0, 0.0]);
        }
        Some(self.being(entity.id())?.at)
    }
    fn entity_eye_position(&self, _: EntityRef) -> Option<[f64; 3]> {
        Some([0.0, 65.62, 0.0])
    }
    fn entity_rotation(&self, _: EntityRef) -> Option<[f32; 2]> {
        Some(self.look)
    }
    fn entity_dimensions(&self, _: EntityRef) -> Option<[f64; 2]> {
        Some([0.6, 1.95])
    }
    fn entity_is_alive(&self, _: EntityRef) -> Option<bool> {
        Some(true)
    }
    fn entity_root_vehicle(&self, entity: EntityRef) -> Option<EntityRef> {
        Some(entity)
    }
    fn entity_kind(&self, entity: EntityRef) -> Option<EntityTypeKey> {
        let kind = self.being(entity.id())?.kind;
        let slot = KINDS.iter().position(|known| *known == kind)?;
        Some(parts_installation::entity_type_key(slot as u32))
    }
}
impl LevelsBackend for World {
    fn level_online_players(&self, _: LevelRef) -> Option<Vec<PlayerRef>> {
        Some(vec![self.inner.player(UUID)?])
    }
    fn level_entities_in(&self, _: LevelRef, _: [f64; 3], _: [f64; 3]) -> Option<Vec<EntityRef>> {
        let ids = self.beings.iter().map(|being| being.id).chain([ME]);
        ids.map(|id| self.entity(id)).collect()
    }
    fn level_clip(
        &self,
        _: LevelRef,
        _: [f64; 3],
        to: [f64; 3],
        _: ClipBlock,
        _: ClipFluid,
    ) -> Option<ClipHit> {
        Some(ClipHit {
            miss: !self.wall,
            block: [0; 3],
            face: BlockFace::Up,
            location: to,
            inside: false,
            world_border: false,
        })
    }
}
impl_backend_areas!(World, except(players, living, mobs, entities, levels, keys));
impl BackendMut for World {}
impl PlayersBackendMut for World {
    fn player_attack(&mut self, _: PlayerRef, target: EntityRef) -> Result<bool, AttackRefused> {
        self.hits.push((target.id(), self.ticker));
        // As the game does: the mods hear of this hit as of any other, and it spends the charge.
        self.aim_at(target.id());
        let mut sweep = SweepAttackEvent {
            target: "minecraft:zombie",
            vanilla_sweep: true,
            sweeping: true,
            cancelled: false,
        };
        let _ = PapillonCombat.sweep_attack(HostSide::Server(self), &mut sweep);
        assert!(!sweep.sweeping, "the arc's hits don't sweep");
        Ok(true)
    }
    fn player_set_attack_strength_ticker(&mut self, _: PlayerRef, ticks: i32) -> bool {
        self.ticker = ticks;
        true
    }
}
impl LevelsBackendMut for World {
    fn level_play_sound(
        &mut self,
        _: LevelRef,
        _: &str,
        _: [f64; 3],
        _: SoundSource,
        _: f32,
        _: f32,
    ) -> bool {
        self.sounds += 1;
        true
    }
    fn level_send_particles(
        &mut self,
        _: LevelRef,
        _: &ParticleOptions,
        _: Option<BlockState>,
        _: [f64; 3],
        _: [f64; 3],
        _: f64,
        _: i32,
    ) -> bool {
        self.particles += 1;
        true
    }
}
impl_backend_mut_areas!(World, except(players, levels));

/// The worlds share the mod's one state, as they do in the game, and the item table belongs to the
/// thread that filled it: one after the other.
#[test]
fn from_the_click_to_the_hits_on_both_sides() {
    a_click_swings_and_the_server_corrects_the_step();
    from_the_click_to_the_hits();
}

fn from_the_click_to_the_hits() {
    let crowd = || {
        vec![
            being(10, "minecraft:zombie", 0.0, 2.0),
            being(11, "minecraft:zombie", 1.2, 1.8),
            being(12, "minecraft:zombie", -1.0, 1.5),
            being(13, "minecraft:zombie", 0.0, -2.0),
            being(14, "minecraft:cow", 0.5, 1.5),
        ]
    };

    // Aimed at one: the two beside it take the same full charge, the nearest first. Not the one
    // behind, nor the cow, nor the one aimed at again.
    let mut world = World::new(crowd());
    world.charge();
    world.aim_at(10);
    world.punch();
    assert_eq!(world.hit(), [12, 11]);
    assert!(world.hits.iter().all(|(_, charge)| *charge == 13));
    assert_eq!(world.ticker, 1, "the charge starts over as after any hit");
    assert_eq!(
        world.sounds, 0,
        "a sword that hits has the game's own sweep"
    );
    assert_eq!(world.hit(), [0; 0], "once a swing");

    // The game asks about its sweep's victims before the punch comes: the first is still the aim.
    let mut world = World::new(crowd());
    world.charge();
    world.aim_at(10);
    world.aim_at(11);
    world.punch();
    assert_eq!(world.hit(), [12, 11]);

    // Aimed at nobody: everyone in the arc, and the swing is heard.
    let mut world = World::new(crowd());
    world.charge();
    world.punch();
    assert_eq!(world.hit(), [12, 10, 11]);
    assert_eq!((world.sounds, world.step()), (1, Some(0)));
    // The combo: back, then the thrust, which only takes who is straight ahead.
    world.charge();
    world.punch();
    assert_eq!((world.hit().len(), world.step()), (3, Some(1)));
    world.charge();
    world.punch();
    assert_eq!((world.hit(), world.step()), (vec![10], Some(2)));

    // Clicking faster than the weapon charges hits nobody more, nor does holding the button down.
    let mut world = World::new(crowd());
    world.charge();
    world.punch();
    world.hit();
    for _ in 0..20 {
        world.punch();
        assert_eq!(world.hit(), [0; 0]);
    }
    // Weak or not it is the combo's next swing, seen but not heard, once the last is mostly over.
    let mut world = World::new(crowd());
    for (ticks, step) in [(5, 0), (2, 0), (5, 1), (6, 2)] {
        for _ in 1..ticks {
            world.tick();
        }
        world.aim_at(10);
        world.punch();
        assert_eq!((world.hit(), world.step()), (vec![], Some(step)));
    }
    assert_eq!((world.sounds, world.particles), (0, 0));

    // Digging alone is no swing: nothing to hear, and the combo waits. With enemies in the arc it is
    // one, as the ground between two of them is a block too.
    let mut world = World::new(vec![being(14, "minecraft:cow", 0.5, 1.5)]);
    world.wall = true;
    world.charge();
    world.punch();
    assert_eq!(
        (world.hit().len(), world.sounds, world.step()),
        (0, 0, Some(5))
    );
    let mut world = World::new(crowd());
    world.wall = true;
    world.charge();
    world.punch();
    assert_eq!(world.hit(), [12, 10, 11]);
    world.charge();
    world.aim_at(10);
    world.punch();
    assert_eq!(world.hit(), [12, 11]);

    // Breaking a boat or taking down a painting is not either.
    let mut world = World::new(crowd());
    world.charge();
    world.aim_at(99);
    world.punch();
    assert_eq!(world.hit(), [0; 0]);

    // Another item in hand by the end of the tick: nothing of the sword's swing is left for it.
    let mut world = World::new(crowd());
    world.charge();
    world.aim_at(10);
    world.punch();
    world.held = "minecraft:mace";
    assert_eq!(world.hit(), [0; 0]);

    // Not a weapon.
    let mut world = World::new(crowd());
    world.held = "minecraft:stick";
    world.charge();
    world.aim_at(10);
    world.punch();
    assert_eq!(world.hit(), [0; 0]);

    // The sword breaks on the first: the rest are not punched.
    let mut world = World::new(crowd());
    world.breaks_after = Some(1);
    world.charge();
    world.punch();
    assert_eq!(world.hit(), [12]);

    // Five at most.
    let mut world = World::new(
        (0..9)
            .map(|i| being(20 + i, "minecraft:zombie", 0.0, 1.5))
            .collect(),
    );
    world.charge();
    world.punch();
    assert_eq!(world.hit().len(), rules::MOST_TARGETS);

    // Endermen, wolves and the like only once they are after you; nobody through a wall.
    let mut beings = vec![
        being(30, "minecraft:enderman", 0.0, 1.5),
        being(31, "minecraft:wolf", 0.3, 1.6),
        being(32, "minecraft:zombie", -0.3, 1.7),
        being(33, "minecraft:ender_dragon", 0.0, 1.8),
    ];
    beings[2].hidden = true;
    let mut world = World::new(beings);
    world.charge();
    world.punch();
    assert_eq!(world.hit(), [0; 0]);
    for being in &mut world.beings {
        being.hunts_me = true;
    }
    world.charge();
    world.punch();
    assert_eq!(world.hit(), [30, 31]);

    // Players, where the game lets you.
    let mut world = World::new(vec![being(40, "minecraft:player", 0.0, 1.5)]);
    world.charge();
    world.punch();
    assert_eq!(world.hit(), [40]);
    world.pvp = false;
    world.charge();
    world.punch();
    assert_eq!(world.hit(), [0; 0]);

    // Every weapon has its arc.
    for held in &WEAPONS[..5] {
        let mut world = World::new(crowd());
        world.held = held;
        world.charge();
        world.punch();
        assert!(world.hit().contains(&10), "{held}");
    }

    // Leaving forgets the player.
    let mut event = PlayerLoggedOutEvent {
        player: UUID,
        name: "Player",
    };
    PapillonCombat.player_logged_out(&mut world, &mut event);
    assert!(lock(&FIGHTERS).is_empty());
}

/// The window's own side: a click swings at once, and the server's word fits in.
fn a_click_swings_and_the_server_corrects_the_step() {
    let mut world = World::new(vec![being(10, "minecraft:zombie", 0.0, 2.0)]);
    let me = |partial| lock(&CLIENT).swing(ME, partial);
    let tick = |world: &mut World, times: u32| {
        for _ in 0..times {
            PapillonCombat.client_tick_pre(world, &mut ClientTickPreEvent {});
        }
    };
    let click = |world: &mut World| {
        let mut targets = Vec::new();
        let mut event = ClientAttackTargetEvent {
            targets: &mut targets,
            cancelled: false,
        };
        assert!(matches!(
            PapillonCombat.client_attack_target(world, &mut event),
            Flow::Continue
        ));
        assert!(targets.is_empty(), "who the game attacks is left alone");
    };

    // Just taken out, the sword has no charge: it swings all the same.
    tick(&mut world, 3);
    click(&mut world);
    assert_eq!(me(0.0), Some((Motion::Slash, 0.0)));
    tick(&mut world, 4);
    assert_eq!(me(0.5), Some((Motion::Slash, 4.5 / 8.0)));
    // Clicking again at once doesn't cut it short; near its end the next one starts.
    click(&mut world);
    assert_eq!(me(0.5), Some((Motion::Slash, 4.5 / 8.0)));
    tick(&mut world, 2);
    click(&mut world);
    assert_eq!(me(0.0), Some((Motion::BackSlash, 0.0)));
    // Clicked every other tick, every swing of the combo is seen through its cut.
    let mut furthest = BTreeMap::new();
    for _ in 0..12 {
        tick(&mut world, 2);
        let (motion, t) = me(0.0).unwrap();
        let most = furthest.entry(format!("{motion:?}")).or_insert(0.0f32);
        *most = most.max(t);
        click(&mut world);
    }
    assert_eq!(furthest.len(), 4);
    assert!(furthest.values().all(|t| *t >= 0.7), "{furthest:?}");
    // A pause, and the combo starts over.
    tick(&mut world, 41);
    click(&mut world);
    assert_eq!(me(0.0), Some((Motion::Slash, 0.0)));

    // The next of the combo, over after its eight ticks.
    tick(&mut world, 13);
    click(&mut world);
    assert_eq!(me(0.0), Some((Motion::BackSlash, 0.0)));
    tick(&mut world, 9);
    assert_eq!(me(0.0), None);
    assert!(lock(&CLIENT).swings.is_empty());

    // The server counted another step: the next one follows from it.
    tick(&mut world, 13);
    click(&mut world);
    seen(ME, Style::Sword, 0);
    assert_eq!(
        me(0.0),
        Some((Motion::Thrust, 0.0)),
        "the swing under way goes on"
    );
    tick(&mut world, 13);
    click(&mut world);
    assert_eq!(me(0.0), Some((Motion::BackSlash, 0.0)));

    // Aiming at the ground looks like digging, until the server says it hit someone.
    tick(&mut world, 13);
    world.wall = true;
    click(&mut world);
    assert_eq!(me(0.0), None);
    seen(ME, Style::Sword, 2);
    assert_eq!(me(0.0), Some((Motion::Thrust, 0.0)));

    // Another weapon in hand ends the swing.
    world.held = "minecraft:mace";
    tick(&mut world, 1);
    assert_eq!(me(0.0), None);

    // Someone else's.
    seen(10, Style::Mace, 0);
    assert_eq!(lock(&CLIENT).swing(10, 0.0), Some((Motion::Slam, 0.0)));

    // The settings' Discord row opens the link, and no other does.
    for (key, opened) in [("hand", 0), ("discord", 1)] {
        let mut event = SettingChangedEvent { mod_id: ID, key };
        PapillonCombat.setting_changed(&mut world, &mut event);
        assert_eq!(world.opened.borrow().len(), opened);
    }
    assert_eq!(
        *world.opened.borrow(),
        ["https://discord.com/invite/K5HhUzF38W"]
    );
    let mut event = ClientPlayerLoggingOutEvent {
        player_id: None,
        uuid: None,
    };
    PapillonCombat.client_player_logging_out(&mut world, &mut event);
    assert!(lock(&CLIENT).swings.is_empty());
}
