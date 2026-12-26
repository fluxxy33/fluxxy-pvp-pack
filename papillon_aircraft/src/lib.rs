//! Papillon Aircraft: a biplane to craft, park and fly.
//!
//! Parked, the plane is an entity of this mod. In flight the pilot is what flies: their own game
//! gives them the plane's speed, so the controls answer at once and the game's own collisions hold,
//! and the server keeps the entity on them, so a crash or a logout never loses the plane. The game
//! doesn't draw a mod's entities, so the server tells the players near where each plane is and this
//! mod draws it. The item is a vanilla one with this mod's data: a client that has the mod still
//! joins servers that don't.
mod pose;
mod rules;

use mod_api::*;
use rules::{Keys, Plane};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

const ID: &str = "papillon_aircraft";
const KIND: &str = "papillon_aircraft:biplane";
const DISCORD: &str = "https://discord.com/invite/K5HhUzF38W";
const ITEM: &str = "minecraft:minecart";
const CREATIVE_TAB: &str = "minecraft:tools_and_utilities";
const ENGINE: &str = "minecraft:entity.bee.loop";
/// Its box when parked, and in flight, where it must fit wherever the pilot does.
const PARKED: [f64; 2] = [2.5, 1.5];
const FLYING: [f64; 2] = [0.5, 0.5];
/// A pilot who gets farther than this in a tick was teleported: the flight is over.
const LOST: f64 = 16.0;
/// A plane this far behind its pilot is stuck on something they got past.
const STUCK: f64 = 2.0;
/// How far away players see it fly.
const SEEN: f64 = 160.0;
/// Ticks without news of a plane after which a client forgets it.
const SILENCE: u64 = 100;
/// A resting plane is told of this often.
const REST: u64 = 20;
const MODELS: [&str; 2] = [
    "papillon_aircraft:block/biplane",
    "papillon_aircraft:block/propeller",
];

/// Server to client: you are flying `plane`.
#[derive(PayloadCodec)]
struct Board {
    plane: VarInt,
    yaw: f32,
}
/// Server to client: `plane` stands there, without a pilot.
#[derive(PayloadCodec)]
struct Parked {
    plane: VarInt,
    x: f64,
    y: f64,
    z: f64,
    yaw: f32,
}
/// Server to client: `plane` is no more.
#[derive(PayloadCodec)]
struct Gone {
    plane: VarInt,
}
/// Server to client: how the plane that player `pilot` flies stands.
#[derive(PayloadCodec)]
struct Flown {
    plane: VarInt,
    pilot: VarInt,
    yaw: f32,
    pitch: f32,
    roll: f32,
    speed: f32,
}
/// Client to server: how my plane stands.
#[derive(PayloadCodec)]
struct Steer {
    yaw: f32,
    pitch: f32,
    roll: f32,
    speed: f32,
}
/// Client to server: I get off, wrecking the plane when `damage` is above 0.
#[derive(PayloadCodec)]
struct Leave {
    damage: f32,
}

static BOARD: OnceLock<ToClient<Board>> = OnceLock::new();
static PARK: OnceLock<ToClient<Parked>> = OnceLock::new();
static GONE: OnceLock<ToClient<Gone>> = OnceLock::new();
static FLOWN: OnceLock<ToClient<Flown>> = OnceLock::new();
static STEER: OnceLock<ToServer<Steer>> = OnceLock::new();
static LEAVE: OnceLock<ToServer<Leave>> = OnceLock::new();
static SMOKE: OnceLock<ParticleKey> = OnceLock::new();
static BLAST: OnceLock<ParticleKey> = OnceLock::new();

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Attitude {
    yaw: f32,
    pitch: f32,
    roll: f32,
    speed: f32,
}

impl Attitude {
    fn of(plane: &Plane) -> Self {
        Self {
            yaw: plane.yaw,
            pitch: plane.pitch,
            roll: plane.roll,
            speed: plane.speed as f32,
        }
    }

    /// Between this and `to`, the short way round.
    fn towards(self, to: Self, t: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Self {
            yaw: self.yaw + rules::turn(self.yaw, to.yaw) * t,
            pitch: mix(self.pitch, to.pitch),
            roll: mix(self.roll, to.roll),
            speed: mix(self.speed, to.speed),
        }
    }
}

#[derive(Clone, Copy)]
struct Flight {
    plane: u32,
    level: LevelRef,
    /// Where the pilot was last.
    at: [f64; 3],
    stands: Attitude,
}

struct Server {
    ticks: u64,
    /// By pilot.
    flights: BTreeMap<u128, Flight>,
    /// What clients sent, for the next tick: only the last of each counts.
    steers: BTreeMap<u128, Attitude>,
    leaves: BTreeMap<u128, f32>,
    /// Every loaded plane.
    planes: BTreeSet<u32>,
}

impl Server {
    const NEW: Self = Self {
        ticks: 0,
        flights: BTreeMap::new(),
        steers: BTreeMap::new(),
        leaves: BTreeMap::new(),
        planes: BTreeSet::new(),
    };
}

static SERVER: Mutex<Server> = Mutex::new(Server::NEW);

/// The plane this window's player flies.
#[derive(Clone, Copy)]
struct Own {
    plane: u32,
    stands: Plane,
    /// Where the player was when the last move was asked for.
    from: Option<[f64; 3]>,
    keys: Keys,
    leave: bool,
}

/// Where a plane is.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    Parked([f64; 3]),
    /// On this player.
    Flown(u32),
}

/// A plane near, as this client knows it.
struct Shown {
    place: Place,
    was: Attitude,
    now: Attitude,
    /// The last news, which the next tick shows.
    next: Attitude,
    blades: f32,
    heard: u64,
    sound: Option<SoundRef>,
}

impl Shown {
    /// How far the propeller turns in a tick, in degrees.
    fn spin(&self) -> f32 {
        match self.place {
            Place::Parked(_) => 0.0,
            Place::Flown(_) => 47.0 + self.now.speed * 40.0,
        }
    }
}

struct Client {
    ticks: u64,
    own: Option<Own>,
    shown: BTreeMap<u32, Shown>,
    models: Option<[ModelRef; 2]>,
}

impl Client {
    const NEW: Self = Self {
        ticks: 0,
        own: None,
        shown: BTreeMap::new(),
        models: None,
    };

    /// Sits this player in `plane`; in flight, it goes on in it.
    fn board(&mut self, plane: u32, yaw: f32) {
        if let Some(own) = &mut self.own {
            if let Some(shown) = self.shown.remove(&own.plane) {
                self.shown.insert(plane, shown);
            }
            own.plane = plane;
            return;
        }
        self.own = Some(Own {
            plane,
            stands: Plane::facing(yaw),
            from: None,
            keys: Keys::default(),
            leave: false,
        });
    }

    fn news(&mut self, plane: u32, place: Place, stands: Attitude) {
        let heard = self.ticks;
        let shown = self.shown.entry(plane).or_insert(Shown {
            place,
            was: stands,
            now: stands,
            next: stands,
            blades: 90.0,
            heard,
            sound: None,
        });
        (shown.place, shown.next, shown.heard) = (place, stands, heard);
    }
}

static CLIENT: Mutex<Client> = Mutex::new(Client::NEW);

fn lock<T>(state: &Mutex<T>) -> MutexGuard<'_, T> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A component read and written as the NBT it is.
struct Raw(&'static str);

impl Component for Raw {
    type Value = Tag;
    fn id(&self) -> &str {
        self.0
    }
    fn decode(&self, value: &Tag) -> Option<Tag> {
        Some(value.clone())
    }
    fn encode(&self, value: Tag) -> Tag {
        value
    }
}

const CUSTOM_DATA: Raw = Raw("minecraft:custom_data");

fn string(value: &str) -> Tag {
    Tag::String(value.into())
}

fn is_aircraft(stack: &ItemStack) -> bool {
    matches!(stack.get(&CUSTOM_DATA), Some(Tag::Compound(data)) if data.contains_key(&ID.into()))
}

fn new_aircraft(item: ItemKey) -> Option<ItemStack> {
    let mut stack = ItemStack::of(item);
    let name = Tag::compound([
        ("translate", string("papillon_aircraft.item")),
        ("fallback", string("Papillon Biplane")),
        ("italic", Tag::Byte(0)),
    ]);
    let own = Tag::compound([(ID, Tag::Compound(Compound::new()))]);
    for (component, value) in [
        (CUSTOM_DATA, own),
        (
            Raw("minecraft:item_model"),
            string("papillon_aircraft:biplane"),
        ),
        (Raw("minecraft:custom_name"), name),
    ] {
        stack.set(&component, value).ok()?;
    }
    Some(stack)
}

fn item(host: &dyn Host) -> Option<ItemStack> {
    let id = Identifier::parse(ITEM).ok()?;
    new_aircraft(host.item_key(&id)?)
}

fn wire(id: u32) -> VarInt {
    VarInt(i32::try_from(id).unwrap_or(-1))
}

fn far(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

/// The players near enough to `at` to see a plane there.
fn near(host: &dyn Host, level: LevelRef, at: [f64; 3]) -> Vec<PlayerRef> {
    let mut players = level.online_players(host).unwrap_or_default();
    players.retain(|player| {
        let there = player.entity().position(host);
        there.is_some_and(|there| far(at, there) < SEEN)
    });
    players
}

/// Sets a plane down where the player clicked. Whether it did.
fn set_down(host: &mut dyn ServerHost, player: u128, hand: Hand, hit: BlockHit) -> bool {
    let Some(player) = host.player(player) else {
        return false;
    };
    let (Some(level), Some(living)) = (player.level(host), host.living(player.entity())) else {
        return false;
    };
    let [x, y, z] = hit.point;
    // Room for the hull and the pilot; the wings may brush leaves.
    let room = [x - 0.7, y + 0.05, z - 0.7, x + 0.7, y + 2.0, z + 0.7];
    if hit.face != [0, 1, 0]
        || !level
            .collision_boxes(host, room)
            .is_some_and(|boxes| boxes.is_empty())
    {
        let _ = player.action_bar(
            host,
            Text::translate("papillon_aircraft.message.room", vec![]),
        );
        return false;
    }
    let yaw = player.entity().rotation(host).map_or(0.0, |turn| turn[0]);
    let mut spawn = EntitySpawn::new(SpawnBody::General);
    spawn.rotation = Some([yaw, 0.0]);
    if level.spawn_entity(host, KIND, [x, y, z], &spawn).is_none() {
        return false;
    }
    if player.has_infinite_materials(host) != Some(true) {
        // One at a time: the item doesn't stack.
        let _ = living.set_hand_item(host, hand, None);
    }
    let _ = level.play_sound(
        host,
        "minecraft:block.wood.place",
        [x, y, z],
        SoundSource::Neutral,
        1.0,
        0.8,
    );
    true
}

/// Puts the player at the controls.
fn board(host: &mut dyn ServerHost, player: PlayerRef, plane: EntityRef) {
    {
        let server = lock(&SERVER);
        let taken = server
            .flights
            .values()
            .any(|flight| flight.plane == plane.id());
        if taken || server.flights.contains_key(&player.uuid()) {
            return;
        }
    }
    let (Some(level), Some(at)) = (player.level(host), plane.position(host)) else {
        return;
    };
    let yaw = plane.rotation(host).map_or(0.0, |turn| turn[0]);
    let start = Board {
        plane: wire(plane.id()),
        yaw,
    };
    // Without the mod the client can't fly it.
    if player.entity().vehicle(host).is_some()
        || !BOARD
            .get()
            .is_some_and(|token| token.send(host, player, &start).is_ok())
    {
        return;
    }
    let key = |name: &str| Text::new(text::TextContent::Keybind(name.into()));
    let keys = ["key.forward", "key.back", "key.sneak"].map(key).to_vec();
    let controls = Text::translate("papillon_aircraft.message.controls", keys);
    let _ = player.action_bar(host, controls);
    let _ = player.entity().teleport_to(host, at, None);
    let _ = plane.set_pickable(host, false);
    let _ = plane.set_dimensions(host, FLYING[0], FLYING[1]);
    let stands = Attitude {
        yaw,
        ..Attitude::default()
    };
    let mut server = lock(&SERVER);
    server.steers.remove(&player.uuid());
    server.leaves.remove(&player.uuid());
    let flight = Flight {
        plane: plane.id(),
        level,
        at,
        stands,
    };
    server.flights.insert(player.uuid(), flight);
}

/// Leaves the plane where it is for anyone to take, and tells the players near.
fn park(host: &mut dyn ServerHost, plane: EntityRef) {
    let _ = plane.set_pickable(host, true);
    let _ = plane.set_dimensions(host, PARKED[0], PARKED[1]);
    let (Some(level), Some(at)) = (plane.level(host), plane.position(host)) else {
        return;
    };
    let yaw = plane.rotation(host).map_or(0.0, |turn| turn[0]);
    let [x, y, z] = at;
    let news = Parked {
        plane: wire(plane.id()),
        x,
        y,
        z,
        yaw,
    };
    for player in near(host, level, at) {
        // Refused by a client without the mod, which sees no plane at all.
        let _ = PARK.get().map(|token| token.send(host, player, &news));
    }
}

/// Ends a flight; above 0, `damage` hurts the pilot and leaves the plane as its item.
fn end(host: &mut dyn ServerHost, uuid: u128, damage: f32) {
    let Some(flight) = lock(&SERVER).flights.remove(&uuid) else {
        return;
    };
    // Wherever they are by now, too far for the news of the parked plane perhaps.
    if let (Some(pilot), Some(token)) = (host.player(uuid), GONE.get()) {
        let plane = wire(flight.plane);
        let _ = token.send(host, pilot, &Gone { plane });
    }
    if let Some(plane) = host.entity(flight.plane) {
        let _ = plane.set_rotation(host, flight.stands.yaw, 0.0);
        park(host, plane);
        if damage > 0.0 {
            let at = plane.position(host).unwrap_or_default();
            break_down(host, plane, true);
            let _ = flight.level.play_sound(
                host,
                "minecraft:entity.generic.explode",
                at,
                SoundSource::Neutral,
                0.7,
                1.3,
            );
            if let Some(blast) = BLAST.get() {
                let options = ParticleOptions::simple(*blast);
                let _ = flight.level.send_particles(
                    host,
                    &options,
                    None,
                    [at[0], at[1] + 1.0, at[2]],
                    [0.8, 0.4, 0.8],
                    0.0,
                    6,
                );
            }
        }
    }
    if damage > 0.0
        && let Some(player) = host.player(uuid)
    {
        let _ = player
            .entity()
            .hurt(host, "minecraft:fly_into_wall", damage, None, None);
    }
}

/// Takes the plane out of the world, as its item when `drops`.
fn break_down(host: &mut dyn ServerHost, plane: EntityRef, drops: bool) {
    if drops {
        let Some(stack) = item(&*host) else {
            return;
        };
        // Kept in the world rather than lost when the item can't be dropped.
        if !matches!(plane.spawn_at_location(host, stack, 0.5), Ok(Some(_))) {
            return;
        }
    }
    let gone = Gone {
        plane: wire(plane.id()),
    };
    if plane.discard(host)
        && let Some(token) = GONE.get()
    {
        let _ = token.send_to_all(host, &gone);
    }
}

/// The plane the pilot at `at` flies from now on: a new one there when `plane` is stuck behind.
fn catch_up(
    host: &mut dyn ServerHost,
    pilot: PlayerRef,
    plane: EntityRef,
    level: LevelRef,
    at: [f64; 3],
) -> EntityRef {
    if plane
        .position(host)
        .is_some_and(|there| far(at, there) < STUCK)
    {
        return plane;
    }
    let Some(fresh) = level.spawn_entity(host, KIND, at, &EntitySpawn::new(SpawnBody::General))
    else {
        return plane;
    };
    let _ = fresh.set_pickable(host, false);
    let _ = fresh.set_dimensions(host, FLYING[0], FLYING[1]);
    let start = Board {
        plane: wire(fresh.id()),
        yaw: 0.0,
    };
    let _ = BOARD.get().map(|token| token.send(host, pilot, &start));
    break_down(host, plane, false);
    fresh
}

/// One tick of one flight.
fn follow(host: &mut dyn ServerHost, uuid: u128, flight: Flight, ticks: u64) {
    let (steer, leave) = {
        let mut server = lock(&SERVER);
        (server.steers.remove(&uuid), server.leaves.remove(&uuid))
    };
    let player = host.player(uuid);
    let (Some(player), Some(plane)) = (player, host.entity(flight.plane)) else {
        return end(host, uuid, 0.0);
    };
    let me = player.entity();
    let (Some(at), Some(there)) = (me.position(host), plane.position(host)) else {
        return end(host, uuid, 0.0);
    };
    if leave.is_some()
        || me.is_alive(host) != Some(true)
        || player.is_spectator(host) == Some(true)
        || me.vehicle(host).is_some()
        || far(at, flight.at) > LOST
    {
        return end(host, uuid, leave.unwrap_or(0.0));
    }
    let stands = steer.unwrap_or(flight.stands);
    let delta = [0, 1, 2].map(|i| at[i] - there[i]);
    let _ = plane.displace(host, delta, MoveCause::SelfMovement);
    let plane = catch_up(host, player, plane, flight.level, at);
    let _ = plane.set_rotation(host, stands.yaw, stands.pitch);
    let _ = me.set_fall_distance(host, 0.0);
    if let Some(flight) = lock(&SERVER).flights.get_mut(&uuid) {
        (flight.plane, flight.stands, flight.at) = (plane.id(), stands, at);
    }
    let news = Flown {
        plane: wire(plane.id()),
        pilot: wire(me.id()),
        yaw: stands.yaw,
        pitch: stands.pitch,
        roll: stands.roll,
        speed: stands.speed,
    };
    for other in near(host, flight.level, at) {
        let _ = FLOWN.get().map(|token| token.send(host, other, &news));
    }
    if ticks.is_multiple_of(3)
        && stands.speed > 0.1
        && let Some(smoke) = SMOKE.get()
    {
        let nose = rules::heading(stands.yaw, stands.pitch);
        let from = [
            at[0] + nose[0] * 1.8,
            at[1] + 0.6 + nose[1] * 1.8,
            at[2] + nose[2] * 1.8,
        ];
        let options = ParticleOptions::simple(*smoke);
        let _ = flight
            .level
            .send_particles(host, &options, None, from, [0.05; 3], 0.01, 1);
    }
}

/// One tick of the server's level: the flights in it, then the parked planes, which fall to the ground.
fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let (ticks, flights, parked) = {
        let mut server = lock(&SERVER);
        server.ticks += 1;
        let flights: Vec<_> = server
            .flights
            .iter()
            .map(|(uuid, flight)| (*uuid, *flight))
            .collect();
        let flying = |id: &u32| flights.iter().any(|(_, flight)| flight.plane == *id);
        let parked: Vec<u32> = server
            .planes
            .iter()
            .copied()
            .filter(|id| !flying(id))
            .collect();
        (server.ticks, flights, parked)
    };
    for (uuid, flight) in flights {
        let there = host.player(uuid).and_then(|player| player.level(host));
        if flight.level == level {
            if there == Some(level) {
                follow(host, uuid, flight, ticks);
            } else {
                // Through a portal, or gone: the plane stays on this side.
                end(host, uuid, 0.0);
            }
        }
    }
    for id in parked {
        let plane = host.entity(id);
        let Some(plane) = plane.filter(|plane| plane.level(host) == Some(level)) else {
            continue;
        };
        // Resting, it only looks now and then whether the ground is still there.
        if plane.on_ground(host) == Some(true) && !(ticks + u64::from(id)).is_multiple_of(REST) {
            continue;
        }
        // A server that stopped in flight left it as it flew: parked again, whatever it was.
        let _ = plane.displace(host, [0.0, -0.3, 0.0], MoveCause::SelfMovement);
        park(host, plane);
    }
}

/// One tick of the window's player at the controls.
fn pilot(host: &mut dyn ClientHost, player: PlayerRef) {
    let Some(mut own) = lock(&CLIENT).own else {
        return;
    };
    let me = player.entity();
    let (Some(at), Some(look)) = (me.position(host), me.rotation(host)) else {
        return;
    };
    let on_ground = me.on_ground(host) == Some(true);
    let mut plane = own.stands;
    let mut damage = 0.0;
    // Only against something: where chunks aren't loaded yet the game holds the player still.
    if let Some(from) = own.from
        && (on_ground || me.horizontal_collision(host) == Some(true))
    {
        damage = plane.hit([0, 1, 2].map(|i| at[i] - from[i]));
    }
    let wet = me.is_in_water(host) == Some(true) || me.is_in_lava(host) == Some(true);
    if own.leave || damage > 0.0 || wet || me.is_alive(host) != Some(true) {
        // Off the plane, it keeps its way for a moment, but not enough to be hurt by it.
        host.set_local_player_velocity([0.0; 3]);
        let _ = LEAVE.get().map(|token| token.send(host, &Leave { damage }));
        lock(&CLIENT).own = None;
        return;
    }
    let step = plane.fly(own.keys, look, on_ground);
    host.set_local_player_velocity(step);
    let stands = Attitude::of(&plane);
    let steer = Steer {
        yaw: stands.yaw,
        pitch: stands.pitch,
        roll: stands.roll,
        speed: stands.speed,
    };
    let _ = STEER.get().map(|token| token.send(host, &steer));
    (own.stands, own.from) = (plane, Some(at));
    let mut client = lock(&CLIENT);
    client.own = Some(own);
    client.news(own.plane, Place::Flown(me.id()), stands);
}

/// One client tick of every plane near: how it stands, its propeller and its engine.
fn show(host: &mut dyn ClientHost) {
    let engine = host.setting_bool("engine").unwrap_or(true);
    let mut client = lock(&CLIENT);
    client.ticks += 1;
    let ticks = client.ticks;
    client.shown.retain(|_, shown| {
        let silent = ticks - shown.heard > SILENCE;
        let pilot = match shown.place {
            Place::Flown(pilot) => host.entity(pilot).and_then(|pilot| pilot.position(host)),
            Place::Parked(_) => None,
        };
        match pilot.filter(|_| engine && !silent) {
            Some(at) => hum(host, shown, at),
            None => {
                if let Some(sound) = shown.sound.take() {
                    sound.fade(host, 0.0, 8);
                }
            }
        }
        shown.blades = (shown.blades + shown.spin()) % 360.0;
        (shown.was, shown.now) = (shown.now, shown.next);
        !silent
    });
}

/// Keeps the engine running at `at`, higher the faster the plane is.
fn hum(host: &mut dyn ClientHost, shown: &mut Shown, at: [f64; 3]) {
    let pitch = 0.5 + shown.next.speed.clamp(0.0, 1.6) * 0.5;
    let playing = shown
        .sound
        .is_some_and(|sound| sound.set_pitch(host, pitch) && sound.set_position(host, at));
    if !playing {
        let sound = SoundPlay::at(ENGINE, SoundSource::Neutral, at)
            .with_volume(1.5)
            .with_pitch(pitch)
            .looping(0);
        shown.sound = host.play_local_sound(&sound, 0);
    }
}

/// The packs' models, asked for once a load.
fn load_models(host: &dyn ClientHost) {
    let model = |name| {
        let id = Identifier::parse(name).ok()?;
        host.render_assets().model(&id).ok()
    };
    lock(&CLIENT).models = model(MODELS[0]).zip(model(MODELS[1])).map(|(a, b)| [a, b]);
}

fn draw(host: &dyn ClientHost, view: &WorldRenderView, draw: &mut dyn WorldDrawContext) {
    let client = lock(&CLIENT);
    let level = host.local_player().and_then(|player| player.level(host));
    let (Some(models), Some(level)) = (client.models, level) else {
        return;
    };
    let partial = view.partial_tick;
    let mut copies = [Vec::new(), Vec::new()];
    for shown in client.shown.values() {
        let at = match shown.place {
            Place::Parked(at) => Some(at),
            Place::Flown(pilot) => host
                .entity(pilot)
                .and_then(|pilot| pilot.position_at(host, partial)),
        };
        let Some(at) = at else {
            continue;
        };
        let light = |layer| {
            let block = [at[0], at[1] + 1.0, at[2]].map(|v| v.floor() as i32);
            level
                .brightness(host, layer, block)
                .and_then(|light| u8::try_from(light).ok())
        };
        let light = light(LightLayer::Block)
            .zip(light(LightLayer::Sky))
            .and_then(|(block, sky)| LightCoords::new(block, sky))
            .unwrap_or(LightCoords::FULL_BRIGHT);
        let stands = shown.was.towards(shown.now, partial);
        let blades = shown.blades + shown.spin() * partial;
        let poses = pose::plane(stands.yaw, stands.pitch, stands.roll, blades);
        for (copies, pose) in copies.iter_mut().zip(poses) {
            copies.push(ModelInstance::new(at, pose, u32::MAX, light, Overlay::NONE));
        }
    }
    for (model, copies) in models.into_iter().zip(&copies) {
        if !copies.is_empty() {
            // Refused right after a resource load, until the new models are asked for.
            let _ = draw.draw_model_instances(model, copies);
        }
    }
}

#[derive(Default)]
struct PapillonAircraft;

#[mod_api::horizon_mod]
impl Hooks for PapillonAircraft {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let engine = SettingSpec::toggle("engine", "papillon_aircraft.setting.engine", true)
            .tooltip("papillon_aircraft.setting.engine.tooltip");
        let _ = r.register_setting(engine);
        // Either choice opens it: settings have no buttons.
        let open = "papillon_aircraft.setting.discord.open";
        let discord =
            SettingSpec::choice("discord", "papillon_aircraft.setting.discord", [open; 2], 0)
                .tooltip("papillon_aircraft.setting.discord.tooltip");
        let _ = r.register_setting(discord);
        let _ = SMOKE.set(r.particle_key("minecraft:smoke"));
        let _ = BLAST.set(r.particle_key("minecraft:explosion"));

        // Refused, the game says why itself, and no plane can be placed.
        let _ = r
            .declare_general_entity(
                "biplane",
                GeneralEntityCategory::Misc,
                PARKED[0],
                PARKED[1],
                GeneralSavePolicy::Save,
                true,
                10,
                1,
                1,
                &[],
            )
            .and_then(|()| r.set_general_entity_pickable("biplane", true));

        let mut payloads = r.payload_handlers();
        // Optional: servers and clients without the mod are played as ever.
        let mut view = payloads.registrar("1").optional();
        let id = |name: &str| PayloadId(format!("{ID}:{name}"));
        let _ = BOARD.set(view.play_to_client_typed::<Board>(id("board"), |start, _| {
            let plane = u32::try_from(start.plane.0).map_err(|e| e.to_string())?;
            lock(&CLIENT).board(plane, start.yaw);
            Ok(())
        }));
        let _ = PARK.set(
            view.play_to_client_typed::<Parked>(id("parked"), |news, _| {
                let plane = u32::try_from(news.plane.0).map_err(|e| e.to_string())?;
                let mut client = lock(&CLIENT);
                client.own = client.own.filter(|own| own.plane != plane);
                let stands = Attitude {
                    yaw: news.yaw,
                    ..Attitude::default()
                };
                client.news(plane, Place::Parked([news.x, news.y, news.z]), stands);
                Ok(())
            }),
        );
        let _ = GONE.set(view.play_to_client_typed::<Gone>(id("gone"), |gone, _| {
            let plane = u32::try_from(gone.plane.0).map_err(|e| e.to_string())?;
            let mut client = lock(&CLIENT);
            client.own = client.own.filter(|own| own.plane != plane);
            // `show` fades its engine before it forgets it.
            if let Some(shown) = client.shown.get_mut(&plane) {
                (shown.place, shown.heard) = (Place::Flown(u32::MAX), 0);
            }
            Ok(())
        }));
        let _ = FLOWN.set(view.play_to_client_typed::<Flown>(id("flown"), |news, _| {
            let ids = (u32::try_from(news.plane.0), u32::try_from(news.pilot.0));
            let (Ok(plane), Ok(pilot)) = ids else {
                return Ok(());
            };
            let mut client = lock(&CLIENT);
            // Your own is ahead of what the server says of it.
            if client.own.is_none_or(|own| own.plane != plane) {
                let stands = Attitude {
                    yaw: news.yaw,
                    pitch: news.pitch,
                    roll: news.roll,
                    speed: news.speed,
                };
                client.news(plane, Place::Flown(pilot), stands);
            }
            Ok(())
        }));
        let _ = STEER.set(
            view.play_to_server_typed::<Steer>(id("steer"), |steer, cx| {
                let player = cx.player().map_err(|e| format!("{e:?}"))?.uuid();
                let stands = Attitude {
                    yaw: steer.yaw,
                    pitch: steer.pitch,
                    roll: steer.roll,
                    speed: steer.speed,
                };
                let mut server = lock(&SERVER);
                let sane = [stands.yaw, stands.pitch, stands.roll, stands.speed]
                    .iter()
                    .all(|v| v.abs() <= 360.0);
                if sane && server.flights.contains_key(&player) {
                    server.steers.insert(player, stands);
                }
                Ok(())
            }),
        );
        let _ = LEAVE.set(
            view.play_to_server_typed::<Leave>(id("leave"), |leave, cx| {
                let player = cx.player().map_err(|e| format!("{e:?}"))?.uuid();
                let mut server = lock(&SERVER);
                if server.flights.contains_key(&player) {
                    let damage = if leave.damage.is_nan() {
                        0.0
                    } else {
                        leave.damage
                    };
                    server.leaves.insert(player, damage.clamp(0.0, 20.0));
                }
                Ok(())
            }),
        );
    }

    fn standalone_models(&self, _: &RegistrationContext, event: &mut StandaloneModelsEvent<'_>) {
        event.models.extend(MODELS.map(String::from));
    }

    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        load_models(host);
    }

    fn client_resources_reloaded(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
        load_models(host);
    }

    fn render_level_stage(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        if event.stage == RenderLevelStage::AfterOpaqueBlocks {
            draw(host, event.view, event.draw);
        }
    }

    /// After the block's own use: a chest still opens with the plane in hand.
    fn use_item_on_block(&self, host: HostSide, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
        if event.phase != UsePhase::ItemAfterBlock || !event.click.stack.is_some_and(is_aircraft) {
            return Flow::Continue;
        }
        // The minecart it is made of stays off the rails.
        let placed = match host {
            HostSide::Server(host) => {
                let click = &event.click;
                set_down(host, click.player, click.hand, click.hit)
            }
            HostSide::Client(_) => true,
        };
        *event.cancellation_result = if placed {
            InteractionResult::Success
        } else {
            InteractionResult::Fail
        };
        Flow::Cancel
    }

    fn entity_interact(
        &self,
        host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.kind != KIND {
            return None;
        }
        if let HostSide::Server(host) = host {
            let plane = u32::try_from(event.entity)
                .ok()
                .and_then(|id| host.entity(id));
            if let (Some(player), Some(plane)) = (host.acting_player(), plane) {
                board(host, player, plane);
            }
        }
        Some(InteractionResult::Success)
    }

    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        if event.kind != KIND {
            return Flow::Continue;
        }
        let plane = u32::try_from(event.entity)
            .ok()
            .and_then(|id| host.entity(id));
        let flown = |id| {
            lock(&SERVER)
                .flights
                .values()
                .any(|flight| flight.plane == id)
        };
        if let Some(plane) = plane.filter(|plane| !flown(plane.id())) {
            let creative = host
                .acting_player()
                .and_then(|player| player.has_infinite_materials(host));
            break_down(host, plane, creative != Some(true));
        }
        Flow::Cancel
    }

    fn entity_join_level(
        &self,
        _: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        if event.kind == KIND {
            lock(&SERVER).planes.insert(event.entity);
        }
        Flow::Continue
    }

    fn entity_leave_level(&self, _: &mut dyn ServerHost, event: &mut EntityLeaveLevelEvent<'_>) {
        if event.kind == KIND {
            lock(&SERVER).planes.remove(&event.entity);
        }
    }

    /// The next world numbers its entities anew.
    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        *lock(&SERVER) = Server::NEW;
    }

    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            tick(host, event.level);
        }
    }

    fn player_logged_out(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        end(host, event.player, 0.0);
    }

    fn player_tick_pre(&self, host: HostSide, event: &mut PlayerTickPreEvent) {
        if let HostSide::Client(host) = host
            && host.local_player() == Some(event.player)
        {
            pilot(host, event.player);
        }
    }

    /// The keys fly the plane: the pilot neither walks nor jumps.
    fn movement_input(&self, _: &dyn ClientHost, event: &mut MovementInputEvent) {
        let mut client = lock(&CLIENT);
        let Some(own) = client.own.as_mut() else {
            return;
        };
        own.keys = Keys {
            faster: event.forward > 0.0,
            slower: event.forward < 0.0,
        };
        own.leave |= event.sneak;
        (event.forward, event.strafe) = (0.0, 0.0);
        (event.jump, event.sneak, event.sprint) = (false, false, false);
        (event.forward_key, event.backward_key) = (false, false);
        (event.left_key, event.right_key) = (false, false);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        show(host);
    }

    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        let mut client = lock(&CLIENT);
        // The models are the game's, not the world's.
        *client = Client {
            models: client.models,
            ..Client::NEW
        };
    }

    /// The pilot sits, hands on the stick.
    fn set_player_pose(&self, _: &dyn ClientHost, event: &mut SetPlayerPoseEvent<'_>) {
        use HumanoidPart::{LeftArm, LeftLeg, RightArm, RightLeg};
        let id = event.player.id;
        if !lock(&CLIENT)
            .shown
            .values()
            .any(|shown| shown.place == Place::Flown(id))
        {
            return;
        }
        for (part, x, y) in [
            (RightLeg, -1.4, 0.12),
            (LeftLeg, -1.4, -0.12),
            (RightArm, -0.9, -0.3),
            (LeftArm, -0.9, 0.3),
        ] {
            let mut pose = event.pose.get(part).unwrap_or(PartPose::ZERO);
            (pose.x_rot, pose.y_rot, pose.z_rot) = (x, y, 0.0);
            let _ = event.pose.set(part, pose);
        }
    }

    fn build_creative_mode_tab_contents(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BuildCreativeModeTabContentsEvent<'_>,
    ) {
        if event.tab == CREATIVE_TAB {
            event.items.extend(item(&*host));
        }
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut SettingChangedEvent<'_>) {
        if event.mod_id == ID && event.key == "discord" {
            host.open_url(DISCORD);
        }
    }
}

#[cfg(test)]
mod world_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// The item table is resolved once a run.
    pub(super) fn minecart() -> ItemKey {
        static KEY: OnceLock<ItemKey> = OnceLock::new();
        *KEY.get_or_init(|| {
            let mut host = testing::FakeHost::default();
            let id = Identifier::parse(ITEM).unwrap();
            host.registries.resolve_items([id.clone()]).unwrap();
            (&host as &dyn Host).item_key(&id).unwrap()
        })
    }

    #[test]
    fn the_recipe_makes_the_plane_and_a_plain_minecart_is_none() {
        let made = new_aircraft(minecart()).unwrap();
        assert!(is_aircraft(&made));
        assert!(!is_aircraft(&ItemStack::of(minecart())));
        let recipe = include_str!("../data/papillon_aircraft/recipe/biplane.json");
        assert!(recipe.contains(ITEM) && recipe.contains(r#""papillon_aircraft": {}"#));
    }

    #[test]
    fn a_client_keeps_flying_when_the_server_changes_the_plane() {
        let mut client = Client::NEW;
        client.board(5, 90.0);
        client.own.as_mut().unwrap().stands.speed = 1.0;
        client.news(5, Place::Flown(1), Attitude::default());
        client.board(6, 0.0);
        let own = client.own.unwrap();
        assert_eq!(
            (own.plane, own.stands.speed, own.stands.yaw),
            (6, 1.0, 90.0)
        );
        assert_eq!(client.shown.keys().copied().collect::<Vec<_>>(), [6]);
    }

    #[test]
    fn a_plane_drawn_between_two_ticks_turns_the_short_way() {
        let (a, b) = (
            Attitude {
                yaw: 170.0,
                ..Attitude::default()
            },
            Attitude {
                yaw: -170.0,
                ..Attitude::default()
            },
        );
        assert_eq!(a.towards(b, 0.5).yaw, 180.0);
    }
}
