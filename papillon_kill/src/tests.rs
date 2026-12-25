//! The animations as bodies on the ground, and a window's side of kills against a small world
//! standing in for the game.
use super::*;
use mod_api::__private::parts_installation;
use mod_api::prelude::*;
use mod_api::testing::FakeHost;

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
    let half: Vec<_> = ALL.iter().map(|play| corners(*play, 0.4)).collect();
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
const KINDS: [&str; 2] = ["minecraft:player", "minecraft:zombie"];

struct Being {
    kind: usize,
    at: [f64; 3],
    alive: bool,
}

struct World {
    inner: FakeHost,
    me: [f64; 3],
    beings: BTreeMap<u32, Being>,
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
            hurt_time: 0,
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
impl_host_areas!(World, except(entities, config));
impl MenusClientHost for World {
    fn local_player(&self) -> Option<PlayerRef> {
        self.inner.player(7)
    }
}
impl_client_host_areas!(World, except(menus));
impl ClientHost for World {}
impl Backend for World {}
impl KeysBackend for World {
    fn entity_type_key_id(&self, key: EntityTypeKey) -> String {
        KINDS[parts_installation::entity_type_key_slot(key) as usize].into()
    }
}
impl EntitiesBackend for World {
    fn entity_position(&self, entity: EntityRef) -> Option<[f64; 3]> {
        if entity.id() == ME {
            return Some(self.me);
        }
        Some(self.beings.get(&entity.id())?.at)
    }
    fn entity_is_alive(&self, entity: EntityRef) -> Option<bool> {
        Some(self.beings.get(&entity.id())?.alive)
    }
    fn entity_kind(&self, entity: EntityRef) -> Option<EntityTypeKey> {
        let kind = self.beings.get(&entity.id())?.kind;
        Some(parts_installation::entity_type_key(kind as u32))
    }
}
impl_backend_areas!(World, except(entities, keys));

/// The worlds share the mod's one state, as they do in the game: one after the other.
#[test]
fn from_the_hit_to_the_animation() {
    // A server that shows the death: the body plays it, then its shape goes on once it is gone.
    let mut world = World::new(0);
    world.click();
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
    world.tick(10);
    assert!(world.soul().is_empty() && lock(&CLIENT).kills.is_empty());

    // The killer stays where they are, and the victim comes back elsewhere, with the same id.
    let mut world = World::new(0);
    world.click();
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
    world.click();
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
    world.click();
    world.tick(GONE as usize + 1);
    world.beings.clear();
    world.tick(1);
    assert!(world.soul().is_empty());
    let mut world = World::new(0);
    world.click();
    world.tick(CREDIT as usize + 1);
    world.being().alive = false;
    world.tick(1);
    assert!(world.posed(10, 1).is_none());
    let mut world = World::new(0);
    world.click();
    world.beings.clear();
    world.me[0] = 40.0;
    world.tick(1);
    assert!(world.soul().is_empty());
    let mut world = World::new(1);
    world.click();
    world.beings.clear();
    world.tick(1);
    assert!(world.soul().is_empty(), "a zombie dies as ever");

    // An arrow of yours, and one of somebody else's.
    for (by, plays) in [(ME, true), (10, false)] {
        let mut world = World::new(0);
        let mut event = ClientLivingHurtEvent {
            entity: world.entity(10).unwrap(),
            causing_entity: world.entity(by),
            direct_entity: None,
        };
        PapillonKill.client_living_hurt(&mut world, &mut event);
        world.being().alive = false;
        world.tick(1);
        assert_eq!(world.posed(10, 1).is_some(), plays);
    }

    // The preview: one after the other, or by number.
    let mut world = World::new(0);
    let playing = || lock(&CLIENT).kills.get(&ME).map(|kill| kill.play);
    assert!(!world.type_in("kill @e") && playing().is_none());
    assert!(world.type_in(COMMAND) && playing() == Some(Move::Backflip));
    assert!(world.posed(ME, 0).is_some());
    assert!(world.type_in(COMMAND) && playing() == Some(Move::Frontflip));
    assert!(world.type_in("papillonkill 28") && playing() == Some(Move::Dragged));
    assert!(world.type_in("papillonkill 9999") && playing() == Some(Move::Dragged));

    // At random: never twice in a row, and all of them come.
    let mut client = Client::NEW;
    let mut times = [0; ALL.len()];
    let mut last = None;
    for _ in 0..2800 {
        client.ticks += 40;
        let play = client.draw_lot();
        assert_ne!(last, Some(play));
        last = Some(play);
        times[ALL.iter().position(|each| *each == play).unwrap()] += 1;
    }
    assert!(
        times.iter().all(|times| (50..170).contains(times)),
        "{times:?}"
    );
}
