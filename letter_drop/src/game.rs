//! A game in each dimension that has players: the draw, the search, the fall and the ground's return.
use crate::rules::{self, Around, JUMP};
use crate::{ANY_WORD, BETWEEN, DIE, ID, PLAYING, RADIUS, TO_FIND, tr};
use mod_api::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Blocks changed in a tick, at most: a mod that works for over 100 ms is stopped for good.
const CHANGES: usize = 4000;
/// Columns looked at in a tick for the letters around.
const LOOKS: usize = 200;
/// Chunks read in a tick before the fall.
const READS: usize = 2;
/// Blocks around a player where a letter must have a block.
const NEAR: i32 = 20;
/// Columns of all the holes together: with many players, each has a smaller one.
const COLUMNS: f64 = 3300.0;
const ROLL: i32 = 40;
/// Ticks the hole stays open: enough to fall out of the world.
const OPEN: i32 = 90;

/// Only the block itself changes: nothing pops off, flows or falls beside it.
fn quiet() -> BlockUpdateFlags {
    BlockUpdateFlags::CLIENTS
        | BlockUpdateFlags::KNOWN_SHAPE
        | BlockUpdateFlags::SUPPRESS_DROPS
        | BlockUpdateFlags::SKIP_ON_PLACE
}

/// What was in a chunk's hole, saved with the chunk before the first block goes: after a crash the
/// ground still comes back.
static HOLE: AttachmentType<Compound> = AttachmentType {
    namespace: ID,
    name: "hole",
    default: Compound::new,
    codec: Some(AttachmentCodec {
        encode: |data| Ok(data.clone()),
        decode: |data| Ok(data.clone()),
    }),
    copy_on_death: false,
    sync: false,
};

/// The letters a block's name is good for: the first one, and each word's.
struct Name {
    first: BTreeSet<char>,
    any: BTreeSet<char>,
}

/// Names by block state, none for air.
type Names = HashMap<BlockState, Option<Name>>;

/// Columns of a hole that are in a chunk, and how high each goes.
type Part = ([i32; 2], Vec<([i32; 2], i32)>);

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Wait(i32),
    /// Nobody is there to play with.
    Idle,
    Roll(i32),
    Search(i32),
    Read,
    Fall,
    Open(i32),
    Back,
}

struct Player {
    player: PlayerRef,
    at: [f64; 3],
}

struct Game {
    phase: Phase,
    letter: char,
    recent: VecDeque<char>,
    /// What is around each player, and the columns still to look at.
    around: BTreeMap<u128, Around>,
    looks: Vec<(u128, [i32; 3])>,
    players: Vec<Player>,
    /// Where the hole will be, by chunk, and is.
    plan: Vec<Part>,
    columns: HashSet<[i32; 2]>,
    /// The feet of who is on a right block, and how far the hole goes around them.
    safe: Vec<[i32; 3]>,
    radius: i32,
    /// What the hole will take, by turn: from the players' feet outwards and down.
    turns: BTreeMap<i32, Vec<([i32; 3], BlockState, bool)>>,
    /// The same in one row, and how many of them are gone.
    cells: Vec<([i32; 3], BlockState, bool)>,
    gone: usize,
    chunks: Vec<[i32; 2]>,
    /// Those that left the world before their blocks were back: `mend` does it when they return.
    missed: HashSet<[i32; 2]>,
    /// Animals and things over the hole, kept where they are.
    held: HashMap<EntityRef, [f64; 3]>,
    floor: i32,
}

/// A hole the world was closed with, and what is still to put back.
struct Mending {
    dimension: String,
    chunk: [i32; 2],
    floor: i32,
    states: Vec<Option<BlockState>>,
    cells: Vec<i32>,
}

#[derive(Default)]
struct Games {
    names: Names,
    games: BTreeMap<String, Game>,
    /// Chunks that came in and may have an open hole.
    loaded: Vec<(String, [i32; 2])>,
    /// The one being filled, and who waits in the air for the ground.
    mending: Option<Mending>,
    waiting: HashMap<PlayerRef, [f64; 3]>,
    hurry: bool,
}

static GAMES: Mutex<Option<Games>> = Mutex::new(None);

fn lock() -> MutexGuard<'static, Option<Games>> {
    GAMES.lock().unwrap_or_else(PoisonError::into_inner)
}

fn on(host: &dyn ServerHost, rule: &str) -> bool {
    matches!(host.game_rule(rule), Ok(GameRuleValue::Bool(true)))
}
fn number(host: &dyn ServerHost, rule: &str, default: i32) -> i32 {
    match host.game_rule(rule) {
        Ok(GameRuleValue::Int(value)) => value,
        _ => default,
    }
}

fn name(host: &dyn ServerHost, state: BlockState) -> Option<Name> {
    let id = state.block().id(host);
    if matches!(
        &*id,
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    ) {
        return None;
    }
    let key = format!("block.{}", id.replace([':', '/'], "."));
    let text = host
        .translate(&key)
        .filter(|text| *text != key)
        .unwrap_or_else(|| rules::name_of_id(&id));
    Some(Name {
        first: rules::letters(&text, false),
        any: rules::letters(&text, true),
    })
}

/// The letters of `state`, if it isn't air.
fn letters<'a>(
    host: &dyn ServerHost,
    names: &'a mut Names,
    state: BlockState,
    any: bool,
) -> Option<&'a BTreeSet<char>> {
    let name = names.entry(state).or_insert_with(|| name(host, state));
    name.as_ref()
        .map(|name| if any { &name.any } else { &name.first })
}

/// The blocks a player at `at` stands in and on; in a jump, those not far below.
fn touched(
    host: &dyn ServerHost,
    level: LevelRef,
    names: &mut Names,
    at: [f64; 3],
) -> Vec<BlockState> {
    let mut layer = |y: f64| {
        let mut found = Vec::new();
        for dx in [-0.3, 0.3] {
            for dz in [-0.3, 0.3] {
                let pos = [at[0] + dx, y, at[2] + dz].map(|v| v.floor() as i32);
                if let Some(state) = level.block_state(host, pos)
                    && !found.contains(&state)
                    && letters(host, names, state, false).is_some()
                {
                    found.push(state);
                }
            }
        }
        found
    };
    let mut all = layer(at[1] + 0.01);
    for down in 0..=JUMP {
        let below = layer(at[1] - 0.01 - f64::from(down));
        if !below.is_empty() {
            all.extend(below);
            break;
        }
    }
    all
}

/// Who plays: the living, in survival or adventure.
fn playing(host: &dyn ServerHost, level: LevelRef) -> Vec<(PlayerRef, [f64; 3])> {
    let players = level.online_players(host).unwrap_or_default();
    let plays = |player: PlayerRef| {
        let mode = player.game_mode(host)?;
        let fit = matches!(mode, GameMode::Survival | GameMode::Adventure)
            && player.entity().is_alive(host)?;
        fit.then(|| player.entity().position(host))?
    };
    players
        .into_iter()
        .filter_map(|player| Some((player, plays(player)?)))
        .collect()
}

fn block(at: [f64; 3]) -> [i32; 3] {
    at.map(|v| v.floor() as i32)
}

/// A chunk came in: `tick` looks for a hole a crash left open.
pub fn loaded(dimension: &str, chunk: [i32; 2]) {
    lock()
        .get_or_insert_default()
        .loaded
        .push((dimension.into(), chunk));
}

/// The next letter comes now.
pub fn hurry() {
    lock().get_or_insert_default().hurry = true;
}

/// The world closes: there is no time to fill a hole, so it stays saved and `mend` does when the
/// world is back. Who fell waits for that where the fall began.
pub fn close(host: &mut dyn ServerHost) {
    let games = lock().take().unwrap_or_default();
    for (dimension, game) in games.games {
        game.rescue(host);
        if let Some(bar) = host.boss_bar(&bar_id(&dimension)) {
            bar.remove(host);
        }
    }
}

fn bar_id(dimension: &str) -> String {
    format!("{ID}:{}", dimension.replace(':', "/"))
}

pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let mut lock = lock();
    let games = lock.get_or_insert_default();
    let Some(dimension) = level.dimension().id(&*host).map(|id| id.to_string()) else {
        return;
    };
    mend(host, level, games, &dimension);
    if !on(host, PLAYING) {
        if let Some(game) = games.games.get_mut(&dimension) {
            game.keep(host, level);
            game.rescue(host);
            if !game.fill(host, level, CHANGES) {
                return;
            }
            game.settle(host);
            game.forget(host);
            games.games.remove(&dimension);
        }
        if let Some(bar) = host.boss_bar(&bar_id(&dimension)) {
            bar.remove(host);
        }
        return;
    }
    if !games.games.contains_key(&dimension) {
        if level.online_players(&*host).unwrap_or_default().is_empty() {
            return;
        }
        games.games.insert(dimension.clone(), Game::new());
    }
    let Some(mut game) = games.games.remove(&dimension) else {
        return;
    };
    game.step(host, level, games);
    game.show(host, level, &bar_id(&dimension));
    games.games.insert(dimension, game);
}

/// Fills the holes the world was closed with, a part each tick.
fn mend(host: &mut dyn ServerHost, level: LevelRef, games: &mut Games, dimension: &str) {
    let here = |games: &Games| {
        games
            .mending
            .as_ref()
            .is_some_and(|m| m.dimension == dimension)
    };
    if !here(games) && games.loaded.iter().all(|(of, _)| of != dimension) {
        return;
    }
    let busy = games.games.get(dimension).map(|game| game.chunks.clone());
    let mut later = Vec::new();
    for (of, chunk) in std::mem::take(&mut games.loaded) {
        if of != dimension
            || games.mending.is_some()
            || busy.as_ref().is_some_and(|busy| busy.contains(&chunk))
        {
            later.push((of, chunk));
        } else if let Ok(Some(data)) = HOLE.get_existing(host, Holder::Chunk(chunk)) {
            games.mending = mending(&*host, dimension, chunk, &data);
        }
    }
    games.loaded = later;
    let holes: HashSet<[i32; 2]> = if here(games) {
        let waiting = games.loaded.iter().filter(|(of, _)| of == dimension);
        let now = games.mending.iter().map(|m| m.chunk);
        waiting.map(|(_, chunk)| *chunk).chain(now).collect()
    } else {
        HashSet::new()
    };
    // Nobody falls into a hole that is closing.
    for player in level.online_players(&*host).unwrap_or_default() {
        let Some(at) = player.entity().position(&*host) else {
            continue;
        };
        let [x, _, z] = block(at);
        let busy = busy.as_ref().is_some_and(|b| b.contains(&[x >> 4, z >> 4]));
        if holes.contains(&[x >> 4, z >> 4]) && !busy {
            let at = *games.waiting.entry(player).or_insert(at);
            lift(host, player.entity(), at);
        } else {
            games.waiting.remove(&player);
        }
    }
    let Some(mut hole) = games.mending.take_if(|m| m.dimension == dimension) else {
        return;
    };
    for _ in 0..CHANGES {
        let Some(cell) = hole.cells.pop() else {
            let _ = HOLE.remove(host, Holder::Chunk(hole.chunk));
            return;
        };
        let (pos, state) = rules::unpack(cell, hole.chunk, hole.floor);
        if !level.is_loaded(&*host, pos) {
            // It went away: all of it again when it returns.
            return;
        }
        if let Some(Some(state)) = hole.states.get(state) {
            put_back(host, level, &mut games.names, pos, *state);
        }
    }
    games.mending = Some(hole);
}

fn mending(
    host: &dyn ServerHost,
    dimension: &str,
    chunk: [i32; 2],
    data: &Compound,
) -> Option<Mending> {
    let (Some(Tag::Int(floor)), Some(Tag::List(palette)), Some(Tag::IntArray(cells))) = (
        data.get(&"floor".into()),
        data.get(&"palette".into()),
        data.get(&"cells".into()),
    ) else {
        return None;
    };
    let state = |tag| match tag {
        &Tag::String(ref name) => host.block_state_id(&name.to_string().ok()?),
        _ => None,
    };
    Some(Mending {
        dimension: dimension.into(),
        chunk,
        floor: *floor,
        states: palette.iter().map(state).collect(),
        cells: cells.iter().copied().collect(),
    })
}

/// Puts a block back where there is only air or a fluid that ran in: what a player built stays.
fn put_back(
    host: &mut dyn ServerHost,
    level: LevelRef,
    names: &mut Names,
    pos: [i32; 3],
    state: BlockState,
) {
    let Some(now) = level.block_state(&*host, pos) else {
        return;
    };
    let empty = letters(&*host, names, now, false).is_none()
        || matches!(
            &*now.block().id(&*host),
            "minecraft:water" | "minecraft:lava"
        );
    if empty {
        let _ = level.set_block(host, pos, state, quiet());
    }
}

impl Game {
    fn new() -> Self {
        Self {
            // The first letter comes soon.
            phase: Phase::Wait(200),
            letter: ' ',
            recent: VecDeque::new(),
            around: BTreeMap::new(),
            looks: Vec::new(),
            players: Vec::new(),
            plan: Vec::new(),
            columns: HashSet::new(),
            safe: Vec::new(),
            radius: 0,
            turns: BTreeMap::new(),
            cells: Vec::new(),
            gone: 0,
            chunks: Vec::new(),
            missed: HashSet::new(),
            held: HashMap::new(),
            floor: 0,
        }
    }

    fn step(&mut self, host: &mut dyn ServerHost, level: LevelRef, games: &mut Games) {
        let any = on(host, ANY_WORD);
        self.phase = match self.phase {
            Phase::Wait(left) => {
                let hurried = std::mem::take(&mut games.hurry) && left > 100;
                self.wait(
                    host,
                    level,
                    &mut games.names,
                    any,
                    if hurried { 100 } else { left },
                )
            }
            Phase::Idle => self.wait(host, level, &mut games.names, any, 100),
            Phase::Roll(left) if left > 0 => {
                if left % 3 == 0 {
                    self.roll(host, level, left);
                }
                Phase::Roll(left - 1)
            }
            Phase::Roll(_) => {
                let how = if any { "stand_any" } else { "stand" };
                self.announce(host, level, how);
                Phase::Search(number(host, TO_FIND, 15) * 20)
            }
            Phase::Search(left) if left > 0 => {
                count(host, level, left);
                Phase::Search(left - 1)
            }
            Phase::Search(_) => {
                self.aim(host, level, &mut games.names, any);
                Phase::Read
            }
            Phase::Read => {
                for _ in 0..READS {
                    self.read(host, level, &mut games.names, any);
                }
                if self.plan.is_empty() {
                    self.cells = std::mem::take(&mut self.turns)
                        .into_values()
                        .flatten()
                        .collect();
                    self.hold(host, level);
                    Phase::Fall
                } else {
                    Phase::Read
                }
            }
            Phase::Fall => {
                self.keep(host, level);
                self.catch(host);
                if self.dig(host, level) {
                    Phase::Open(OPEN)
                } else {
                    Phase::Fall
                }
            }
            Phase::Open(left) => {
                self.keep(host, level);
                self.catch(host);
                if left > 0 {
                    Phase::Open(left - 1)
                } else {
                    Phase::Back
                }
            }
            Phase::Back => {
                self.keep(host, level);
                self.rescue(host);
                if self.fill(host, level, CHANGES) {
                    self.settle(host);
                    self.forget(host);
                    let between = number(host, BETWEEN, 60) - number(host, TO_FIND, 15);
                    Phase::Wait(between.max(5) * 20)
                } else {
                    Phase::Back
                }
            }
        };
    }

    /// Counts down to the draw, looking around the players before it.
    fn wait(
        &mut self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        names: &mut Names,
        any: bool,
        left: i32,
    ) -> Phase {
        if left == 100 {
            self.around.clear();
            self.looks.clear();
            for (player, at) in playing(&*host, level) {
                let feet = block(at);
                self.around.insert(player.uuid(), Around::default());
                for x in -NEAR..=NEAR {
                    // Every other column: what is there once is seldom alone.
                    for z in (-NEAR..=NEAR).filter(|z| (x + z) & 1 == 0) {
                        let column = [feet[0] + x, feet[1], feet[2] + z];
                        self.looks.push((player.uuid(), column));
                    }
                }
            }
            if self.around.is_empty() {
                return Phase::Idle;
            }
        }
        for _ in 0..LOOKS {
            let Some((uuid, [x, feet, z])) = self.looks.pop() else {
                break;
            };
            let Some(around) = self.around.get_mut(&uuid) else {
                continue;
            };
            let mut under_air = 0;
            for y in (feet - 6..=feet + 10).rev() {
                let Some(state) = level.block_state(&*host, [x, y, z]) else {
                    break;
                };
                match letters(&*host, names, state, any) {
                    None => under_air = 2,
                    // The surface, and what is under a plant or snow on it.
                    Some(letters) if under_air > 0 => {
                        around.near.extend(letters);
                        under_air -= 1;
                    }
                    Some(_) => {}
                }
            }
        }
        if left > 1 {
            return Phase::Wait(left - 1);
        }
        if !self.looks.is_empty() {
            return Phase::Wait(1);
        }
        for (player, at) in playing(&*host, level) {
            let states = touched(&*host, level, names, at);
            if let Some(around) = self.around.get_mut(&player.uuid()) {
                for state in states {
                    around
                        .under
                        .extend(letters(&*host, names, state, any).into_iter().flatten());
                }
            }
        }
        let players: Vec<Around> = std::mem::take(&mut self.around).into_values().collect();
        let roll = level.with_random(host, |r| r.next_double()).unwrap_or(0.5);
        let recent: Vec<char> = self.recent.iter().copied().collect();
        match rules::draw(&players, &recent, roll) {
            Some(letter) => {
                self.letter = letter;
                self.recent.push_back(letter);
                if self.recent.len() > 3 {
                    self.recent.pop_front();
                }
                Phase::Roll(ROLL)
            }
            // In the sky, say: nothing to stand on yet.
            None => Phase::Wait(200),
        }
    }

    fn everyone(&self, host: &dyn ServerHost, level: LevelRef) -> Vec<PlayerRef> {
        level.online_players(host).unwrap_or_default()
    }

    fn roll(&self, host: &mut dyn ServerHost, level: LevelRef, left: i32) {
        let roll = level.with_random(host, |r| r.next_double()).unwrap_or(0.5);
        let letter = char::from(b'A' + (roll * 26.0).min(25.0) as u8);
        for player in self.everyone(&*host, level) {
            player.title_times(host, 0, 10, 0);
            let _ = player.title(host, colored(letter.to_string(), "gray"));
            let pitch = 2.0 - left as f32 / ROLL as f32;
            sound(host, player, "minecraft:block.note_block.hat", 0.6, pitch);
        }
    }

    fn announce(&self, host: &mut dyn ServerHost, level: LevelRef, how: &str) {
        for player in self.everyone(&*host, level) {
            player.title_times(host, 0, 40, 10);
            let _ = player.subtitle(host, tr(how, vec![], "yellow"));
            let mut letter = colored(self.letter.to_string(), "gold");
            letter.style.bold = Some(true);
            let _ = player.title(host, letter);
            sound(host, player, "minecraft:block.note_block.bell", 1.0, 1.2);
        }
    }

    /// The time is up: where the ground goes.
    fn aim(&mut self, host: &mut dyn ServerHost, level: LevelRef, names: &mut Names, any: bool) {
        self.players = playing(&*host, level)
            .into_iter()
            .map(|(player, at)| Player { player, at })
            .collect();
        let feet: Vec<[i32; 3]> = self.players.iter().map(|p| block(p.at)).collect();
        let fair = (COLUMNS / 3.2 / feet.len().max(1) as f64).sqrt() as i32;
        let radius = number(host, RADIUS, 28).clamp(3, 32).min(fair.max(3));
        self.radius = radius;
        for p in &self.players {
            let right = touched(&*host, level, names, p.at)
                .into_iter()
                .any(|state| {
                    letters(&*host, names, state, any).is_some_and(|all| all.contains(&self.letter))
                });
            if right {
                self.safe.push(block(p.at));
            }
        }
        let mut plan: BTreeMap<[i32; 2], Vec<([i32; 2], i32)>> = BTreeMap::new();
        for &[x, _, z] in &feet {
            for x in x - radius..=x + radius {
                for z in z - radius..=z + radius {
                    if !self.columns.contains(&[x, z])
                        && let Some(top) = rules::top([x, z], &feet, radius)
                    {
                        self.columns.insert([x, z]);
                        plan.entry([x >> 4, z >> 4])
                            .or_default()
                            .push(([x, z], top));
                    }
                }
            }
        }
        self.plan = plan.into_iter().collect();
        self.floor = level.height(&*host).map_or(-64, |(floor, _)| floor);
    }

    /// Reads what a chunk of the plan will lose, and saves it with the chunk.
    fn read(&mut self, host: &mut dyn ServerHost, level: LevelRef, names: &mut Names, any: bool) {
        let Some((chunk, columns)) = self.plan.pop() else {
            return;
        };
        let sections = level
            .chunk_ref(&*host, chunk)
            .and_then(|chunk| chunk.sections(&*host));
        let Some(sections) = sections else {
            return;
        };
        let hung = hung(&*host, level, chunk, self.floor);
        let feet: Vec<[i32; 3]> = self.players.iter().map(|p| block(p.at)).collect();
        let columns: Vec<_> = columns
            .into_iter()
            .map(|(column, top)| (column, top, rules::far(column, &feet) * 6))
            .collect();
        let mut cells = Vec::new();
        let mut palette: Vec<String> = Vec::new();
        let mut packed = Vec::new();
        for section in &sections {
            // What each of the section's states is: its handle, its letter's right, its number here.
            let mut states = Vec::new();
            for name in &section.block_palette {
                let state = host.block_state_id(name).filter(|state| {
                    letters(&*host, names, *state, any).is_some()
                        // Chests and the like stay: nobody loses a thing to the game.
                        && !host.block_states().has_block_entity(*state).unwrap_or(true)
                });
                states.push(state.map(|state| {
                    let right = letters(&*host, names, state, any)
                        .is_some_and(|all| all.contains(&self.letter));
                    let number = palette.iter().position(|n| n == name).unwrap_or_else(|| {
                        palette.push(name.clone());
                        palette.len() - 1
                    });
                    (state, right, number)
                }));
            }
            for &([x, z], top, far) in &columns {
                for y in section.y * 16..(section.y * 16 + 16).min(top) {
                    let at = (y & 15) << 8 | (z & 15) << 4 | x & 15;
                    let state = section
                        .blocks
                        .get(at as usize)
                        .map_or(0, |at| usize::from(*at));
                    let Some(Some((state, right, number))) = states.get(state) else {
                        continue;
                    };
                    let hangs = || {
                        hung.iter().any(|[min, max]| {
                            [x, y, z]
                                .iter()
                                .zip(min.iter().zip(max))
                                .all(|(v, (a, b))| (a..=b).contains(&v))
                        })
                    };
                    let stays = || !rules::goes_too([x, y, z], &self.safe, self.radius);
                    if *right && stays() || hangs() {
                        continue;
                    }
                    let Some(cell) = rules::pack(x, y, z, self.floor, *number) else {
                        continue;
                    };
                    packed.push(cell);
                    cells.push((far - y, ([x, y, z], *state, false)));
                }
            }
        }
        let names = palette.iter().map(|name| Tag::String(name.as_str().into()));
        let data: Compound = [
            ("floor".into(), Tag::Int(self.floor)),
            ("palette".into(), Tag::List(names.collect())),
            ("cells".into(), Tag::IntArray(packed)),
        ]
        .into_iter()
        .collect();
        if HOLE.set(host, Holder::Chunk(chunk), data).is_ok() {
            // What can't be saved isn't dug.
            self.chunks.push(chunk);
            for (turn, cell) in cells {
                self.turns.entry(turn).or_default().push(cell);
            }
        }
    }

    /// Takes the next blocks away. Whether that was all.
    fn dig(&mut self, host: &mut dyn ServerHost, level: LevelRef) -> bool {
        let Some(air) = host.block_state_id("minecraft:air") else {
            return true;
        };
        if self.gone == 0 {
            for player in &self.players {
                level.play_sound(
                    host,
                    "minecraft:entity.generic.explode",
                    player.at,
                    SoundSource::Blocks,
                    0.5,
                    0.6,
                );
            }
        }
        for (pos, state, gone) in self.cells.iter_mut().skip(self.gone).take(CHANGES) {
            // Mined or changed since it was read: its owner has it.
            if level.block_state(&*host, *pos) == Some(*state) {
                *gone = level.set_block(host, *pos, air, quiet()).unwrap_or(false);
            }
            self.gone += 1;
        }
        self.gone >= self.cells.len()
    }

    /// Puts blocks back, the last ones first. Whether that was all.
    fn fill(&mut self, host: &mut dyn ServerHost, level: LevelRef, most: usize) -> bool {
        let mut names = Names::new();
        for _ in 0..most.min(self.gone) {
            self.gone -= 1;
            let (pos, state, gone) = self.cells[self.gone];
            if gone && !level.is_loaded(&*host, pos) {
                self.missed.insert([pos[0] >> 4, pos[2] >> 4]);
            } else if gone {
                put_back(host, level, &mut names, pos, state);
            }
        }
        self.gone == 0
    }

    /// Remembers where the animals and things over the hole are.
    fn hold(&mut self, host: &dyn ServerHost, level: LevelRef) {
        for (entity, at) in self.over(host, level) {
            self.held.insert(entity, at);
        }
    }

    /// What is in the hole that isn't a player or carries one.
    fn over(&self, host: &dyn ServerHost, level: LevelRef) -> Vec<(EntityRef, [f64; 3])> {
        let mut found = HashMap::new();
        let players: Vec<EntityRef> = self
            .everyone(host, level)
            .into_iter()
            .map(EntityRef::from)
            .collect();
        for chunk in &self.chunks {
            let min = [chunk[0] * 16, self.floor - 90, chunk[1] * 16].map(f64::from);
            let max = [chunk[0] * 16 + 16, 400, chunk[1] * 16 + 16].map(f64::from);
            for entity in level.entities_in(host, min, max).unwrap_or_default() {
                let Some(at) = entity.position(host) else {
                    continue;
                };
                let [x, _, z] = block(at);
                let player = |entity: EntityRef| players.contains(&entity);
                let carries = || {
                    entity
                        .passengers(host)
                        .unwrap_or_default()
                        .into_iter()
                        .any(player)
                };
                let rides = entity.vehicle(host).is_some();
                if self.columns.contains(&[x, z]) && !player(entity) && !rides && !carries() {
                    found.insert(entity, at);
                }
            }
        }
        found.into_iter().collect()
    }

    /// Keeps them there, and brings what falls in back up: a player's things above all.
    fn keep(&mut self, host: &mut dyn ServerHost, level: LevelRef) {
        for (entity, at) in self.over(&*host, level) {
            // An animal that walks in stays at the edge, not on a player.
            if host.living(entity).is_some() {
                self.held.entry(entity).or_insert(at);
                continue;
            }
            let flat = |p: &Player| (p.at[0] - at[0]).powi(2) + (p.at[2] - at[2]).powi(2);
            let near = self
                .players
                .iter()
                .min_by(|a, b| flat(a).total_cmp(&flat(b)));
            if let Some(near) = near
                && !self.held.contains_key(&entity)
                && at[1] < near.at[1] - 3.0
            {
                self.held
                    .insert(entity, [near.at[0], near.at[1] + 0.2, near.at[2]]);
            }
        }
        for (entity, at) in &self.held {
            if entity.is_alive(&*host) == Some(true) {
                lift(host, *entity, *at);
            }
        }
    }

    /// Who fell out of the world dies, or starts the fall again from the top.
    fn catch(&self, host: &mut dyn ServerHost) {
        let die = on(host, DIE);
        let deep = f64::from(self.floor - 8);
        for p in &self.players {
            let entity = p.player.entity();
            if !die {
                // Nor does landing on a block far below hurt.
                entity.reset_fall_distance(host);
            }
            let below = entity.position(&*host).is_some_and(|at| at[1] < deep);
            if !below || entity.is_alive(&*host) != Some(true) {
                continue;
            }
            if die {
                entity.hurt(host, "minecraft:out_of_world", 10_000.0, None, None);
            } else {
                lift(host, entity, p.at);
            }
        }
    }

    /// Nobody is buried: who is still down there when the ground returns is put back up.
    fn rescue(&self, host: &mut dyn ServerHost) {
        for p in &self.players {
            let entity = p.player.entity();
            if entity.is_alive(&*host) != Some(true) {
                continue;
            }
            let Some(at) = entity.position(&*host) else {
                continue;
            };
            let [x, _, z] = block(at);
            if self.columns.contains(&[x, z]) && at[1] < p.at[1] - 0.5 {
                lift(host, entity, p.at);
            }
        }
    }

    /// The ground is back: whoever is inside a block of it goes to the first free place above.
    fn settle(&self, host: &mut dyn ServerHost) {
        self.rescue(host);
        let feet: HashSet<[i32; 2]> = self
            .players
            .iter()
            .filter_map(|p| p.player.entity().position(&*host))
            .map(|at| [at[0].floor() as i32, at[2].floor() as i32])
            .collect();
        let filled: HashSet<[i32; 3]> = self
            .cells
            .iter()
            .filter(|([x, _, z], _, gone)| *gone && feet.contains(&[*x, *z]))
            .map(|(pos, ..)| *pos)
            .collect();
        for p in &self.players {
            let entity = p.player.entity();
            let Some(at) = entity.position(&*host) else {
                continue;
            };
            let [x, y, z] = block([at[0], at[1] + 0.01, at[2]]);
            let clear = |y: i32| !filled.contains(&[x, y, z]) && !filled.contains(&[x, y + 1, z]);
            // Where the player stood is free, whatever was there: a plant, water, a path.
            let same = (at[0] - p.at[0]).abs() + (at[2] - p.at[2]).abs() < 0.1;
            if !same
                && !clear(y)
                && let Some(free) = (y..y + 40).find(|y| clear(*y))
            {
                entity.teleport_to(host, [at[0], f64::from(free), at[2]], None);
            }
        }
    }

    fn forget(&mut self, host: &mut dyn ServerHost) {
        let missed = std::mem::take(&mut self.missed);
        for chunk in self.chunks.drain(..).filter(|c| !missed.contains(c)) {
            let _ = HOLE.remove(host, Holder::Chunk(chunk));
        }
        self.cells.clear();
        self.turns.clear();
        self.columns.clear();
        self.safe.clear();
        self.plan.clear();
        self.held.clear();
        self.players.clear();
        self.gone = 0;
    }

    fn show(&self, host: &mut dyn ServerHost, level: LevelRef, id: &str) {
        let letter = || Text::literal(self.letter.to_string());
        let seconds = |left: i32| Text::literal(((left + 19) / 20).to_string());
        let (left, most, line, color) = match self.phase {
            Phase::Idle => (1, 1, tr("bar.nobody", vec![], "gray"), BossBarColor::White),
            Phase::Wait(left) => {
                let most = (number(host, BETWEEN, 60) * 20).max(left);
                let line = tr("bar.wait", vec![seconds(left)], "aqua");
                (left, most, line, BossBarColor::Blue)
            }
            Phase::Roll(_) => (1, 1, tr("bar.roll", vec![], "yellow"), BossBarColor::Yellow),
            Phase::Search(left) => {
                let hurry = left <= 100;
                let ink = if hurry { "red" } else { "gold" };
                let line = tr("bar.search", vec![letter(), seconds(left)], ink);
                let color = if hurry {
                    BossBarColor::Red
                } else {
                    BossBarColor::Yellow
                };
                (left, number(host, TO_FIND, 15) * 20, line, color)
            }
            _ => (
                1,
                1,
                tr("bar.fall", vec![letter()], "red"),
                BossBarColor::Red,
            ),
        };
        let bar = match host.boss_bar(id) {
            Some(bar) => bar,
            None => match host.create_boss_bar(id, line.clone()) {
                Ok(Some(bar)) => bar,
                _ => return,
            },
        };
        let _ = bar.set_name(host, line);
        bar.set_max(host, most.max(1));
        bar.set_value(host, left);
        bar.set_color(host, color);
        let here = self.everyone(&*host, level);
        let shown = bar.players(&*host).unwrap_or_default();
        for player in here.iter().filter(|player| !shown.contains(player)) {
            bar.add_player(host, *player);
        }
        for player in shown.iter().filter(|player| !here.contains(player)) {
            bar.remove_player(host, *player);
        }
    }
}

/// The blocks around the paintings and frames of a chunk: without them they would drop.
fn hung(host: &dyn ServerHost, level: LevelRef, chunk: [i32; 2], floor: i32) -> Vec<[[i32; 3]; 2]> {
    let min = [chunk[0] * 16 - 3, floor, chunk[1] * 16 - 3].map(f64::from);
    let max = [chunk[0] * 16 + 19, 400, chunk[1] * 16 + 19].map(f64::from);
    let hangs = |entity: &EntityRef| {
        let kind = entity.kind(host).map(|kind| kind.id(host));
        kind.is_some_and(|id| {
            matches!(
                &*id.to_string(),
                "minecraft:painting"
                    | "minecraft:item_frame"
                    | "minecraft:glow_item_frame"
                    | "minecraft:leash_knot"
            )
        })
    };
    level
        .entities_in(host, min, max)
        .unwrap_or_default()
        .iter()
        .filter(|entity| hangs(entity))
        .filter_map(|entity| entity.bounding_box(host))
        .map(|[min, max]| [min.map(|v| v - 0.6), max.map(|v| v + 0.6)].map(block))
        .collect()
}

/// A note for each of the last five seconds.
fn count(host: &mut dyn ServerHost, level: LevelRef, left: i32) {
    if left <= 100 && left % 20 == 0 {
        let pitch = if left == 20 { 1.5 } else { 1.0 };
        for (player, _) in playing(&*host, level) {
            sound(host, player, "minecraft:block.note_block.pling", 0.7, pitch);
        }
    }
}

/// Puts an entity at `at`, at rest.
fn lift(host: &mut dyn ServerHost, entity: EntityRef, at: [f64; 3]) {
    entity.teleport_to(host, at, None);
    entity.set_velocity(host, [0.0; 3]);
    entity.reset_fall_distance(host);
}

fn colored(words: String, color: &str) -> Text {
    let mut text = Text::literal(words);
    text.style.color = Some(color.into());
    text
}

fn sound(host: &mut dyn ServerHost, player: PlayerRef, name: &str, volume: f32, pitch: f32) {
    player.play_sound(host, name, SoundSource::Master, volume, pitch);
}
