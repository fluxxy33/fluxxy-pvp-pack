//! Papillon Compass: a compass that finds the nearest biome or structure of your choice.
//!
//! The item is a vanilla compass carrying this mod's marker and its own model, so the mod registers
//! nothing and a client that has it still joins servers that don't. The server does the finding,
//! a little each tick, and writes the place in the stack's lodestone tracker, which is what makes
//! the needle point, survive a restart and work in item frames.
mod rules;
mod screen;

use mod_api::*;
use rules::{Kind, Place, Search};
use screen::{Choice, Row, Screen};
use std::collections::{BTreeMap, VecDeque};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

const ID: &str = "papillon_compass";
/// The recipe's model and this mod's key in the stack's custom data.
const MODEL: &str = "papillon_compass:papillon_compass";
const BIOMES: &str = "minecraft:worldgen/biome";
const STRUCTURES: &str = "minecraft:worldgen/structure";
const CREATIVE_TAB: &str = "minecraft:tools_and_utilities";
/// Steps a tick at most, over every player's list and search; the tick's own time stops them sooner.
/// The game shuts off a mod whose hook runs past 100 ms, and a step takes a few at most.
const STEPS: u32 = 16;
const BIOME_COST: u32 = 2;
/// Ticks between two lists sent to one player.
const LIST_PAUSE: u64 = 5;
/// The most places of a kind a list holds.
const MOST_PLACES: usize = 4_096;

/// Server to client: the places this dimension has. The client opens the screen on it.
#[derive(PayloadCodec)]
struct Places {
    biomes: Vec<String>,
    structures: Vec<String>,
    has_target: bool,
}

/// Client to server: look for `id` ([`Kind::code`]), or forget the target (kind 0).
#[derive(PayloadCodec)]
struct Order {
    kind: VarInt,
    id: String,
}

static PLACES: OnceLock<ToClient<Places>> = OnceLock::new();
static ORDER: OnceLock<ToServer<Order>> = OnceLock::new();

/// A player's work under way, a step at a time.
enum Job {
    /// The list for the screen: structures still to check against the dimension's biomes.
    List {
        dimension: String,
        places: Places,
        unchecked: Vec<String>,
    },
    Clear,
    Find(Kind, String),
    /// The structure's placement grids, from the structure sets still to read.
    Grids {
        looking: Looking,
        spacings: Vec<i32>,
        unread: Vec<Identifier>,
    },
    Look(Looking),
}

struct Looking {
    kind: Kind,
    id: String,
    dimension: String,
    origin: [i32; 3],
    search: Search,
}

/// A player's list and their search run side by side; a new one of either replaces the old.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Lane {
    List,
    Search,
}

#[derive(Default)]
struct Server {
    jobs: BTreeMap<(u128, Lane), Job>,
    /// The tick each player last asked for a list.
    listed: BTreeMap<u128, u64>,
    ticks: u64,
}

#[derive(Default)]
struct Client {
    /// A list that came in, for the next tick to open the screen on.
    arrived: Option<Places>,
    screen: Option<Screen>,
    /// What the player chose, for the next tick to send.
    choice: Option<Choice>,
}

static SERVER: Mutex<Server> = Mutex::new(Server {
    jobs: BTreeMap::new(),
    listed: BTreeMap::new(),
    ticks: 0,
});
static CLIENT: Mutex<Client> = Mutex::new(Client {
    arrived: None,
    screen: None,
    choice: None,
});

/// Never held across a call that could come back into the mod.
fn lock<T>(state: &'static Mutex<T>) -> MutexGuard<'static, T> {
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
const LODESTONE: Raw = Raw("minecraft:lodestone_tracker");

fn compound<const N: usize>(entries: [(&str, Tag); N]) -> Tag {
    Tag::compound(entries)
}

fn string(value: &str) -> Tag {
    Tag::String(value.into())
}

fn field<'a>(data: &'a Compound, key: &str) -> Option<&'a Tag> {
    data.get(&key.into())
}

/// This mod's data in the stack: `Some` for a Papillon Compass, empty until it has a target.
fn compass_data(stack: &ItemStack) -> Option<Compound> {
    let Tag::Compound(data) = stack.get(&CUSTOM_DATA)? else {
        return None;
    };
    match field(&data, ID)? {
        Tag::Compound(own) => Some(own.clone()),
        _ => None,
    }
}

/// Where a compass points.
#[derive(Clone, Debug, PartialEq)]
struct Target {
    kind: Kind,
    place: Place,
    dimension: String,
}

fn target(stack: &ItemStack) -> Option<Target> {
    let own = compass_data(stack)?;
    let text = |key| match field(&own, key) {
        Some(Tag::String(s)) => Some(s.to_string_lossy()),
        _ => None,
    };
    let int = |key| match field(&own, key) {
        Some(Tag::Int(v)) => Some(*v),
        _ => None,
    };
    Some(Target {
        kind: Kind::from_code(int("kind")?)?,
        place: Place {
            id: text("id")?,
            pos: [int("x")?, int("y")?, int("z")?],
        },
        dimension: text("dimension")?,
    })
}

/// Points `stack` at `target`, or nowhere.
fn point(stack: &mut ItemStack, target: Option<&Target>) -> Result<(), StackError> {
    let mut data = match stack.get(&CUSTOM_DATA) {
        Some(Tag::Compound(data)) => data,
        _ => Compound::new(),
    };
    let own = target.map_or_else(
        || compound([]),
        |t| {
            compound([
                ("kind", Tag::Int(t.kind.code())),
                ("id", string(&t.place.id)),
                ("x", Tag::Int(t.place.pos[0])),
                ("y", Tag::Int(t.place.pos[1])),
                ("z", Tag::Int(t.place.pos[2])),
                ("dimension", string(&t.dimension)),
            ])
        },
    );
    data.insert(ID.into(), own);
    stack.set(&CUSTOM_DATA, Tag::Compound(data))?;
    match target {
        // Untracked: the game keeps it though no lodestone is there.
        Some(t) => stack.set(
            &LODESTONE,
            compound([
                (
                    "target",
                    compound([
                        ("dimension", string(&t.dimension)),
                        ("pos", Tag::IntArray(t.place.pos.to_vec())),
                    ]),
                ),
                ("tracked", Tag::Byte(0)),
            ]),
        ),
        None => {
            stack.remove(&LODESTONE);
            Ok(())
        }
    }
}

/// The compass as the recipe makes it, for the creative tab.
fn new_compass(item: ItemKey) -> Option<ItemStack> {
    let mut stack = ItemStack::of(item);
    point(&mut stack, None).ok()?;
    stack
        .set(&Raw("minecraft:item_model"), string(MODEL))
        .ok()?;
    stack
        .set(&Raw("minecraft:enchantment_glint_override"), Tag::Byte(0))
        .ok()?;
    let name = compound([
        ("translate", string("papillon_compass.item")),
        ("fallback", string("Papillon Compass")),
        ("italic", Tag::Byte(0)),
    ]);
    stack.set(&Raw("minecraft:custom_name"), name).ok()?;
    Some(stack)
}

/// A place's name in the reader's language, its id made readable where no language names it.
fn name(kind: Kind, id: &str) -> Text {
    Text::translate_with_fallback(rules::name_key(kind, id), rules::pretty(id), vec![])
}

fn message(key: &str, arguments: Vec<Text>) -> Text {
    Text::translate(format!("papillon_compass.message.{key}"), arguments)
}

fn block(at: f64) -> i32 {
    at.floor() as i32
}

/// The hand with a Papillon Compass, the main one first, and the stack.
fn held(host: &dyn Host, living: LivingRef) -> Option<(Hand, ItemStack)> {
    [Hand::Main, Hand::Off].into_iter().find_map(|hand| {
        let stack = living.hand_item(host, hand)?;
        compass_data(&stack).is_some().then_some((hand, stack))
    })
}

/// The JSON file of `id` under `folder` in the world's data.
fn data_file(host: &dyn Host, folder: &str, id: &str) -> Option<Vec<u8>> {
    let (namespace, path) = id.split_once(':')?;
    let file = Identifier::parse(&format!("{namespace}:{folder}/{path}.json")).ok()?;
    host.resource(PackType::ServerData, &file)
}

fn tagged(host: &dyn Host, level: LevelRef, biome: &str, tag: &str) -> bool {
    level.biome_in_tag(host, biome, tag) == Some(true)
}

fn entries(host: &dyn Host, registry: &str) -> Vec<String> {
    let all = host.registry_entries(registry).unwrap_or_default();
    all.iter()
        .take(MOST_PLACES)
        .map(ToString::to_string)
        .collect()
}

/// Starts the list of what a player can look for where they are.
fn ask_list(host: &mut dyn ServerHost, uuid: u128, stack: &ItemStack) {
    {
        let mut server = lock(&SERVER);
        let now = server.ticks;
        let last = server.listed.get(&uuid).copied();
        if last.is_some_and(|last| now < last + LIST_PAUSE) {
            return;
        }
        server.listed.insert(uuid, now);
    }
    let Some(player) = host.player(uuid) else {
        return;
    };
    let host: &dyn Host = &*host;
    let (Some(level), Some(dimension)) = (player.level(host), player.dimension(host)) else {
        return;
    };
    let dimension = dimension.to_string();
    let mut biomes = entries(host, BIOMES);
    biomes.retain(|biome| {
        let nether = tagged(host, level, biome, "minecraft:is_nether");
        let end = tagged(host, level, biome, "minecraft:is_end");
        rules::biome_lives_in(&dimension, biome, nether, end)
    });
    let job = Job::List {
        dimension,
        places: Places {
            biomes,
            structures: Vec::new(),
            has_target: target(stack).is_some(),
        },
        unchecked: entries(host, STRUCTURES),
    };
    lock(&SERVER).jobs.insert((uuid, Lane::List), job);
}

/// Whether `structure` can start in one of `biomes`. One whose biomes can't be read may: the search
/// will tell.
fn can_start(host: &dyn Host, level: LevelRef, structure: &str, biomes: &[String]) -> bool {
    let json = data_file(host, "worldgen/structure", structure);
    let Some(wanted) = json.as_deref().and_then(rules::structure_biomes) else {
        return true;
    };
    wanted.iter().any(|want| match want.strip_prefix('#') {
        Some(tag) => biomes.iter().any(|biome| tagged(host, level, biome, tag)),
        None => biomes.contains(want),
    })
}

/// Sends the finished list; the player's client opens the screen on it.
fn send_list(host: &mut dyn ServerHost, player: PlayerRef, places: &Places) {
    let sent = PLACES
        .get()
        .is_some_and(|token| token.send(host, player, places).is_ok());
    if !sent {
        let text = "Install the Papillon Compass mod to choose where it points";
        let key = "papillon_compass.message.no_mod";
        let _ = player.action_bar(host, Text::translate_with_fallback(key, text, vec![]));
    }
}

/// Points the compass the player holds at `target`. False when they hold none any more.
fn write(host: &mut dyn ServerHost, player: PlayerRef, target: Option<&Target>) -> bool {
    let Some(living) = host.living(player.entity()) else {
        return false;
    };
    let Some((hand, mut stack)) = held(&*host, living) else {
        return false;
    };
    point(&mut stack, target).is_ok() && living.set_hand_item(host, hand, Some(stack)) == Ok(true)
}

/// Starts the search a player asked for; `None` when it can't be.
fn start(host: &mut dyn ServerHost, player: PlayerRef, kind: Kind, id: String) -> Option<Job> {
    let registry = if kind == Kind::Biome {
        BIOMES
    } else {
        STRUCTURES
    };
    // The id came from a client: only one the world has goes any further.
    host.registry_entry(registry, &id)?;
    if held(&*host, host.living(player.entity())?).is_none() {
        let _ = player.action_bar(host, message("not_held", vec![]));
        return None;
    }
    let dimension = player.dimension(&*host)?.to_string();
    let origin = player.entity().position(&*host)?.map(block);
    let _ = player.action_bar(host, message("searching", vec![name(kind, &id)]));
    let looking = Looking {
        kind,
        id,
        dimension,
        origin,
        search: Search::biome(origin),
    };
    Some(match kind {
        Kind::Biome => Job::Look(looking),
        Kind::Structure => Job::Grids {
            looking,
            spacings: Vec::new(),
            unread: host.list_resources(PackType::ServerData, "worldgen/structure_set", ".json"),
        },
    })
}

/// Tells the player how the search ended, and points the compass.
fn finish(host: &mut dyn ServerHost, player: PlayerRef, job: Looking) {
    let title = name(job.kind, &job.id);
    let Some(place) = job.search.into_best() else {
        let _ = player.action_bar(host, message("not_found", vec![title]));
        return;
    };
    let from = player
        .entity()
        .position(&*host)
        .unwrap_or(job.origin.map(f64::from));
    let blocks = rules::flat_distance(from, place.pos);
    let target = Target {
        kind: job.kind,
        place,
        dimension: job.dimension,
    };
    let line = if write(host, player, Some(&target)) {
        message("found", vec![title, Text::literal(blocks.to_string())])
    } else {
        message("not_held", vec![])
    };
    let _ = player.action_bar(host, line);
}

/// One look of a search.
fn look(host: &dyn Host, level: LevelRef, kind: Kind, id: &str, at: [i32; 3]) -> Option<Place> {
    match kind {
        Kind::Biome => {
            let (radius, gap, rise) = (rules::BIOME_RADIUS, rules::BIOME_GAP, rules::BIOME_RISE);
            let tile = BiomeSearch::new(at, radius, gap, rise);
            let found = level.find_closest_biome(host, id, tile)?;
            Some(Place {
                id: found.biome,
                pos: found.position,
            })
        }
        // Radius 0: the one grid cell `at` is in.
        Kind::Structure => {
            let found = level.find_nearest_structure(host, id, StructureSearch::new(at, 0))?;
            Some(Place {
                id: found.structure,
                pos: found.position,
            })
        }
    }
}

/// One step of a player's job. What is left of it, if anything.
fn step(host: &mut dyn ServerHost, uuid: u128, job: Job) -> Option<Job> {
    let player = host.player(uuid)?;
    let here = player.dimension(&*host)?.to_string();
    let level = player.level(&*host)?;
    match job {
        Job::List {
            dimension,
            mut places,
            mut unchecked,
        } => {
            if here != dimension {
                return None;
            }
            let Some(structure) = unchecked.pop() else {
                send_list(host, player, &places);
                return None;
            };
            if can_start(&*host, level, &structure, &places.biomes) {
                places.structures.push(structure);
            }
            Some(Job::List {
                dimension,
                places,
                unchecked,
            })
        }
        Job::Clear => {
            if write(host, player, None) {
                let _ = player.action_bar(host, message("cleared", vec![]));
            }
            None
        }
        Job::Find(kind, id) => start(host, player, kind, id),
        Job::Grids {
            mut looking,
            mut spacings,
            mut unread,
        } => {
            let Some(file) = unread.pop() else {
                looking.search = Search::structure(looking.origin, &spacings);
                return Some(Job::Look(looking));
            };
            let set = host.resource(PackType::ServerData, &file);
            spacings.extend(rules::spacings(set.as_deref(), &looking.id));
            Some(Job::Grids {
                looking,
                spacings,
                unread,
            })
        }
        Job::Look(mut looking) => {
            if here != looking.dimension {
                let _ = player.action_bar(host, message("moved", vec![]));
                return None;
            }
            let Some(at) = looking.search.next() else {
                finish(host, player, looking);
                return None;
            };
            if let Some(place) = look(&*host, level, looking.kind, &looking.id, at) {
                looking.search.found(place);
            }
            Some(Job::Look(looking))
        }
    }
}

/// A tick of every list and search: a bounded number of steps, taken in turn.
fn work(host: &mut dyn ServerHost) {
    let mut queue: VecDeque<((u128, Lane), Job)> = {
        let mut server = lock(&SERVER);
        server.ticks += 1;
        let jobs = std::mem::take(&mut server.jobs);
        // Whoever goes first changes each tick, so a busy server serves everyone.
        let first = (server.ticks % jobs.len().max(1) as u64) as usize;
        let mut queue: VecDeque<_> = jobs.into_iter().collect();
        queue.rotate_left(first);
        queue
    };
    let mut left = STEPS;
    while let Some((key, job)) = queue.pop_front() {
        let biome = matches!(&job, Job::Look(looking) if looking.kind == Kind::Biome);
        let cost = if biome { BIOME_COST } else { 1 };
        // One step always goes through, even on a server that is behind.
        if left < cost || (left < STEPS && !host.server_has_time()) {
            queue.push_front((key, job));
            break;
        }
        left -= cost;
        if let Some(job) = step(host, key.0, job) {
            queue.push_back((key, job));
        }
    }
    if !queue.is_empty() {
        let mut server = lock(&SERVER);
        for (key, job) in queue {
            // An order that came in meanwhile takes the place of the old one.
            server.jobs.entry(key).or_insert(job);
        }
    }
}

/// The rows of a list, named in this client's language and sorted by it.
fn rows(host: &dyn ClientHost, kind: Kind, ids: Vec<String>) -> Vec<Row> {
    let mut rows: Vec<Row> = ids
        .into_iter()
        .map(|id| Row {
            name: host
                .text_string(&name(kind, &id))
                .unwrap_or_else(|_| rules::pretty(&id)),
            id,
        })
        .collect();
    rows.sort_by_cached_key(|row| (row.name.to_lowercase(), row.id.clone()));
    rows
}

#[derive(Default)]
struct PapillonCompass;

impl PapillonCompass {
    /// Runs an input on the open screen. `Flow::Cancel` when the screen took it.
    fn input(
        &self,
        host: &dyn ClientHost,
        act: impl FnOnce(&mut Screen) -> (Option<Choice>, bool),
    ) -> Flow {
        if host.mod_screen() != Some(ID) {
            return Flow::Continue;
        }
        let mut client = lock(&CLIENT);
        let Some(screen) = client.screen.as_mut() else {
            return Flow::Continue;
        };
        let (choice, taken) = act(screen);
        if choice.is_some() {
            client.choice = choice;
        }
        if taken { Flow::Cancel } else { Flow::Continue }
    }
}

#[mod_api::horizon_mod]
impl Hooks for PapillonCompass {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let hud = SettingSpec::toggle("hud", "papillon_compass.setting.hud", true)
            .tooltip("papillon_compass.setting.hud.tooltip");
        // A refused setting leaves the HUD on.
        let _ = r.register_setting(hud);
        let mut payloads = r.payload_handlers();
        // Optional: servers and clients without the mod are played as ever.
        let mut view = payloads.registrar("1").optional();
        let places = view.play_to_client_typed::<Places>(
            PayloadId("papillon_compass:places".into()),
            |list, _| {
                lock(&CLIENT).arrived = Some(list);
                Ok(())
            },
        );
        let order = view.play_to_server_typed::<Order>(
            PayloadId("papillon_compass:order".into()),
            |order, cx| {
                let player = cx.player().map_err(|e| format!("{e:?}"))?.uuid();
                let job = match Kind::from_code(order.kind.0) {
                    Some(kind) => Job::Find(kind, order.id),
                    None => Job::Clear,
                };
                // Only the last order counts: the tick does the work, so sending many costs nothing.
                lock(&SERVER).jobs.insert((player, Lane::Search), job);
                Ok(())
            },
        );
        let _ = PLACES.set(places);
        let _ = ORDER.set(order);
    }

    /// A right click in the air or on a block that does nothing with it: the server sends the list.
    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        if compass_data(event.click.stack).is_none() {
            return Flow::Continue;
        }
        if let HostSide::Server(host) = host {
            ask_list(host, event.click.player, event.click.stack);
        }
        *event.cancellation_result = InteractionResult::Success;
        Flow::Cancel
    }

    /// A lodestone would take the compass over: it stays the block it is for this one.
    fn right_click_block(&self, _: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        if event
            .click
            .stack
            .is_some_and(|stack| compass_data(stack).is_some())
        {
            *event.use_item = TriState::False;
        }
        Flow::Continue
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent) {
        if matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            work(host);
        }
    }

    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        let mut server = lock(&SERVER);
        server.jobs.retain(|(player, _), _| *player != event.player);
        server.listed.remove(&event.player);
    }

    fn build_creative_mode_tab_contents(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BuildCreativeModeTabContentsEvent<'_>,
    ) {
        if event.tab == CREATIVE_TAB {
            let compass = Identifier::parse("minecraft:compass").ok();
            let compass = compass.and_then(|id| host.item_key(&id));
            event.items.extend(compass.and_then(new_compass));
        }
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        let (arrived, choice) = {
            let mut client = lock(&CLIENT);
            (client.arrived.take(), client.choice.take())
        };
        if let Some(list) = arrived
            && host.playing()
        {
            let rows = [
                rows(host, Kind::Biome, list.biomes),
                rows(host, Kind::Structure, list.structures),
            ];
            let screen = Screen::new(host, rows, list.has_target);
            lock(&CLIENT).screen = Some(screen);
            host.mod_screen_open(ID);
        }
        let Some(choice) = choice else {
            return;
        };
        host.mod_screen_close(ID);
        lock(&CLIENT).screen = None;
        let order = match choice {
            Choice::Find(kind, id) => Order {
                kind: VarInt(kind.code()),
                id,
            },
            Choice::Clear => Order {
                kind: VarInt(0),
                id: String::new(),
            },
            Choice::Close => return,
        };
        // Refused only when the server is gone or has no such mod: nothing to do then.
        let _ = ORDER.get().map(|token| token.send(host, &order));
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if host.mod_screen() == Some(ID)
            && let Some(screen) = lock(&CLIENT).screen.as_mut()
        {
            screen.draw(&mut *event.draw, host, event.screen.mouse);
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        let (at, button, modifiers) = (event.screen.mouse, event.button, event.modifiers);
        self.input(host, |screen| screen.pressed(host, at, button, modifiers))
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        let button = event.button;
        self.input(host, |screen| (None, screen.released(button)))
    }

    fn screen_mouse_dragged_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        let (at, button) = (event.screen.mouse, event.button);
        self.input(host, |screen| (None, screen.dragged(host, at, button)))
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        let notches = event.scroll[1];
        self.input(host, |screen| {
            screen.scrolled(notches);
            (None, true)
        })
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        let (key, modifiers) = (event.key, event.modifiers);
        self.input(host, |screen| screen.key(host, key, modifiers))
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        let c = event.c;
        self.input(host, |screen| screen.typed(host, c))
    }

    /// Where the held compass points and how far that is.
    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        if !host.on(ID) || !host.setting_bool("hud").unwrap_or(true) {
            return;
        }
        let Some(player) = host.local_player() else {
            return;
        };
        let world: &dyn Host = host;
        let held = host
            .living(player.entity())
            .and_then(|living| held(world, living));
        let Some((_, stack)) = held else {
            return;
        };
        let Some(target) = target(&stack) else {
            return;
        };
        let (Some(from), Some(dimension)) =
            (player.entity().position(world), player.dimension(world))
        else {
            return;
        };
        let line = if dimension.to_string() != target.dimension {
            message("other_dimension", vec![])
        } else {
            let blocks = rules::flat_distance(from, target.place.pos);
            message("distance", vec![Text::literal(blocks.to_string())])
        };
        let title = name(target.kind, &target.place.id);
        let (Ok(title), Ok(line)) = (host.text_string(&title), host.text_string(&line)) else {
            return;
        };
        let draw = &mut *event.draw;
        let width = draw.text_width(&title).max(draw.text_width(&line));
        draw.fill([4.0, 4.0, width + 11.0, 26.0], 0x9014_0F22);
        draw.fill([4.0, 4.0, 2.0, 26.0], 0xFF8E_5BD6);
        draw.text(&title, [10.0, 8.0], 0xFFE7_D3FF, true);
        draw.text(&line, [10.0, 19.0], 0xFFFF_FFFF, true);
    }
}

#[cfg(test)]
mod world_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// The item table is resolved once a run.
    pub(super) fn compass() -> ItemKey {
        static KEY: OnceLock<ItemKey> = OnceLock::new();
        *KEY.get_or_init(|| {
            let mut host = testing::FakeHost::default();
            let id = Identifier::parse("minecraft:compass").unwrap();
            host.registries.resolve_items([id.clone()]).unwrap();
            (&host as &dyn Host).item_key(&id).unwrap()
        })
    }

    fn stack() -> ItemStack {
        new_compass(compass()).unwrap()
    }

    fn village() -> Target {
        Target {
            kind: Kind::Structure,
            place: Place {
                id: "minecraft:village_plains".into(),
                pos: [-320, 0, 1_600],
            },
            dimension: "minecraft:overworld".into(),
        }
    }

    #[test]
    fn a_target_is_kept_in_the_stack_and_points_the_needle() {
        let mut stack = stack();
        assert_eq!(target(&stack), None);
        point(&mut stack, Some(&village())).unwrap();
        assert_eq!(target(&stack), Some(village()));
        // The lodestone tracker as the game reads it.
        let tracker = compound([
            (
                "target",
                compound([
                    ("dimension", string("minecraft:overworld")),
                    ("pos", Tag::IntArray(vec![-320, 0, 1_600])),
                ]),
            ),
            ("tracked", Tag::Byte(0)),
        ]);
        assert_eq!(stack.get(&LODESTONE), Some(tracker));
    }

    #[test]
    fn clearing_makes_it_a_new_compass_again() {
        let mut used = stack();
        point(&mut used, Some(&village())).unwrap();
        point(&mut used, None).unwrap();
        assert_eq!(used, stack());
    }

    #[test]
    fn other_mods_data_in_the_stack_stays() {
        let mut stack = ItemStack::of(compass());
        assert!(compass_data(&stack).is_none());
        stack
            .set(&CUSTOM_DATA, compound([("other", Tag::Int(3))]))
            .unwrap();
        assert!(compass_data(&stack).is_none());
        point(&mut stack, Some(&village())).unwrap();
        let Some(Tag::Compound(data)) = stack.get(&CUSTOM_DATA) else {
            panic!("custom data is a compound");
        };
        assert_eq!(field(&data, "other"), Some(&Tag::Int(3)));
        assert!(compass_data(&stack).is_some());
    }

    /// The recipe's compass is the creative tab's, so the two stack and both open the screen.
    #[test]
    fn the_recipe_makes_the_same_compass() {
        let recipe = include_str!("../data/papillon_compass/recipe/papillon_compass.json");
        let recipe: serde_json::Value = serde_json::from_str(recipe).unwrap();
        let made = &recipe["result"]["components"];
        assert_eq!(made["minecraft:custom_data"][ID], serde_json::json!({}));
        assert_eq!(made["minecraft:item_model"], MODEL);
        assert_eq!(made["minecraft:enchantment_glint_override"], false);
        assert_eq!(
            made["minecraft:custom_name"]["translate"],
            "papillon_compass.item"
        );
        assert_eq!(
            made["minecraft:custom_name"]["fallback"],
            "Papillon Compass"
        );
        assert_eq!(made["minecraft:custom_name"]["italic"], false);
        assert_eq!(made.as_object().unwrap().len(), 4);
        assert_eq!(stack().components().unwrap().as_nbt().len(), 4);
    }

    #[test]
    fn every_text_is_in_both_languages() {
        let read = |s| serde_json::from_str::<BTreeMap<String, String>>(s).unwrap();
        let en = read(include_str!("../assets/papillon_compass/lang/en_us.json"));
        let fr = read(include_str!("../assets/papillon_compass/lang/fr_fr.json"));
        assert!(en.keys().eq(fr.keys()));
        for (key, text) in &en {
            let holes = |s: &str| s.matches("%s").count();
            assert_eq!(holes(text), holes(&fr[key]), "{key}");
        }
        let source = [include_str!("lib.rs"), include_str!("screen.rs")].concat();
        for (call, prefix) in [("message(\"", "message"), ("label(\"", "screen")] {
            for rest in source.split(call).skip(1) {
                let key = rest.split('"').next().unwrap();
                assert!(
                    en.contains_key(&format!("papillon_compass.{prefix}.{key}")),
                    "{key}"
                );
            }
        }
    }

    #[test]
    fn every_needle_frame_has_its_model_and_texture() {
        let item = include_str!("../assets/papillon_compass/items/papillon_compass.json");
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/papillon_compass");
        let models: std::collections::BTreeSet<&str> = item
            .split('"')
            .filter_map(|s| s.strip_prefix("papillon_compass:item/"))
            .collect();
        assert_eq!(models.len(), 32);
        for model in models {
            for file in [
                format!("models/item/{model}.json"),
                format!("textures/item/{model}.png"),
            ] {
                assert!(std::path::Path::new(root).join(&file).is_file(), "{file}");
            }
        }
    }
}
