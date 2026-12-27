//! Papillon Aircraft: planes, a gyrocopter and an airship to craft, park, fly and improve.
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
use rules::{Craft, Hint, Keys, Part, Parts, Plane, Spec};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

const ID: &str = "papillon_aircraft";
const DISCORD: &str = "https://discord.com/invite/K5HhUzF38W";
const ITEM: &str = "minecraft:minecart";
const CREATIVE_TAB: &str = "minecraft:tools_and_utilities";
const ENGINE: &str = "minecraft:entity.bee.loop";
const JET: &str = "minecraft:item.elytra.flying";
/// Its box when parked, and in flight, where it must fit wherever the pilot does.
const PARKED: [f64; 2] = [2.5, 1.5];
const FLYING: [f64; 2] = [0.5, 0.5];
/// A pilot who gets farther than this in a tick was teleported: the flight is over.
const LOST: f64 = 16.0;
/// A plane this far behind its pilot is stuck on something they got past.
const STUCK: f64 = 2.0;
/// How far away players see it fly.
const SEEN: f64 = 160.0;
/// Ticks out of the water a seaplane still counts as on it.
const AFLOAT: u32 = 6;
/// Ticks without news of a plane after which a client forgets it.
const SILENCE: u64 = 100;
/// A resting plane is told of this often.
const REST: u64 = 20;
/// The parts a plane in the world has, which the world saves with it.
static FITTED: AttachmentType<Parts> = AttachmentType {
    namespace: ID,
    name: "parts",
    default: Parts::default,
    codec: Some(AttachmentCodec {
        encode: |parts| Ok([("parts".into(), Tag::Int(parts.0.into()))].into()),
        decode: |data| match data.get(&"parts".into()) {
            Some(Tag::Int(bits)) => u8::try_from(*bits)
                .map(Parts)
                .map_err(|_| AttachmentError::Decode),
            _ => Err(AttachmentError::Decode),
        },
    }),
    copy_on_death: false,
    sync: false,
};

/// The entity `craft` is when parked.
fn kind(craft: Craft) -> String {
    format!("{ID}:{}", craft.name())
}

fn craft_of(kind: &str) -> Option<Craft> {
    Craft::named(kind.strip_prefix(ID)?.strip_prefix(':')?)
}

/// Each craft's body, then what turns on it.
fn models() -> impl Iterator<Item = String> {
    let names =
        |craft: Craft| ["", "_turns"].map(|end| format!("{ID}:block/{}{end}", craft.name()));
    Craft::ALL.into_iter().flat_map(names)
}

/// Server to client: you are flying `plane`.
#[derive(PayloadCodec)]
struct Board {
    plane: VarInt,
    craft: VarInt,
    parts: VarInt,
    yaw: f32,
}
/// Server to client: `plane` stands there, without a pilot.
#[derive(PayloadCodec)]
struct Parked {
    plane: VarInt,
    craft: VarInt,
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
    craft: VarInt,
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
static FLAME: OnceLock<ParticleKey> = OnceLock::new();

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
    craft: Craft,
    parts: Parts,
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
    craft: Craft,
    stands: Plane,
    /// Where the player was when the last move was asked for.
    from: Option<[f64; 3]>,
    keys: Keys,
    leave: bool,
    /// Ticks since it was last in the water.
    dry: u32,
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
    craft: Craft,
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
    /// Two a craft, as `models` names them.
    models: Option<Vec<ModelRef>>,
    /// The view the pilot had before the flight.
    view: Option<CameraType>,
}

impl Client {
    const NEW: Self = Self {
        ticks: 0,
        own: None,
        shown: BTreeMap::new(),
        models: None,
        view: None,
    };

    /// Sits this player in `plane`; in flight, it goes on in it.
    fn board(&mut self, plane: u32, craft: Craft, parts: Parts, yaw: f32) {
        if let Some(own) = &mut self.own {
            if let Some(shown) = self.shown.remove(&own.plane) {
                self.shown.insert(plane, shown);
            }
            own.plane = plane;
            return;
        }
        self.own = Some(Own {
            plane,
            craft,
            stands: Plane::facing(yaw, Spec::of(craft, parts)),
            from: None,
            keys: Keys::default(),
            leave: false,
            dry: u32::MAX,
        });
    }

    fn news(&mut self, plane: u32, craft: Craft, place: Place, stands: Attitude) {
        let heard = self.ticks;
        let shown = self.shown.entry(plane).or_insert(Shown {
            craft,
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

    /// The aircraft player `id` flies.
    fn flown_by(&self, id: u32) -> Option<&Shown> {
        self.shown
            .values()
            .find(|shown| shown.place == Place::Flown(id))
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

/// What an item of this mod is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Made {
    Aircraft(Craft, Parts),
    Part(Part),
}

fn made(stack: &ItemStack) -> Option<Made> {
    let Some(Tag::Compound(data)) = stack.get(&CUSTOM_DATA) else {
        return None;
    };
    let Tag::Compound(own) = data.get(&ID.into())? else {
        return None;
    };
    let text = |key: &str| match own.get(&key.into()) {
        Some(Tag::String(text)) => text.to_string().ok(),
        _ => None,
    };
    if let Some(part) = text("part") {
        return Part::named(&part).map(Made::Part);
    }
    let craft = match text("craft") {
        Some(name) => Craft::named(&name)?,
        None => Craft::Biplane,
    };
    let parts = text("parts").unwrap_or_default();
    let parts = parts.split(' ').filter_map(Part::named);
    Some(Made::Aircraft(
        craft,
        parts.fold(Parts::default(), Parts::with),
    ))
}

/// The language key of what is called `name`.
fn key(name: &str) -> String {
    if name == Craft::Biplane.name() {
        return format!("{ID}.item");
    }
    format!("{ID}.item.{name}")
}

fn stack_of(item: ItemKey, what: Made) -> Option<ItemStack> {
    let mut stack = ItemStack::of(item);
    let (name, parts) = match what {
        Made::Aircraft(craft, parts) => (craft.name(), parts),
        Made::Part(part) => (part.name(), Parts::default()),
    };
    let line = |key: String, color: Option<&str>| {
        let mut line = vec![("translate", string(&key)), ("italic", Tag::Byte(0))];
        line.extend(color.map(|color| ("color", string(color))));
        Tag::compound(line)
    };
    let fitted: Vec<_> = parts.iter().map(Part::name).collect();
    let (own, lore) = match what {
        Made::Aircraft(craft, _) => (
            Tag::compound([
                ("craft", string(craft.name())),
                ("parts", string(&fitted.join(" "))),
            ]),
            fitted
                .iter()
                .map(|part| line(key(part), Some("aqua")))
                .collect(),
        ),
        Made::Part(part) => (
            Tag::compound([("part", string(part.name()))]),
            vec![line(format!("{ID}.does.{}", part.name()), Some("gray"))],
        ),
    };
    for (component, value) in [
        (CUSTOM_DATA, Tag::compound([(ID, own)])),
        (Raw("minecraft:item_model"), string(&format!("{ID}:{name}"))),
        (Raw("minecraft:custom_name"), line(key(name), None)),
        (Raw("minecraft:lore"), Tag::List(lore)),
    ] {
        stack.set(&component, value).ok()?;
    }
    Some(stack)
}

fn item(host: &dyn Host, what: Made) -> Option<ItemStack> {
    let id = Identifier::parse(ITEM).ok()?;
    stack_of(host.item_key(&id)?, what)
}

/// What the parked or flying `plane` is.
fn aircraft(host: &mut dyn ServerHost, plane: EntityRef) -> Option<(Craft, Parts)> {
    let craft = craft_of(&plane.kind(host)?.id(host))?;
    let parts = FITTED.get_existing(host, Holder::Entity(plane.id()));
    Some((craft, parts.ok().flatten().unwrap_or_default()))
}

/// A new one in the world.
fn build(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    yaw: f32,
    (craft, parts): (Craft, Parts),
) -> Option<EntityRef> {
    let mut spawn = EntitySpawn::new(SpawnBody::General);
    spawn.rotation = Some([yaw, 0.0]);
    let plane = level.spawn_entity(host, &kind(craft), at, &spawn)?;
    if parts != Parts::default() {
        let _ = FITTED.set(host, Holder::Entity(plane.id()), parts);
    }
    Some(plane)
}

/// Fits the part in the player's hand to a parked plane.
fn fit(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, plane: EntityRef, part: Part) {
    let Some((craft, parts)) = aircraft(host, plane) else {
        return;
    };
    let new = !parts.has(part);
    if new && let Err(error) = FITTED.set(host, Holder::Entity(plane.id()), parts.with(part)) {
        log::warn!("could not fit {}: {error:?}", part.name());
        return;
    }
    let name = |name: &str| Text::translate(key(name), vec![]);
    let message = if new {
        "papillon_aircraft.message.fitted"
    } else {
        "papillon_aircraft.message.fitted_already"
    };
    let names = vec![name(part.name()), name(craft.name())];
    let _ = player.action_bar(host, Text::translate(message, names));
    if !new {
        return;
    }
    if player.has_infinite_materials(host) != Some(true)
        && let Some(living) = host.living(player.entity())
    {
        // One at a time: the item doesn't stack.
        let _ = living.set_hand_item(host, hand, None);
    }
    if let (Some(level), Some(at)) = (plane.level(host), plane.position(host)) {
        let sound = "minecraft:block.smithing_table.use";
        let _ = level.play_sound(host, sound, at, SoundSource::Neutral, 1.0, 1.1);
    }
}

/// The craft a server named by its number.
fn sent(craft: VarInt) -> Result<Craft, String> {
    let known = usize::try_from(craft.0)
        .ok()
        .and_then(|i| Craft::ALL.get(i));
    known
        .copied()
        .ok_or_else(|| format!("no craft {}", craft.0))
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
fn set_down(
    host: &mut dyn ServerHost,
    player: u128,
    hand: Hand,
    hit: BlockHit,
    what: (Craft, Parts),
) -> bool {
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
    if build(host, level, [x, y, z], yaw, what).is_none() {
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
    let Some((craft, parts)) = aircraft(host, plane) else {
        return;
    };
    let yaw = plane.rotation(host).map_or(0.0, |turn| turn[0]);
    let start = Board {
        plane: wire(plane.id()),
        craft: VarInt(craft as i32),
        parts: VarInt(parts.0.into()),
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
    let keys = [
        "key.forward",
        "key.back",
        "key.left",
        "key.right",
        "key.jump",
        "key.sneak",
    ];
    let controls = if craft.hovers() {
        "papillon_aircraft.message.controls.hover"
    } else {
        "papillon_aircraft.message.controls"
    };
    let controls = Text::translate(controls, keys.map(key).to_vec());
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
        craft,
        parts,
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
    let Some((craft, _)) = aircraft(host, plane) else {
        return;
    };
    let yaw = plane.rotation(host).map_or(0.0, |turn| turn[0]);
    let [x, y, z] = at;
    let news = Parked {
        plane: wire(plane.id()),
        craft: VarInt(craft as i32),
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
        let what = aircraft(host, plane).map(|(craft, parts)| Made::Aircraft(craft, parts));
        let Some(stack) = what.and_then(|what| item(&*host, what)) else {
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
    flight: Flight,
    at: [f64; 3],
) -> EntityRef {
    if plane
        .position(host)
        .is_some_and(|there| far(at, there) < STUCK)
    {
        return plane;
    }
    let what = (flight.craft, flight.parts);
    let Some(fresh) = build(host, flight.level, at, flight.stands.yaw, what) else {
        return plane;
    };
    let _ = fresh.set_pickable(host, false);
    let _ = fresh.set_dimensions(host, FLYING[0], FLYING[1]);
    let start = Board {
        plane: wire(fresh.id()),
        craft: VarInt(flight.craft as i32),
        parts: VarInt(flight.parts.0.into()),
        yaw: flight.stands.yaw,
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
    let plane = catch_up(host, player, plane, flight, at);
    let _ = plane.set_rotation(host, stands.yaw, stands.pitch);
    let _ = me.set_fall_distance(host, 0.0);
    if let Some(flight) = lock(&SERVER).flights.get_mut(&uuid) {
        (flight.plane, flight.stands, flight.at) = (plane.id(), stands, at);
    }
    let news = Flown {
        plane: wire(plane.id()),
        craft: VarInt(flight.craft as i32),
        pilot: wire(me.id()),
        yaw: stands.yaw,
        pitch: stands.pitch,
        roll: stands.roll,
        speed: stands.speed,
    };
    for other in near(host, flight.level, at) {
        let _ = FLOWN.get().map(|token| token.send(host, other, &news));
    }
    // A jet burns behind, all others smoke in front.
    let (trail, ahead, every) = match flight.craft {
        Craft::Jet => (FLAME.get(), -3.2, 1),
        Craft::Airship => (SMOKE.get(), -2.2, 6),
        _ => (SMOKE.get(), 1.8, 3),
    };
    if ticks.is_multiple_of(every)
        && stands.speed > 0.1
        && let Some(trail) = trail
    {
        let nose = rules::heading(stands.yaw, stands.pitch);
        let from = [0, 1, 2].map(|i| at[i] + nose[i] * ahead + [0.0, 0.7, 0.0][i]);
        let options = ParticleOptions::simple(*trail);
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
/// How far under the pilot the ground is, when it holds the plane up.
fn gap(host: &dyn Host, me: EntityRef, [x, y, z]: [f64; 3]) -> Option<f64> {
    let under = [x - 0.3, y - 0.06, z - 0.3, x + 0.3, y, z + 0.3];
    let boxes = me.level(host)?.collision_boxes(host, under)?;
    let tops = boxes.iter().map(|block| block[4]);
    tops.map(|top| (y - top).max(0.0)).min_by(f64::total_cmp)
}

fn pilot(host: &mut dyn ClientHost, player: PlayerRef) {
    let Some(mut own) = lock(&CLIENT).own else {
        return;
    };
    let me = player.entity();
    let (Some(at), Some(look)) = (me.position(host), me.rotation(host)) else {
        return;
    };
    let in_water = me.is_in_water(host) == Some(true);
    let floats = own.craft == Craft::Seaplane;
    own.dry = if in_water {
        0
    } else {
        own.dry.saturating_add(1)
    };
    // The water holds up a seaplane as the ground does, a little above and below its floats.
    let afloat = floats && own.dry < AFLOAT;
    let on_ground = me.on_ground(host) == Some(true);
    let under = gap(&*host, me, at);
    let mut plane = own.stands;
    let mut damage = 0.0;
    // Only against something: where chunks aren't loaded yet the game holds the player still.
    if let Some(from) = own.from
        && (on_ground || under.is_some() || me.horizontal_collision(host) == Some(true))
    {
        damage = plane.hit([0, 1, 2].map(|i| at[i] - from[i]));
    }
    let wet = in_water && !floats || me.is_in_lava(host) == Some(true);
    let leave = if own.craft.hovers() {
        // The same key goes down in the air.
        own.leave && plane.grounded()
    } else {
        own.leave
    };
    own.leave = false;
    if leave || damage > 0.0 || wet || me.is_alive(host) != Some(true) {
        // Off the plane, it keeps its way for a moment, but not enough to be hurt by it.
        host.set_local_player_velocity([0.0; 3]);
        let _ = LEAVE.get().map(|token| token.send(host, &Leave { damage }));
        lock(&CLIENT).own = None;
        return;
    }
    let mut step = plane.fly(own.keys, look, on_ground || afloat || under.is_some());
    if afloat && step[1] < 0.0 {
        step[1] = if in_water { 0.05 } else { -0.03 };
    }
    // Someone pushed onto the ground walks, to the game, and the view bobs: the plane slides on it.
    if under.is_some_and(|gap| gap < 0.001) && step[1] < 0.0 {
        step[1] = 0.0;
        // Only who stands on the ground climbs a slab.
        host.set_local_player_on_ground(true);
    }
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
    client.news(own.plane, own.craft, Place::Flown(me.id()), stands);
}

/// One client tick of every plane near: how it stands, its propeller and its engine.
fn show(host: &mut dyn ClientHost) {
    let engine = host.setting_bool("engine").unwrap_or(true);
    let mut client = lock(&CLIENT);
    client.ticks += 1;
    let ticks = client.ticks;
    // From inside it there is little to see of a plane.
    if client.own.is_none() {
        // Unless the pilot chose another one since.
        if let Some(view) = client.view.take()
            && host.camera_type() == CameraType::ThirdPersonBack
        {
            host.set_camera_type(view);
        }
    } else if client.view.is_none() {
        let view = host.camera_type();
        client.view = Some(view);
        if view.is_first_person() && host.setting_bool("behind").unwrap_or(true) {
            host.set_camera_type(CameraType::ThirdPersonBack);
        }
    }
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
    let (engine, low) = match shown.craft {
        Craft::Jet => (JET, 0.8),
        Craft::Airship => (ENGINE, 0.5),
        _ => (ENGINE, 0.6),
    };
    let pitch = low + shown.next.speed.clamp(0.0, 1.6) * 0.45;
    let playing = shown
        .sound
        .is_some_and(|sound| sound.set_pitch(host, pitch) && sound.set_position(host, at));
    if !playing {
        let sound = SoundPlay::at(engine, SoundSource::Neutral, at)
            .with_volume(1.5)
            .with_pitch(pitch)
            .looping(0);
        shown.sound = host.play_local_sound(&sound, 0);
    }
}

/// The packs' models, asked for once a load.
fn load_models(host: &dyn ClientHost) {
    let model = |name: String| {
        let id = Identifier::parse(&name).ok()?;
        host.render_assets().model(&id).ok()
    };
    lock(&CLIENT).models = models().map(model).collect();
}

fn draw(host: &dyn ClientHost, view: &WorldRenderView, draw: &mut dyn WorldDrawContext) {
    let client = lock(&CLIENT);
    let level = host.local_player().and_then(|player| player.level(host));
    let (Some(models), Some(level)) = (&client.models, level) else {
        return;
    };
    let partial = view.partial_tick;
    let mut copies = vec![Vec::new(); models.len()];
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
        let poses = pose::plane(shown.craft, stands.yaw, stands.pitch, stands.roll, blades);
        let own = &mut copies[shown.craft as usize * 2..];
        for (copies, pose) in own.iter_mut().zip(poses) {
            copies.push(ModelInstance::new(at, pose, u32::MAX, light, Overlay::NONE));
        }
    }
    for (model, copies) in models.iter().copied().zip(&copies) {
        if !copies.is_empty() {
            // Refused right after a resource load, until the new models are asked for.
            let _ = draw.draw_model_instances(model, copies);
        }
    }
}

/// Speed, throttle and height at the right of the hotbar, and what to do next above them.
fn dials(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    let Some(own) = lock(&CLIENT).own else {
        return;
    };
    let height = host
        .local_player()
        .and_then(|me| me.entity().position(host))
        .map_or(0.0, |at| at[1]);
    let text = |key: &str, arguments| {
        let text = Text::translate(format!("{ID}.hud.{key}"), arguments);
        host.text_string(&text).unwrap_or_default()
    };
    let plane = &own.stands;
    // Blocks a tick are 20 metres a second.
    let speed = (plane.speed * 72.0).round() as i64;
    let lines = [
        text("speed", vec![Text::literal(speed.to_string())]),
        text(
            "height",
            vec![Text::literal((height.round() as i64).to_string())],
        ),
    ];
    let [width, tall] = draw.size();
    let wide = lines
        .iter()
        .map(|line| draw.text_width(line))
        .fold(60.0, f32::max);
    let (x, y) = (width - wide - 14.0, tall - 44.0);
    draw.fill([x - 5.0, y - 5.0, wide + 14.0, 40.0], 0x9014_0F22);
    draw.fill([x - 5.0, y - 5.0, 2.0, 40.0], 0xFF3F_8CFF);
    for (i, line) in lines.iter().enumerate() {
        draw.text(line, [x, y + 11.0 * i as f32], 0xFFFF_FFFF, true);
    }
    draw.fill([x, y + 24.0, wide, 5.0], 0xFF26_2C44);
    let full = (plane.throttle as f32 * wide).round();
    draw.fill([x, y + 24.0, full, 5.0], 0xFF54_A0F4);
    let Some(hint) = plane.hint() else {
        return;
    };
    let press = |name: &str| vec![Text::new(text::TextContent::Keybind(name.into()))];
    let (line, color) = match hint {
        Hint::Throttle => (text("throttle", press("key.forward")), 0xFFFF_FFFF),
        Hint::Faster => (text("faster", vec![]), 0xFFFF_D23F),
        Hint::TakeOff => (text("take_off", press("key.jump")), 0xFF6B_F28A),
        Hint::Lift => (text("lift", press("key.jump")), 0xFF6B_F28A),
        Hint::Stall => (text("stall", vec![]), 0xFFFF_5C5C),
    };
    let at = [
        ((width - draw.text_width(&line)) / 2.0).floor(),
        tall - 72.0,
    ];
    draw.text(&line, at, color, true);
}

#[derive(Default)]
struct PapillonAircraft;

#[mod_api::horizon_mod]
impl Hooks for PapillonAircraft {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let engine = SettingSpec::toggle("engine", "papillon_aircraft.setting.engine", true)
            .tooltip("papillon_aircraft.setting.engine.tooltip");
        let _ = r.register_setting(engine);
        for key in ["behind", "dials"] {
            let name = format!("{ID}.setting.{key}");
            let setting = SettingSpec::toggle(key, &name, true).tooltip(format!("{name}.tooltip"));
            let _ = r.register_setting(setting);
        }
        // Either choice opens it: settings have no buttons.
        let open = "papillon_aircraft.setting.discord.open";
        let discord =
            SettingSpec::choice("discord", "papillon_aircraft.setting.discord", [open; 2], 0)
                .tooltip("papillon_aircraft.setting.discord.tooltip");
        let _ = r.register_setting(discord);
        let _ = SMOKE.set(r.particle_key("minecraft:smoke"));
        let _ = FLAME.set(r.particle_key("minecraft:flame"));
        let _ = BLAST.set(r.particle_key("minecraft:explosion"));

        // Refused, the game says why itself, and no plane can be placed.
        for craft in Craft::ALL {
            let _ = r
                .declare_general_entity(
                    craft.name(),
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
                .and_then(|()| r.set_general_entity_pickable(craft.name(), true));
        }

        let mut payloads = r.payload_handlers();
        // Optional: servers and clients without the mod are played as ever.
        let mut view = payloads.registrar("2").optional();
        let id = |name: &str| PayloadId(format!("{ID}:{name}"));
        let _ = BOARD.set(view.play_to_client_typed::<Board>(id("board"), |start, _| {
            let plane = u32::try_from(start.plane.0).map_err(|e| e.to_string())?;
            let parts = Parts(u8::try_from(start.parts.0).map_err(|e| e.to_string())?);
            lock(&CLIENT).board(plane, sent(start.craft)?, parts, start.yaw);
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
                client.news(
                    plane,
                    sent(news.craft)?,
                    Place::Parked([news.x, news.y, news.z]),
                    stands,
                );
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
                client.news(plane, sent(news.craft)?, Place::Flown(pilot), stands);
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
        event.models.extend(models());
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
        let what = event.click.stack.and_then(made);
        let (UsePhase::ItemAfterBlock, Some(what)) = (event.phase, what) else {
            return Flow::Continue;
        };
        // The minecart it is made of stays off the rails.
        let placed = match (host, what) {
            (HostSide::Server(host), Made::Aircraft(craft, parts)) => {
                let click = &event.click;
                set_down(host, click.player, click.hand, click.hit, (craft, parts))
            }
            (HostSide::Client(_), Made::Aircraft(..)) => true,
            // A part goes on a plane.
            (_, Made::Part(_)) => false,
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
        craft_of(event.kind)?;
        if let HostSide::Server(host) = host {
            let plane = u32::try_from(event.entity)
                .ok()
                .and_then(|id| host.entity(id));
            if let (Some(player), Some(plane)) = (host.acting_player(), plane) {
                match event.stack.and_then(made) {
                    Some(Made::Part(part)) => fit(host, player, event.hand, plane, part),
                    _ => board(host, player, plane),
                }
            }
        }
        Some(InteractionResult::Success)
    }

    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        if craft_of(event.kind).is_none() {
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
        if craft_of(event.kind).is_some() {
            lock(&SERVER).planes.insert(event.entity);
        }
        Flow::Continue
    }

    fn entity_leave_level(&self, _: &mut dyn ServerHost, event: &mut EntityLeaveLevelEvent<'_>) {
        if craft_of(event.kind).is_some() {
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
            // The game's strafe is positive to the left.
            left: event.strafe > 0.0,
            right: event.strafe < 0.0,
            up: event.jump,
            down: event.sneak,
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
            models: client.models.take(),
            ..Client::NEW
        };
    }

    /// Whose feet are on the pedals takes no steps.
    fn entity_footstep(&self, _: &dyn ClientHost, event: &mut EntityFootstepEvent<'_>) -> Flow {
        if lock(&CLIENT).flown_by(event.entity).is_some() {
            return Flow::Cancel;
        }
        Flow::Continue
    }

    /// Far enough behind to see the whole aircraft.
    fn camera_distance(&self, _: &dyn ClientHost, event: &mut CameraDistanceEvent<'_>) {
        if let Some(own) = lock(&CLIENT).own {
            event.distance *= match own.craft {
                Craft::Airship => 4.0,
                Craft::Gyrocopter => 2.6,
                _ => 2.2,
            };
        }
    }

    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        if host.on(ID) && host.setting_bool("dials").unwrap_or(true) {
            dials(host, &mut *event.draw);
        }
    }

    /// The pilot sits, hands on the stick, and leans and turns with the plane.
    fn set_player_pose(&self, _: &dyn ClientHost, event: &mut SetPlayerPoseEvent<'_>) {
        use HumanoidPart::{Head, LeftArm, LeftLeg, RightArm, RightLeg};
        let player = event.player;
        let stands = {
            let client = lock(&CLIENT);
            let Some(shown) = client.flown_by(player.id) else {
                return;
            };
            shown.was.towards(shown.now, player.partial)
        };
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
        // The game turned the body its own way; the head still looks where the pilot does.
        let turned = rules::turn(player.body_yaw, stands.yaw).to_radians();
        let mut root = PartPose::ZERO;
        root.y_rot = turned;
        (root.x_rot, root.z_rot) = (stands.pitch.to_radians(), stands.roll.to_radians());
        let _ = event.pose.set_root(root);
        let mut head = event.pose.get(Head).unwrap_or(PartPose::ZERO);
        head.y_rot -= turned;
        let _ = event.pose.set(Head, head);
    }

    fn build_creative_mode_tab_contents(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BuildCreativeModeTabContentsEvent<'_>,
    ) {
        if event.tab == CREATIVE_TAB {
            let crafts = Craft::ALL.map(|craft| Made::Aircraft(craft, Parts::default()));
            let all = crafts.into_iter().chain(Part::ALL.map(Made::Part));
            event
                .items
                .extend(all.filter_map(|what| item(&*host, what)));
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
    fn an_item_keeps_what_it_is_and_a_plain_minecart_is_nothing() {
        let fitted = Parts::default().with(Part::Engine).with(Part::Gear);
        for craft in Craft::ALL {
            for parts in [Parts::default(), fitted] {
                let what = Made::Aircraft(craft, parts);
                assert_eq!(made(&stack_of(minecart(), what).unwrap()), Some(what));
            }
        }
        for part in Part::ALL.map(Made::Part) {
            assert_eq!(made(&stack_of(minecart(), part).unwrap()), Some(part));
        }
        assert_eq!(made(&ItemStack::of(minecart())), None);
        // The biplanes of 1.0.0, in worlds and in chests, say no more than this.
        let mut old = ItemStack::of(minecart());
        let own = Tag::compound([(ID, Tag::Compound(Compound::new()))]);
        old.set(&CUSTOM_DATA, own).unwrap();
        assert_eq!(
            made(&old),
            Some(Made::Aircraft(Craft::Biplane, Parts::default()))
        );
        assert_eq!(craft_of("papillon_aircraft:biplane"), Some(Craft::Biplane));
        assert_eq!(craft_of("minecraft:minecart"), None);
    }

    /// Whatever has a name in the code has its files, and its texts in both languages.
    #[test]
    fn every_craft_and_part_has_its_files_and_texts() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let read = |path: String| std::fs::read_to_string(root.join(&path)).expect(&path);
        let names: Vec<_> = Craft::ALL
            .map(Craft::name)
            .into_iter()
            .chain(Part::ALL.map(Part::name))
            .collect();
        for name in &names {
            let recipe = read(format!("data/{ID}/recipe/{name}.json"));
            assert!(recipe.contains(&format!("{:?}", key(name))), "{name}");
            read(format!("assets/{ID}/items/{name}.json"));
        }
        for model in models() {
            let path = model.split_once(':').unwrap().1;
            read(format!("assets/{ID}/models/{path}.json"));
        }
        let texts = ["en_us", "fr_fr"].map(|lang| read(format!("assets/{ID}/lang/{lang}.json")));
        let does = Part::ALL.map(|part| format!("{ID}.does.{}", part.name()));
        let hud = [
            "speed", "height", "throttle", "faster", "take_off", "lift", "stall",
        ];
        let hud = hud.map(|key| format!("{ID}.hud.{key}"));
        for key in names.iter().map(|name| key(name)).chain(does).chain(hud) {
            assert!(
                texts.iter().all(|text| text.contains(&format!("{key:?}:"))),
                "{key}"
            );
        }
    }

    #[test]
    fn a_client_keeps_flying_when_the_server_changes_the_plane() {
        let mut client = Client::NEW;
        client.board(5, Craft::Racer, Parts::default(), 90.0);
        client.own.as_mut().unwrap().stands.speed = 1.0;
        client.news(5, Craft::Racer, Place::Flown(1), Attitude::default());
        client.board(6, Craft::Racer, Parts::default(), 0.0);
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
