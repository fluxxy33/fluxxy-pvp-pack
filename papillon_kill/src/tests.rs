//! The animations as bodies on the ground, and a window's side of kills against a small world
//! standing in for the game.
use super::*;
use mod_api::__private::parts_installation;
use mod_api::prelude::*;
use mod_api::testing::FakeHost;
use std::cell::{Cell, RefCell};

/// Every step of a tick's tenth.
fn moments() -> impl Iterator<Item = f32> {
    (0..=300).map(|i| i as f32 / 300.0)
}

fn corners(play: Move, t: f32) -> Vec<[f32; 3]> {
    let body = Body::new(&moves::pose(play, t), &AT_REST, t);
    body.faces().flat_map(|(corners, _)| corners).collect()
}

#[test]
fn every_animation_starts_standing_and_moves_smoothly() {
    for play in ALL {
        let start = corners(play, 0.0);
        let (top, feet) = start.iter().fold((f32::MAX, f32::MIN), |(top, feet), v| {
            (top.min(v[1]), feet.max(v[1]))
        });
        assert!((top + 8.0).abs() < 0.6, "{play:?} stands up: {top}");
        assert!((feet - 24.0).abs() < 1e-3, "{play:?} stands on the ground");

        let mut before = start;
        let mut most = 0.0f32;
        for t in moments().skip(1) {
            let now = corners(play, t);
            for (a, b) in before.iter().zip(&now) {
                let step = (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt();
                assert!(step.is_finite(), "{play:?} at {t}");
                most = most.max(step);
            }
            before = now;
        }
        // Texels in a tenth of a tick. The fastest are the spins, at an arm's end.
        let jumps = play == Move::Glitch;
        assert!(
            most > 0.1 && (most < 7.0) != jumps,
            "{play:?} moves by {most}"
        );
    }
}

#[test]
fn a_body_lies_on_the_ground_not_in_it() {
    for play in ALL {
        let deepest = moments()
            .flat_map(|t| corners(play, t))
            .map(|v| v[1] - 24.0)
            .fold(f32::MIN, f32::max);
        let goes_under = matches!(play, Move::Drill | Move::Dragged);
        assert_eq!(deepest > 0.01, goes_under, "{play:?} {deepest}");
        if goes_under {
            let gone = corners(play, 1.0).iter().all(|v| v[1] > 24.0);
            assert!(gone, "{play:?} is all under at its end");
        }
    }
}

#[test]
fn no_two_animations_look_the_same() {
    let looks = |play: &Move| [corners(*play, 0.33), corners(*play, 0.4)].concat();
    let half: Vec<_> = ALL.iter().map(looks).collect();
    for (i, a) in half.iter().enumerate() {
        for (j, b) in half.iter().enumerate().skip(i + 1) {
            let far = a
                .iter()
                .zip(b)
                .flat_map(|(a, b)| (0..3).map(|k| (a[k] - b[k]).abs()));
            let far = far.fold(0.0, f32::max);
            assert!(far > 4.0, "{:?} and {:?}: {far}", ALL[i], ALL[j]);
        }
    }
}

/// A point turned about z, then y, then x, each about the origin.
fn turned([x, y, z]: [f32; 3], [pitch, yaw, roll]: [f32; 3]) -> [f32; 3] {
    let (y, z) = (
        y * pitch.cos() - z * pitch.sin(),
        y * pitch.sin() + z * pitch.cos(),
    );
    let (x, z) = (x * yaw.cos() + z * yaw.sin(), z * yaw.cos() - x * yaw.sin());
    let (x, y) = (
        x * roll.cos() - y * roll.sin(),
        x * roll.sin() + y * roll.cos(),
    );
    [x, y, z]
}

/// As the game draws a dead body: the root about the model's middle, feet at the origin, the model
/// turned the right way up, then tipped over.
#[test]
fn the_games_own_fall_is_taken_out() {
    let drawn = |root: Part, size: [f32; 3], tip: f32, v: [f32; 3]| {
        let from_middle = [v[0] * size[0], (v[1] - 12.0) * size[1], v[2] * size[2]];
        let v = turned(from_middle, root.turn);
        let v = [
            v[0] + root.at[0],
            v[1] + root.at[1] - 12.0,
            v[2] + root.at[2],
        ];
        turned([-v[0], -v[1], v[2]], [0.0, 0.0, tip])
    };
    for play in ALL {
        for (t, time) in [(0.2, 6.0), (0.4, 12.0), (0.65, 19.5)] {
            let body = Body::new(&moves::pose(play, t), &AT_REST, t);
            let tip = body::tip(time);
            for v in [[4.0, -8.0, -4.0], [-3.0, 10.0, 2.0], [2.0, 24.0, 0.0]] {
                let plain = drawn(body.root, body.size, 0.0, v);
                let against = drawn(body.root_against(tip), body.size, tip, v);
                for i in 0..3 {
                    assert!(
                        (plain[i] - against[i]).abs() < 0.01,
                        "{play:?} {plain:?} {against:?}"
                    );
                }
            }
        }
    }
    // `LivingEntityRenderer`: flat on its side from the 14th tick of its death on.
    assert_eq!(body::tip(1.0), 0.0);
    assert!((body::tip(13.5).to_degrees() - 90.0).abs() < 0.01);
}

const ME: u32 = 1;
const KINDS: [&str; 3] = [
    "minecraft:player",
    "minecraft:zombie",
    "minecraft:end_crystal",
];
const BLOCKS: [&str; 2] = ["minecraft:respawn_anchor", "minecraft:stone"];

struct Being {
    kind: usize,
    at: [f64; 3],
    alive: bool,
}

struct World {
    inner: FakeHost,
    me: [f64; 3],
    beings: BTreeMap<u32, Being>,
    /// The local player's.
    alive: bool,
    /// How red players are drawn.
    red: i32,
    /// The settings turned off.
    off: Vec<&'static str>,
    /// The block under the crosshair, by its place in `BLOCKS`.
    aims_at: Option<u32>,
    camera: Cell<CameraType>,
    sounds: RefCell<Vec<SoundPlay>>,
    particles: Vec<[f64; 3]>,
    fireworks: usize,
    opened: RefCell<Vec<String>>,
}

/// Quads drawn.
#[derive(Default)]
struct Drawn(Vec<WorldQuad>);
impl WorldDrawContext for Drawn {
    fn quads(&mut self, quads: &[WorldQuad]) -> Result<(), DrawError> {
        self.0.extend(quads);
        Ok(())
    }
}

impl World {
    /// A player next to one of kind `kind`, by its place in `KINDS`.
    fn new(kind: usize) -> Self {
        *lock(&CLIENT) = Client::NEW;
        let mut inner = FakeHost::default();
        let level = inner.level.level();
        inner.players.join(7, ME, level);
        let being = Being {
            kind,
            at: [0.0, 64.0, 2.0],
            alive: true,
        };
        let mut world = Self {
            inner,
            me: [0.0, 64.0, 0.0],
            beings: BTreeMap::from([(10, being)]),
            alive: true,
            red: 0,
            off: Vec::new(),
            aims_at: None,
            camera: Cell::new(CameraType::FirstPerson),
            sounds: RefCell::default(),
            particles: Vec::new(),
            fireworks: 0,
            opened: RefCell::default(),
        };
        world.tick(2);
        world
    }

    fn tick(&mut self, times: usize) {
        for _ in 0..times {
            PapillonKill.client_tick_pre(self, &mut ClientTickPreEvent {});
        }
    }

    fn click(&mut self) {
        let mut targets = vec![self.entity(10).unwrap()];
        let mut event = ClientAttackTargetEvent {
            targets: &mut targets,
            cancelled: false,
        };
        let flow = PapillonKill.client_attack_target(self, &mut event);
        assert!(matches!(flow, Flow::Continue) && targets.len() == 1);
    }

    /// A click the server takes.
    fn strike(&mut self) {
        self.click();
        self.hurt(Some(ME));
    }

    /// The server says the other player is hurt, by `by` if it says so.
    fn hurt(&mut self, by: Option<u32>) {
        let mut event = ClientLivingHurtEvent {
            entity: self.entity(10).unwrap(),
            causing_entity: by.and_then(|by| self.entity(by)),
            direct_entity: None,
        };
        PapillonKill.client_living_hurt(self, &mut event);
    }

    /// A right click, on what is under the crosshair.
    fn use_item(&mut self) {
        let vanilla = ClickInput {
            use_clicks: 1,
            ..ClickInput::default()
        };
        let mut event = ClientClickInputEvent {
            held_repeat: false,
            vanilla,
        };
        assert_eq!(PapillonKill.client_click_input(self, &mut event), None);
    }

    fn being(&mut self) -> &mut Being {
        self.beings.get_mut(&10).unwrap()
    }

    /// The body of player `id` this frame, if it is posed.
    fn posed(&self, id: u32, death_time: i32) -> Option<PartPose> {
        let player = MobRender {
            id,
            kind: KINDS[0],
            custom_name: None,
            baby: false,
            partial: 0.0,
            age: 0.0,
            body_yaw: 90.0,
            head_yaw: 0.0,
            pitch: 0.0,
            walk_position: 0.0,
            walk_speed: 0.0,
            hurt_time: self.red,
            death_time,
            on_ground: true,
        };
        let mut pose = PlayerBodyPose::new(|_| PartPose::ZERO, |_| PartPose::ZERO);
        let who = PlayerRender {
            name: "someone",
            local: id == ME,
        };
        let mut event = SetPlayerPoseEvent {
            player: &player,
            who: &who,
            player_ref: self.inner.player(7).unwrap(),
            pose: &mut pose,
        };
        PapillonKill.set_player_pose(self, &mut event);
        assert_eq!(pose.root().is_some(), pose.is_bent(HumanoidPart::Body));
        pose.root()
    }

    /// The shape drawn this frame.
    fn soul(&self) -> Vec<WorldQuad> {
        let mut drawn = Drawn::default();
        let view = WorldRenderView::new([0.0, 65.6, 0.0], 0.0, 0);
        for stage in [
            RenderLevelStage::AfterOpaqueBlocks,
            RenderLevelStage::AfterTranslucentBlocks,
        ] {
            let mut event = RenderLevelStageEvent {
                stage,
                view: &view,
                draw: &mut drawn,
            };
            PapillonKill.render_level_stage(self, &mut event);
        }
        drawn.0
    }

    fn type_in(&mut self, command: &str) -> bool {
        let mut event = CommandEvent {
            command,
            cancelled: false,
        };
        matches!(PapillonKill.command(self, &mut event), Flow::Cancel)
    }
}

impl Host for World {
    fn backend(&self) -> Option<BackendRef<'_>> {
        Some(mod_api::__private::backend_ref(self))
    }
}
impl EntitiesHost for World {
    fn entity(&self, id: u32) -> Option<EntityRef> {
        let me = self.inner.player(7)?.entity();
        let known = id == ME || self.beings.contains_key(&id);
        known.then(|| EntityRef::new(me.epoch(), id))
    }
}
impl ConfigHost for World {
    fn on(&self, id: &str) -> bool {
        id == ID
    }
}
impl ConfigClientHost for World {
    fn setting_bool(&self, key: &str) -> Option<bool> {
        Some(!self.off.contains(&key))
    }
}
impl EffectsClientHost for World {
    fn play_local_sound(&self, sound: &SoundPlay, _: u32) -> Option<SoundRef> {
        self.sounds.borrow_mut().push(sound.clone());
        None
    }
    fn add_particle(&mut self, _: &ParticleOptions, at: [f64; 3], _: [f64; 3]) -> bool {
        self.particles.push(at);
        true
    }
    fn create_fireworks(&mut self, _: &FireworksRequest) -> bool {
        self.fireworks += 1;
        true
    }
}
impl ClientViewClientHost for World {
    fn client_entity_flags(&self, _: EntityRef) -> Option<ClientEntityFlags> {
        None
    }
    fn camera_type(&self) -> CameraType {
        self.camera.get()
    }
    fn set_camera_type(&self, camera: CameraType) {
        self.camera.set(camera);
    }
    fn crosshair_target(&self) -> Option<CrosshairTarget> {
        let block = parts_installation::block_key(self.aims_at?);
        Some(CrosshairTarget::Block {
            pos: BlockPos::new(0, 63, 5),
            state: BlockStateRecord::new(block, 0).into(),
            hit: BlockHit::new([0.0; 3], [0, 1, 0], false),
        })
    }
}
impl ScreensClientHost for World {
    fn open_url(&self, url: &str) -> bool {
        self.opened.borrow_mut().push(url.into());
        true
    }
}
impl_host_areas!(World, except(entities, config));
impl MenusClientHost for World {
    fn local_player(&self) -> Option<PlayerRef> {
        self.inner.player(7)
    }
}
impl_client_host_areas!(World, except(menus, config, effects, client_view, screens));
impl ClientHost for World {}
impl Backend for World {}
impl KeysBackend for World {
    fn block_key_id(&self, key: BlockKey) -> String {
        BLOCKS[parts_installation::block_key_slot(key) as usize].into()
    }
    fn entity_type_key_id(&self, key: EntityTypeKey) -> String {
        KINDS[parts_installation::entity_type_key_slot(key) as usize].into()
    }
}
impl EntitiesBackend for World {
    fn entity_name(&self, _: EntityRef) -> Option<String> {
        None
    }
    fn entity_position(&self, entity: EntityRef) -> Option<[f64; 3]> {
        if entity.id() == ME {
            return Some(self.me);
        }
        Some(self.beings.get(&entity.id())?.at)
    }
    fn entity_rotation(&self, _: EntityRef) -> Option<[f32; 2]> {
        Some([90.0, 0.0])
    }
    fn entity_is_alive(&self, entity: EntityRef) -> Option<bool> {
        if entity.id() == ME {
            return Some(self.alive);
        }
        Some(self.beings.get(&entity.id())?.alive)
    }
    fn entity_kind(&self, entity: EntityRef) -> Option<EntityTypeKey> {
        let kind = self.beings.get(&entity.id())?.kind;
        Some(parts_installation::entity_type_key(kind as u32))
    }
}
impl_backend_areas!(World, except(entities, keys));

/// No server says whose a respawn anchor's explosion is, and many don't for an end crystal's.
fn explosions_you_set_off_are_yours() {
    let crystal = |z| Being {
        kind: 2,
        at: [0.0, 64.0, z],
        alive: true,
    };
    // What blew up, whether the server says they are hurt or only that they die, how long after, and
    // whether it is your kill.
    for (crystal_at, block, notice, after, yours) in [
        (Some(4.0), None, true, 3, true),
        (Some(4.0), None, false, 3, true),
        (None, Some(0), true, 3, true),
        (None, Some(0), false, 3, true),
        (None, Some(1), true, 3, false),
        (None, None, true, 3, false),
        (Some(30.0), None, true, 3, false),
        (Some(4.0), None, true, FUSE as usize + 1, false),
        (Some(4.0), None, false, FUSE as usize + 1, false),
    ] {
        let mut world = World::new(0);
        if let Some(z) = crystal_at {
            let them = world.beings.insert(10, crystal(z)).unwrap();
            world.click();
            world.beings.insert(10, them);
        }
        world.aims_at = block;
        world.use_item();
        world.tick(after);
        if notice {
            world.hurt(None);
        }
        world.being().alive = false;
        world.tick(1);
        let posed = world.posed(10, 1).is_some();
        assert_eq!(posed, yours, "{crystal_at:?} {block:?} {notice} {after}");
    }
    // Somebody else's crystal, though you blew one up too.
    let mut world = World::new(0);
    world.aims_at = Some(0);
    world.use_item();
    world.hurt(Some(10));
    assert!(lock(&CLIENT).hits.is_empty());
}

/// Your own death: seen from behind, once, and then the view is yours again.
fn you_play_one_too() {
    let mut world = World::new(0);
    world.alive = false;
    world.tick(1);
    assert!(world.posed(ME, 1).is_some());
    assert_eq!(world.camera.get(), CameraType::ThirdPersonBack);
    world.tick(LENGTH as usize + 5);
    assert!(!world.sounds.borrow().is_empty());
    assert!(lock(&CLIENT).kills.is_empty(), "once a death");
    world.alive = true;
    world.tick(1);
    assert_eq!(world.camera.get(), CameraType::FirstPerson);
    // A view of your own choice stays.
    world.camera.set(CameraType::ThirdPersonFront);
    world.alive = false;
    world.tick(1);
    assert!(world.posed(ME, 1).is_some());
    world.alive = true;
    world.tick(1);
    assert_eq!(world.camera.get(), CameraType::ThirdPersonFront);

    let mut world = World::new(0);
    world.off = vec!["own"];
    world.alive = false;
    world.tick(1);
    assert!(world.posed(ME, 1).is_none());
    assert_eq!(world.camera.get(), CameraType::FirstPerson);
}

fn each_animation_is_heard_and_seen_once() {
    let keys = || show::BITS.iter().enumerate();
    let _ = PARTICLES.set(
        keys()
            .map(|(i, _)| parts_installation::particle_key(i as u32))
            .collect(),
    );
    for (i, play) in ALL.into_iter().enumerate() {
        let (sounds, puffs) = show::show(play);
        assert!(!sounds.is_empty() && !puffs.is_empty(), "{play:?}");
        let mut world = World::new(0);
        world.type_in(&format!("{COMMAND} {}", i + 1));
        world.tick(LENGTH as usize + 5);
        let heard = world.sounds.borrow();
        assert_eq!(heard.len(), sounds.len(), "{play:?}");
        for sound in heard.iter() {
            assert!(
                sound.volume > 0.0 && (0.5..=2.0).contains(&sound.pitch),
                "{play:?}"
            );
        }
        // Enough to see, and nothing a slower computer would feel.
        assert!(
            (20..700).contains(&world.particles.len()),
            "{play:?} {}",
            world.particles.len()
        );
        for [x, y, z] in &world.particles {
            assert!(
                x.abs() < 14.0 && z.abs() < 14.0 && (60.0..78.0).contains(y),
                "{play:?}"
            );
        }
        assert_eq!(world.fireworks, usize::from(play == Move::Fireworks));
    }
    // Each switch turns off its own.
    for (off, heard, seen) in [("sounds", false, true), ("effects", true, false)] {
        let mut world = World::new(0);
        world.off = vec![off];
        world.type_in(COMMAND);
        world.tick(20);
        assert_eq!(
            (
                !world.sounds.borrow().is_empty(),
                !world.particles.is_empty()
            ),
            (heard, seen)
        );
    }
    // The settings' Discord row opens the link, and no other does.
    let mut world = World::new(0);
    for (key, opened) in [("sounds", 0), ("discord", 1)] {
        let mut event = SettingChangedEvent { mod_id: ID, key };
        PapillonKill.setting_changed(&mut world, &mut event);
        assert_eq!(world.opened.borrow().len(), opened);
    }
    assert_eq!(
        *world.opened.borrow(),
        ["https://discord.com/invite/K5HhUzF38W"]
    );
}

/// The worlds share the mod's one state, as they do in the game: one after the other.
#[test]
fn from_the_hit_to_the_animation() {
    // A server that shows the death: the body plays it, then its shape goes on once it is gone.
    let mut world = World::new(0);
    world.strike();
    assert!(world.posed(10, 0).is_none(), "alive, a body is its own");
    world.tick(3);
    world.being().alive = false;
    world.tick(1);
    assert!(world.posed(10, 1).is_some() && world.soul().is_empty());
    world.click();
    world.being().at[0] = 1.5;
    for time in 2..=20 {
        world.tick(1);
        assert!(world.posed(10, time).is_some());
        assert!(world.soul().is_empty(), "one body at a time");
    }
    world.beings.clear();
    world.tick(2);
    let soul = world.soul();
    assert!(!soul.is_empty() && lock(&CLIENT).kills[&10].at[0] == 1.5);
    world.tick(40);
    assert!(world.soul().is_empty() && lock(&CLIENT).kills.is_empty());

    // The killer stays where they are, and the victim comes back elsewhere, with the same id.
    let mut world = World::new(0);
    world.strike();
    world.being().alive = false;
    world.tick(1);
    assert!(world.posed(10, 1).is_some());
    (world.being().alive, world.being().at) = (true, [500.0, 64.0, 0.0]);
    world.tick(2);
    assert!(world.posed(10, 0).is_none(), "back alive");
    assert_eq!(lock(&CLIENT).kills[&10].at, [0.0, 64.0, 2.0]);
    assert!(!world.soul().is_empty());

    // A server that takes the loser away at once.
    let mut world = World::new(0);
    world.strike();
    world.tick(3);
    world.beings.clear();
    world.tick(1);
    let soul = world.soul();
    assert!(!soul.is_empty());
    for quad in &soul {
        for [x, y, z] in quad.corners {
            assert!(
                x.abs() < 1.5 && (z - 2.0).abs() < 1.5,
                "where they stood: {x} {z}"
            );
            assert!((63.99..66.5).contains(&y), "on the ground: {y}");
        }
    }

    // No kill of yours: not hit, hit long ago, left behind by a teleport, or no player.
    let mut world = World::new(0);
    world.being().alive = false;
    world.tick(1);
    assert!(world.posed(10, 1).is_none());
    let mut world = World::new(0);
    world.strike();
    world.tick(GONE as usize + 1);
    world.beings.clear();
    world.tick(1);
    assert!(world.soul().is_empty());
    let mut world = World::new(0);
    world.strike();
    world.tick(CREDIT as usize + 1);
    world.being().alive = false;
    world.tick(1);
    assert!(world.posed(10, 1).is_none());
    let mut world = World::new(0);
    world.strike();
    world.beings.clear();
    world.me[0] = 40.0;
    world.tick(1);
    assert!(world.soul().is_empty());
    let mut world = World::new(1);
    world.strike();
    world.beings.clear();
    world.tick(1);
    assert!(world.soul().is_empty(), "a zombie dies as ever");

    // An arrow of yours, and one of somebody else's. The notice may come once they are dead.
    for (by, plays) in [(ME, true), (10, false)] {
        for dead in [false, true] {
            let mut world = World::new(0);
            world.being().alive = !dead;
            world.hurt(Some(by));
            world.being().alive = false;
            world.tick(1);
            assert_eq!(world.posed(10, 1).is_some(), plays);
        }
    }

    explosions_you_set_off_are_yours();
    you_play_one_too();
    each_animation_is_heard_and_seen_once();

    // The preview: one after the other, or by number.
    let mut world = World::new(0);
    let playing = || lock(&CLIENT).kills.get(&ME).map(|kill| kill.play);
    assert!(!world.type_in("kill @e") && playing().is_none());
    assert!(world.type_in(COMMAND) && playing() == Some(Move::Backflip));
    assert!(world.posed(ME, 0).is_some());
    assert!(world.type_in(COMMAND) && playing() == Some(Move::Frontflip));
    assert!(world.type_in("papillonkill 44") && playing() == Some(Move::JumpingJacks));
    assert!(world.type_in("papillonkill 9999") && playing() == Some(Move::JumpingJacks));

    // At random: never twice in a row, and all of them come before one comes again.
    let mut client = Client::NEW;
    let mut order = Vec::new();
    for _ in 0..430 {
        client.ticks += 40;
        order.push(client.draw_lot([1.5, 64.0, 2.5]));
    }
    assert!(order.windows(2).all(|two| two[0] != two[1]));
    for each in ALL {
        let times = order.iter().filter(|play| **play == each).count();
        assert!((8..=12).contains(&times), "{each:?} {times}");
    }
    let mut first = order[..43].to_vec();
    first.sort_by_key(|play| ALL.iter().position(|each| each == play));
    first.dedup();
    assert_eq!(first.len(), 43, "none came twice");

    // A game just started: where you fight decides, and all come first at some place.
    let mut firsts: Vec<Move> = Vec::new();
    for place in 0..2000 {
        let mut client = Client::NEW;
        client.ticks = 100;
        let play = client.draw_lot([f64::from(place) * 0.37, 64.0, 8.25]);
        if !firsts.contains(&play) {
            firsts.push(play);
        }
    }
    assert!(firsts.len() >= 43, "{}", firsts.len());

    a_totem_is_no_death();
    a_swing_the_server_refuses_is_no_hit();
}

fn a_swing_the_server_refuses_is_no_hit() {
    // Swung at, then gone, hurt by nobody, by somebody else, by you, or just turning red.
    for (by, red, plays) in [
        (None, 0, false),
        (Some(10), 10, false),
        (Some(ME), 0, true),
        (None, 10, true),
    ] {
        let mut world = World::new(0);
        world.posed(10, 0);
        world.click();
        if by.is_some() {
            world.hurt(by);
        }
        world.red = red;
        world.posed(10, 0);
        world.tick(2);
        world.beings.clear();
        world.tick(1);
        assert_eq!(!world.soul().is_empty(), plays, "{by:?} {red}");
    }
    // Red already when you swung: that was another hit.
    let mut world = World::new(0);
    world.red = 6;
    world.posed(10, 0);
    world.click();
    world.red = 5;
    world.posed(10, 0);
    world.beings.clear();
    world.tick(1);
    assert!(world.soul().is_empty());
    // Dead right after the swing, which is all the server shows; dead before it is not yours.
    for alive in [true, false] {
        let mut world = World::new(0);
        world.being().alive = alive;
        world.click();
        world.being().alive = false;
        world.tick(1);
        assert_eq!(world.posed(10, 1).is_some(), alive);
    }
}

fn a_totem_is_no_death() {
    let pop = |world: &mut World, id: u32| {
        let entity = EntityRef::new(world.entity(10).unwrap().epoch(), id);
        let mut event = EntityEventReceivedEvent { entity, event: 35 };
        PapillonKill.entity_event_received(world, &mut event);
    };
    // Yours: neither the animation nor the view behind you, whichever the server says first.
    for dead_first in [false, true] {
        let mut world = World::new(0);
        world.alive = !dead_first;
        world.tick(1);
        pop(&mut world, ME);
        world.alive = false;
        world.tick(1);
        world.alive = true;
        world.tick(1);
        assert!(world.posed(ME, 0).is_none());
        assert_eq!(world.camera.get(), CameraType::FirstPerson);
        world.tick(SAVED as usize);
        // Dying for real afterwards still counts.
        world.alive = false;
        world.tick(1);
        assert!(world.posed(ME, 1).is_some());
    }
    // Another player's, with the hurt notice after it.
    let mut world = World::new(0);
    world.click();
    pop(&mut world, 10);
    world.hurt(Some(ME));
    world.being().alive = false;
    world.tick(2);
    world.being().alive = true;
    world.tick(LENGTH as usize);
    assert!(world.posed(10, 0).is_none() && world.sounds.borrow().is_empty());
    world.strike();
    world.being().alive = false;
    world.tick(1);
    assert!(world.posed(10, 1).is_some());
}

#[test]
fn a_death_the_server_hides_is_a_kill() {
    let fighter = Look::default();
    let spectator = Look {
        spectator: true,
        ..fighter
    };
    let hidden = Look {
        invisible: true,
        ..fighter
    };
    for (before, now, moved) in [
        (fighter, spectator, 0.0),
        (fighter, hidden, 0.0),
        (fighter, fighter, 60.0),
    ] {
        assert!(before.died(now, moved), "{before:?} {now:?} {moved}");
    }
    // Fighting on: knocked back, a pearl, under a potion all along, and one that wears off.
    for (before, now, moved) in [
        (fighter, fighter, 0.5),
        (fighter, fighter, 20.0),
        (hidden, hidden, 1.0),
        (hidden, fighter, 1.0),
    ] {
        assert!(!before.died(now, moved), "{before:?} {now:?} {moved}");
    }
    // What a server says of it.
    for (line, both) in [
        ("Alice was slain by Bob_1 using [Mace]", true),
        ("\u{2694} Bob_1 \u{bb} Alice", true),
        ("Alice joined the game", false),
        ("Alice was slain by Bob_12", false),
    ] {
        assert_eq!(names_both(line, "Bob_1", "Alice"), both, "{line}");
    }
}
