//! Swaps what breaks and dies for the drops the `rules` give, and remembers which were found.
use crate::rules::{self, World};
use crate::{BLOCKS, CHANGING, MOBS, MOST, SHUFFLE, tr};
use mod_api::item::item_stack::ItemStack;
use mod_api::text::Text;
use mod_api::*;
use std::sync::{Mutex, MutexGuard};

/// The sources found in this world, one a line, in the order they were.
const FOUND: &str = "found.txt";
/// Lines `/randomdrops list` shows at most.
const LISTED: usize = 40;

#[derive(Default)]
struct State {
    /// What may drop, with its id beside it and the most one stack holds.
    items: Vec<ItemKey>,
    ids: Vec<String>,
    stacks: Vec<u32>,
    /// Items that don't stack, cheat ones too.
    single: Vec<ItemKey>,
    /// The rules, read each tick: a breaking block can't ask for them.
    settings: Settings,
    /// Draws so far.
    draws: u64,
    /// Drops to tell their finder about.
    fresh: Vec<(u128, String, ItemStack)>,
    /// `block minecraft:dirt`, read from the world's file the first time.
    found: Option<Vec<String>>,
}

#[derive(Clone, Copy, Default)]
struct Settings {
    blocks: bool,
    mobs: bool,
    changing: bool,
    most: u32,
    world: World,
}

static STATE: Mutex<State> = Mutex::new(State {
    items: Vec::new(),
    ids: Vec::new(),
    stacks: Vec::new(),
    single: Vec::new(),
    settings: Settings {
        blocks: false,
        mobs: false,
        changing: false,
        most: 1,
        world: World {
            seed: 0,
            shuffle: 0,
        },
    },
    draws: 0,
    fresh: Vec::new(),
    found: None,
});

fn lock() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|broken| broken.into_inner())
}

/// The world closes: the next one has its own finds.
pub fn close() {
    *lock() = State::default();
}

pub fn blocks_on() -> bool {
    lock().settings.blocks
}

pub fn mobs_on() -> bool {
    lock().settings.mobs
}

fn is_on(host: &dyn ServerHost, rule: &str) -> bool {
    matches!(host.game_rule(rule), Ok(GameRuleValue::Bool(true)))
}

fn number(host: &dyn ServerHost, rule: &str) -> i32 {
    match host.game_rule(rule) {
        Ok(GameRuleValue::Int(n)) => n,
        _ => 0,
    }
}

/// Once a tick: reads the rules and tells players what they found.
pub fn tick(host: &mut dyn ServerHost, overworld: LevelRef) {
    if lock().items.is_empty() {
        load_items(host);
    }
    let settings = Settings {
        blocks: is_on(host, BLOCKS),
        mobs: is_on(host, MOBS),
        changing: is_on(host, CHANGING),
        most: u32::try_from(number(host, MOST)).unwrap_or(1).max(1),
        world: World {
            seed: overworld.seed(host).unwrap_or(0),
            shuffle: number(host, SHUFFLE),
        },
    };
    let fresh = {
        let mut state = lock();
        state.settings = settings;
        std::mem::take(&mut state.fresh)
    };
    for (player, source, stack) in fresh {
        discover(host, player, &source, &stack);
    }
}

fn load_items(host: &dyn ServerHost) {
    let mut state = lock();
    for item in host.item_keys() {
        let id = item.id(host);
        let most = host.max_stack_size(item).unwrap_or(1).max(1);
        if most == 1 {
            state.single.push(item);
        }
        if rules::may_drop(&id) {
            state.items.push(item);
            state.ids.push(id);
            state.stacks.push(most);
        }
    }
}

/// Whether a drop stays as it is: gear a mob wore or picked up, a shulker box (what it holds is
/// put in after this), or anything with data of its own.
pub fn stays(stack: &ItemStack) -> bool {
    stack.components().is_some() || lock().single.contains(&stack.item())
}

/// What `source` drops this time; `finder` hears about it when it is a first.
pub fn drop_of(source: String, finder: Option<u128>) -> Option<ItemStack> {
    let mut state = lock();
    let Settings {
        changing,
        most,
        world,
        ..
    } = state.settings;
    state.draws = state.draws.wrapping_add(1);
    let draw = rules::draw(world, state.draws);
    let at = if changing {
        usize::try_from(draw % u64::try_from(state.items.len()).ok()?.max(1)).ok()?
    } else {
        rules::pick(world, &source, &state.ids)?
    };
    let most = most.min(*state.stacks.get(at)?);
    // The high half, as the low one chose the item.
    let count = 1 + u32::try_from(draw >> 32).unwrap_or(0) % most;
    let stack = ItemStack::new(state.items[at], count)?;
    if !changing && let Some(finder) = finder {
        state.fresh.push((finder, source, stack.clone()));
    }
    Some(stack)
}

fn path() -> Option<ConfigPath> {
    ConfigPath::new(FOUND).ok()
}

fn found(host: &dyn ServerHost) -> Vec<String> {
    if let Some(found) = &lock().found {
        return found.clone();
    }
    let read = path().and_then(|path| host.world_data_files().read(&path).ok());
    let text = read.map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
    let found: Vec<String> = text
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect();
    lock().found = Some(found.clone());
    found
}

fn save(host: &dyn ServerHost, found: Vec<String>) {
    if let Some(path) = path() {
        // A list that isn't saved is only found again.
        let _ = host
            .world_data_files()
            .write(&path, found.join("\n").as_bytes());
    }
    lock().found = Some(found);
}

/// `block minecraft:dirt` as its name in the player's language.
fn name(source: &str) -> Text {
    let (kind, id) = source.split_once(' ').unwrap_or(("block", source));
    Text::translate(format!("{kind}.{}", id.replace([':', '/'], ".")), vec![])
}

fn line(host: &dyn ServerHost, source: &str, stack: &ItemStack) -> Text {
    let what = host
        .hover_name_text(stack)
        .unwrap_or_else(|_| Text::literal(stack.item().id(host)));
    tr("drops", vec![name(source), what], "white")
}

/// Tells the player who is the first to find what `source` drops.
fn discover(host: &mut dyn ServerHost, player: u128, source: &str, stack: &ItemStack) {
    let mut found = found(host);
    if found.iter().any(|one| one == source) {
        return;
    }
    found.push(source.to_owned());
    save(host, found);
    if let Some(player) = host.player(player) {
        let text = line(host, source, stack);
        let _ = player.action_bar(host, text);
    }
}

pub fn list(host: &mut dyn ServerHost, player: PlayerRef) {
    let found = found(host);
    let title = tr("found", vec![Text::literal(found.len().to_string())], "gold");
    let _ = player.tell(host, title);
    let world = lock().settings.world;
    for source in &found[found.len().saturating_sub(LISTED)..] {
        let item = {
            let state = lock();
            rules::pick(world, source, &state.ids).map(|at| state.items[at])
        };
        if let Some(item) = item {
            let text = line(host, source, &ItemStack::of(item));
            let _ = player.tell(host, text);
        }
    }
}

/// Every source drops something else from now on.
pub fn shuffle(host: &mut dyn ServerHost, level: LevelRef) {
    let next = number(host, SHUFFLE).wrapping_add(1).max(0);
    level.set_game_rule(host, SHUFFLE, GameRuleValue::Int(next));
    save(host, Vec::new());
}
