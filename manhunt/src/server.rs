//! Runs the hunt: the compasses, the bar, the titles, and the hunters the game plays.
use crate::rules::{self, Death, Event, Game, Phase, V3, Winner, Work};
use crate::{BOTS, DIG, DISTANCE, HEARTBEAT, ID, LIVES, SURVIVE, WAIT, tr};
use mod_api::item::item_stack::{Component, ItemStack};
use mod_api::text::Text;
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

const SAVED: &str = "game.txt";
const BAR: &str = "manhunt:hunt";
/// What the game's hunters are, under the look of a player.
const BODY: &str = "minecraft:vindicator";
const LOOK: &str = "minecraft:mannequin";
/// Ticks before a hunter who died or was left behind is back.
const BACK: u32 = 300;
/// Farther than this it has lost the runner.
const LOST: f64 = 72.0;
/// Blocks at which a runner hears their heart.
const HEARD: f64 = 24.0;

#[derive(Default)]
struct State {
    /// Read from the world the first tick.
    game: Option<Game>,
    /// Where each runner was last seen in each dimension: the way they left it.
    seen: BTreeMap<(u128, String), V3>,
    /// The game's hunters: one that isn't there comes at its tick.
    bots: Vec<Bot>,
    /// Where waiting hunters are held.
    held: BTreeMap<u128, V3>,
    ticks: u32,
    /// The game's hunters hurt since the last tick.
    hurt: Vec<u32>,
}

#[derive(Clone, Copy, Default)]
struct Bot {
    entity: Option<EntityRef>,
    back: u32,
    /// Where it was at its last look around.
    was: V3,
    sword: &'static str,
}

static STATE: Mutex<State> = Mutex::new(State {
    game: None,
    seen: BTreeMap::new(),
    bots: Vec::new(),
    held: BTreeMap::new(),
    ticks: 0,
    hurt: Vec::new(),
});

fn lock() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn on(host: &dyn ServerHost, rule: &str) -> bool {
    matches!(host.game_rule(rule), Ok(GameRuleValue::Bool(true)))
}

fn number(host: &dyn ServerHost, rule: &str, default: u32) -> u32 {
    match host.game_rule(rule) {
        Ok(GameRuleValue::Int(n)) => u32::try_from(n).unwrap_or(default),
        _ => default,
    }
}

fn block_of(at: V3) -> [i32; 3] {
    at.map(|v| v.floor() as i32)
}

fn middle([x, y, z]: [i32; 3]) -> V3 {
    [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5]
}

// The game's state.

/// Works on the game, read from the world the first time.
fn with<T>(host: &dyn ServerHost, work: impl FnOnce(&mut Game) -> T) -> T {
    let read = || {
        let path = ConfigPath::new(SAVED).ok()?;
        let bytes = host.world_data_files().read(&path).ok()?;
        Some(Game::read(&String::from_utf8_lossy(&bytes)))
    };
    work(
        lock()
            .game
            .get_or_insert_with(|| read().unwrap_or_default()),
    )
}

fn save(host: &dyn ServerHost) {
    let text = with(host, |game| game.write());
    if let Ok(path) = ConfigPath::new(SAVED) {
        // A game that can't be saved is only not taken up again.
        let _ = host.world_data_files().write(&path, text.as_bytes());
    }
}

/// The world closes.
pub fn close(host: &mut dyn ServerHost) {
    if lock().game.is_some() {
        save(host);
    }
    let bots = std::mem::take(&mut lock().bots);
    for bot in bots {
        dismiss(host, bot);
    }
    if let Some(bar) = host.boss_bar(BAR) {
        bar.remove(host);
    }
    *lock() = State::default();
}

fn everyone(host: &dyn ServerHost) -> Vec<PlayerRef> {
    host.players().server_players()
}

fn name(host: &dyn Host, player: PlayerRef) -> Text {
    Text::literal(player.name(host).unwrap_or_default())
}

pub fn say(host: &mut dyn ServerHost, text: &Text) {
    for player in everyone(host) {
        let _ = player.tell(host, text.clone());
    }
}

fn title(host: &mut dyn ServerHost, player: PlayerRef, title: Text, under: Text, sound: &str) {
    player.title_times(host, 5, 60, 15);
    let _ = player.subtitle(host, under);
    let _ = player.title(host, title);
    player.play_sound(host, sound, SoundSource::Master, 0.8, 1.0);
}

/// The answer to `/manhunt`: who runs, and whether it is on.
pub fn status(host: &mut dyn ServerHost) -> Vec<Text> {
    let game = with(host, |game| game.clone());
    let mut lines = vec![if game.is_on() {
        tr("is_on", vec![], "gold")
    } else {
        tr("is_off", vec![], "gold")
    }];
    let players = everyone(host);
    for player in players.into_iter().filter(|p| game.runs(p.uuid())) {
        lines.push(tr("runs", vec![name(host, player)], "aqua"));
    }
    lines
}

pub fn set_runner(host: &mut dyn ServerHost, player: PlayerRef, runs: bool) {
    let uuid = player.uuid();
    let lives = number(host, LIVES, 1).max(1);
    let over = with(host, |game| {
        if runs {
            game.runners.entry(uuid).or_insert(lives);
        } else {
            game.runners.remove(&uuid);
        }
        game.is_on() && game.runners.is_empty()
    });
    let key = if runs { "now_runs" } else { "now_hunts" };
    let color = if runs { "aqua" } else { "red" };
    let text = tr(key, vec![name(host, player)], color);
    say(host, &text);
    if over {
        finish(host, Winner::Hunters);
    }
    save(host);
}

/// Starts a hunt; `alone` is who plays it alone, and against how many. The error is a text's key.
pub fn start(
    host: &mut dyn ServerHost,
    alone: Option<(PlayerRef, Option<u32>)>,
) -> Result<(), &'static str> {
    let players = everyone(host);
    let overworld = host.level("minecraft:overworld");
    let mut bots = number(host, BOTS, 0);
    if let Some((player, count)) = alone {
        bots = count.unwrap_or(if bots > 0 { bots } else { 2 }).max(1);
        with(host, |game| {
            game.runners.clear();
            game.runners.insert(player.uuid(), 1);
        });
    }
    bots = bots.min(rules::MOST_BOTS);
    let peaceful = overworld.and_then(|level| level.difficulty(host)) == Some("peaceful");
    if bots > 0 && peaceful {
        return Err("peaceful");
    }
    // Runners of an earlier hunt who are gone don't count.
    let here: Vec<u128> = players.iter().map(|player| player.uuid()).collect();
    let chosen = with(host, |game| {
        game.runners.retain(|uuid, _| here.contains(uuid));
        !game.runners.is_empty()
    });
    if !chosen {
        if players.len() < 2 && bots == 0 {
            return Err("alone");
        }
        let count = i32::try_from(players.len()).unwrap_or(1);
        let at = overworld
            .and_then(|level| level.with_random(host, |random| random.next_int_bound(count).ok()))
            .flatten()
            .and_then(|at| usize::try_from(at).ok())
            .unwrap_or(0);
        if let Some(player) = players.get(at) {
            with(host, |game| game.runners.insert(player.uuid(), 1));
        }
    }
    let (wait, lives) = (number(host, WAIT, 30), number(host, LIVES, 1));
    let hunters = with(host, |game| {
        game.start(wait, lives, bots);
        here.iter().filter(|uuid| !game.runs(**uuid)).count()
    });
    if hunters == 0 && bots == 0 {
        stop(host);
        return Err("no_hunters");
    }
    let old = {
        let mut state = lock();
        state.seen.clear();
        state.held.clear();
        std::mem::take(&mut state.bots)
    };
    for bot in old {
        dismiss(host, bot);
    }
    for player in players {
        if let Some(living) = host.living(player.entity()) {
            living.heal(host, 1000.0);
        }
        player.set_food_level(host, 20);
        let runs = with(host, |game| game.runs(player.uuid()));
        let seconds = Text::literal(wait.to_string());
        let (big, small) = if runs {
            (
                tr("run", vec![], "aqua"),
                tr("run.how", vec![seconds], "white"),
            )
        } else {
            take_compass(host, player);
            give_compass(host, player);
            (
                tr("hunt", vec![], "red"),
                tr("hunt.how", vec![seconds], "white"),
            )
        };
        title(host, player, big, small, "minecraft:event.raid.horn");
    }
    save(host);
    Ok(())
}

/// Ends the hunt with nobody winning.
pub fn stop(host: &mut dyn ServerHost) {
    with(host, |game| game.phase = Phase::Idle);
    clean(host);
}

fn clean(host: &mut dyn ServerHost) {
    let bots = std::mem::take(&mut lock().bots);
    for bot in bots {
        dismiss(host, bot);
    }
    lock().held.clear();
    if let Some(bar) = host.boss_bar(BAR) {
        bar.remove(host);
    }
    for player in everyone(host) {
        take_compass(host, player);
    }
    save(host);
}

fn finish(host: &mut dyn ServerHost, winner: Winner) {
    let game = with(host, |game| {
        let was = game.clone();
        game.phase = Phase::Idle;
        was
    });
    let time = match game.phase {
        Phase::Hunt(ticks) => rules::clock(ticks),
        _ => rules::clock(0),
    };
    for player in everyone(host) {
        let runs = game.runs(player.uuid());
        // Alone, whoever isn't running was caught: nobody hunted by choice.
        let won = runs == (winner == Winner::Runners) && (runs || everyone(host).len() > 1);
        let (big, color, sound) = if won {
            ("won", "gold", "minecraft:ui.toast.challenge_complete")
        } else {
            ("lost", "red", "minecraft:entity.wither.death")
        };
        let how = match winner {
            Winner::Runners => "won.runners",
            Winner::Hunters => "won.hunters",
        };
        let under = tr(how, vec![Text::literal(time.clone())], "white");
        title(host, player, tr(big, vec![], color), under, sound);
    }
    clean(host);
}

pub fn died(host: &mut dyn ServerHost, entity: u32, kind: &str) {
    if kind == "minecraft:ender_dragon" {
        if matches!(with(host, |game| game.phase), Phase::Hunt(_)) {
            finish(host, Winner::Runners);
        }
        return;
    }
    let players = everyone(host);
    let Some(player) = players.into_iter().find(|p| p.entity().id() == entity) else {
        return;
    };
    let (death, over) = with(host, |game| {
        let death = game.died(player.uuid());
        (death, game.runners.is_empty())
    });
    let who = name(host, player);
    match death {
        Death::Nothing => return,
        Death::Lost(left) => {
            let left = Text::literal(left.to_string());
            say(host, &tr("life", vec![who, left], "yellow"));
        }
        Death::Caught if over => finish(host, Winner::Hunters),
        Death::Caught => say(host, &tr("caught", vec![who], "red")),
    }
    save(host);
}

/// Back from the dead, or just here: a hunter gets a compass again.
pub fn arrived(host: &mut dyn ServerHost, player: PlayerRef) {
    let hunts = with(host, |game| game.is_on() && !game.runs(player.uuid()));
    if hunts {
        take_compass(host, player);
        give_compass(host, player);
    }
}

// The compass.

struct Raw(&'static str);

impl Component for Raw {
    type Value = Tag;
    fn id(&self) -> &str {
        self.0
    }
    fn encode(&self, value: Tag) -> Tag {
        value
    }
    fn decode(&self, tag: &Tag) -> Option<Tag> {
        Some(tag.clone())
    }
}

const CUSTOM_DATA: Raw = Raw("minecraft:custom_data");
const LODESTONE: Raw = Raw("minecraft:lodestone_tracker");

fn compound<const N: usize>(entries: [(&str, Tag); N]) -> Tag {
    let mut all = Compound::new();
    for (key, tag) in entries {
        all.insert(key.into(), tag);
    }
    Tag::Compound(all)
}

pub fn is_compass(stack: &ItemStack) -> bool {
    stack.components().is_some()
        && matches!(stack.get(&CUSTOM_DATA), Some(Tag::Compound(data)) if data.iter().any(|(key, _)| *key == ID.into()))
}

fn give_compass(host: &mut dyn ServerHost, player: PlayerRef) {
    let compass = Identifier::parse("minecraft:compass")
        .ok()
        .and_then(|id| host.item_key(&id));
    let Some(item) = compass else {
        return;
    };
    let mut stack = ItemStack::of(item);
    let text = tr("compass", vec![], "red");
    if stack
        .set(&CUSTOM_DATA, compound([(ID, Tag::Byte(1))]))
        .is_ok()
        && stack.set_display(&*host, Some(&text), &[]).is_ok()
    {
        // With no room for it the hunter does without: their next life brings one.
        let _ = player.give_stack(host, stack);
    }
}

fn take_compass(host: &mut dyn ServerHost, player: PlayerRef) {
    for (slot, stack) in player.inventory_slots(&*host).unwrap_or_default() {
        if is_compass(&stack) {
            let _ = player.set_inventory_slot(host, slot, None);
        }
    }
}

/// Turns the hunter's compass to the runner nearest to them, or to where one left this dimension.
fn track(host: &mut dyn ServerHost, player: PlayerRef, runners: &[(PlayerRef, String, V3)]) {
    let slots = player.inventory_slots(&*host).unwrap_or_default();
    let Some((slot, mut stack)) = slots.into_iter().find(|(_, stack)| is_compass(stack)) else {
        return;
    };
    let (Some(at), Some(here)) = (
        player.entity().position(&*host),
        player
            .level(&*host)
            .and_then(|level| level.dimension().id(&*host)),
    ) else {
        return;
    };
    let same: Vec<_> = runners
        .iter()
        .filter(|(_, dimension, _)| *dimension == here)
        .map(|(runner, _, at)| (*runner, *at))
        .collect();
    let left: Vec<_> = runners
        .iter()
        .filter_map(|(runner, ..)| {
            let seen = lock().seen.get(&(runner.uuid(), here.clone())).copied();
            Some((*runner, seen?))
        })
        .collect();
    let there = rules::nearest(at, &same);
    let Some((runner, to, far)) = there.or_else(|| rules::nearest(at, &left)) else {
        return;
    };
    let tracker = compound([
        (
            "target",
            compound([
                ("dimension", Tag::String((*here).into())),
                ("pos", Tag::IntArray(block_of(to).to_vec())),
            ]),
        ),
        ("tracked", Tag::Byte(0)),
    ]);
    if stack.get(&LODESTONE).as_ref() != Some(&tracker) && stack.set(&LODESTONE, tracker).is_ok() {
        let _ = player.set_inventory_slot(host, slot, Some(stack.clone()));
    }
    let held = [EquipmentSlot::MainHand, EquipmentSlot::OffHand]
        .into_iter()
        .filter_map(|slot| host.living(player.entity())?.equipment(&*host, slot))
        .any(|stack| is_compass(&stack));
    if held {
        let who = name(host, runner);
        let far = Text::literal(format!("{far:.0}"));
        let line = match (there.is_some(), on(host, DISTANCE)) {
            (true, true) => tr("tracks", vec![who, far], "yellow"),
            (true, false) => tr("tracks.only", vec![who], "yellow"),
            (false, _) => tr("left", vec![who], "light_purple"),
        };
        let _ = player.action_bar(host, line);
    }
}

// Each tick.

pub fn tick(host: &mut dyn ServerHost) {
    let game = with(host, |game| game.clone());
    if !game.is_on() {
        return;
    }
    let players = everyone(host);
    // Nobody to run after: the hunt waits for them.
    if !players.iter().any(|player| game.runs(player.uuid())) {
        return;
    }
    let survive = number(host, SURVIVE, 0).saturating_mul(1200);
    let event = with(host, |game| game.tick(survive));
    match event {
        Some(Event::Over(winner)) => return finish(host, winner),
        Some(Event::Soon(left)) if left <= 5 => {
            for player in &players {
                let count = Text::literal(left.to_string());
                let line = tr("soon", vec![count], "yellow");
                let _ = player.action_bar(host, line);
                let tick = "minecraft:block.note_block.hat";
                player.play_sound(host, tick, SoundSource::Master, 0.8, 1.0);
            }
        }
        Some(Event::Go) => {
            lock().held.clear();
            for player in &players {
                let under = tr("go.how", vec![], "white");
                let big = tr("go", vec![], "red");
                title(host, *player, big, under, "minecraft:entity.ender_dragon.growl");
            }
        }
        _ => {}
    }
    let game = with(host, |game| game.clone());
    if let Phase::Wait(_) = game.phase {
        for player in players.iter().filter(|p| !game.runs(p.uuid())) {
            hold(host, *player);
        }
    }
    let ticks = {
        let mut state = lock();
        state.ticks = state.ticks.wrapping_add(1);
        state.ticks
    };
    if let Phase::Hunt(lasted) = game.phase {
        bots(host, &game, lasted, ticks);
    }
    if ticks.is_multiple_of(10) {
        let runners = runners(host, &game);
        for player in players.iter().filter(|p| !game.runs(p.uuid())) {
            track(host, *player, &runners);
        }
        if ticks.is_multiple_of(20) {
            bar(host, &game, survive);
            if on(host, HEARTBEAT) && matches!(game.phase, Phase::Hunt(_)) {
                heartbeat(host, &game, &runners);
            }
        }
    }
    if ticks.is_multiple_of(600) {
        save(host);
    }
}

/// The runners who are alive and playing: where, and in which dimension.
fn runners(host: &dyn ServerHost, game: &Game) -> Vec<(PlayerRef, String, V3)> {
    let found: Vec<_> = everyone(host)
        .into_iter()
        .filter(|player| game.runs(player.uuid()))
        .filter(|player| player.entity().is_alive(host) == Some(true))
        .filter_map(|player| {
            let dimension = player.level(host)?.dimension().id(host)?;
            Some((player, dimension, player.entity().position(host)?))
        })
        .collect();
    let mut state = lock();
    for (player, dimension, at) in &found {
        state.seen.insert((player.uuid(), dimension.clone()), *at);
    }
    found
}

/// A waiting hunter stays where they are, in the dark.
fn hold(host: &mut dyn ServerHost, player: PlayerRef) {
    let entity = player.entity();
    let Some(at) = entity.position(&*host) else {
        return;
    };
    let from = *lock().held.entry(player.uuid()).or_insert(at);
    if rules::distance(at, from) > 1.5 {
        entity.teleport_to(host, from, None);
    }
    if let (Some(key), Some(living)) = (
        host.effect_key("minecraft:blindness"),
        host.living(entity),
    ) {
        living.add_effect(host, &ActiveEffect::new(key, 40, 0, false, false, false));
    }
}

fn bar(host: &mut dyn ServerHost, game: &Game, survive: u32) {
    let left = Text::literal(game.runners.len().to_string());
    let (line, value, max, color) = match game.phase {
        Phase::Idle => return,
        Phase::Wait(left) => (
            tr(
                "bar.wait",
                vec![Text::literal(rules::clock(left))],
                "yellow",
            ),
            left,
            number(host, WAIT, 30).max(1) * 20,
            BossBarColor::Yellow,
        ),
        Phase::Hunt(ticks) if survive > 0 => {
            let rest = survive.saturating_sub(ticks);
            let line = vec![Text::literal(rules::clock(rest)), left];
            (
                tr("bar.survive", line, "white"),
                rest,
                survive,
                BossBarColor::Red,
            )
        }
        Phase::Hunt(ticks) => {
            let line = vec![Text::literal(rules::clock(ticks)), left];
            (tr("bar.hunt", line, "white"), 1, 1, BossBarColor::Red)
        }
    };
    let bar = match host.boss_bar(BAR) {
        Some(bar) => bar,
        None => match host.create_boss_bar(BAR, line.clone()) {
            Ok(Some(bar)) => bar,
            _ => return,
        },
    };
    let _ = bar.set_name(host, line);
    bar.set_max(host, i32::try_from(max).unwrap_or(i32::MAX));
    bar.set_value(host, i32::try_from(value).unwrap_or(i32::MAX));
    bar.set_color(host, color);
    let shown = bar.players(&*host).unwrap_or_default();
    for player in everyone(host) {
        if !shown.contains(&player) {
            bar.add_player(host, player);
        }
    }
}

/// A runner hears their heart when a hunter is near.
fn heartbeat(host: &mut dyn ServerHost, game: &Game, runners: &[(PlayerRef, String, V3)]) {
    let mut hunters: Vec<EntityRef> = everyone(host)
        .into_iter()
        .filter(|player| !game.runs(player.uuid()))
        .map(PlayerRef::entity)
        .collect();
    hunters.extend(lock().bots.iter().filter_map(|bot| bot.entity));
    for (runner, _, at) in runners {
        let near = hunters
            .iter()
            .filter(|hunter| hunter.level(&*host) == runner.level(&*host))
            .filter_map(|hunter| hunter.position(&*host))
            .map(|hunter| rules::distance(*at, hunter))
            .fold(f64::MAX, f64::min);
        if near < HEARD {
            let volume = (1.0 - near / HEARD) as f32 * 0.8 + 0.2;
            let beat = "minecraft:entity.warden.heartbeat";
            runner.play_sound(host, beat, SoundSource::Hostile, volume, 1.0);
        }
    }
}

// The hunters the game plays.

pub fn is_bot(entity: u32) -> bool {
    let state = lock();
    state
        .bots
        .iter()
        .any(|bot| bot.entity.is_some_and(|one| one.id() == entity))
}

/// One of them was hurt: it looks like a player, so it sounds like one.
pub fn hurt(entity: u32) {
    if is_bot(entity) {
        lock().hurt.push(entity);
    }
}

fn dismiss(host: &mut dyn ServerHost, bot: Bot) {
    if let Some(entity) = bot.entity {
        // As the disguise asks: it goes first.
        let _ = entity.set_disguise(host, None);
        entity.discard(host);
    }
}

fn bots(host: &mut dyn ServerHost, game: &Game, lasted: u32, ticks: u32) {
    let hurt = std::mem::take(&mut lock().hurt);
    for id in hurt {
        let Some(entity) = host.entity(id) else {
            continue;
        };
        let ouch = "minecraft:entity.player.hurt";
        entity.play_bound_sound(host, ouch, SoundSource::Players, 1.0, 1.0);
    }
    let count = game.bots as usize;
    let runners = runners(host, game);
    for at in 0..count {
        if !ticks.wrapping_add(at as u32 * 3).is_multiple_of(10) {
            continue;
        }
        let bot = {
            let mut state = lock();
            if state.bots.len() < count {
                state.bots.resize(count, Bot::default());
            }
            state.bots[at]
        };
        let bot = live(host, bot, &runners, lasted, at);
        if let Some(slot) = lock().bots.get_mut(at) {
            *slot = bot;
        }
    }
}

/// Half a second of one of them.
fn live(
    host: &mut dyn ServerHost,
    mut bot: Bot,
    runners: &[(PlayerRef, String, V3)],
    lasted: u32,
    number: usize,
) -> Bot {
    let alive = bot
        .entity
        .filter(|entity| entity.is_alive(&*host) == Some(true));
    let Some(entity) = alive else {
        if bot.entity.take().is_some() {
            bot.back = lasted + BACK;
        }
        if lasted < bot.back || runners.is_empty() {
            return bot;
        }
        // One runner each when there are several.
        let (runner, _, _) = &runners[number % runners.len()];
        if let Some(entity) = appear(host, *runner, number) {
            bot = Bot {
                entity: Some(entity),
                ..Bot::default()
            };
        }
        return bot;
    };
    let (Some(at), Some(level), Some(mob), Some(living)) = (
        entity.position(&*host),
        entity.level(&*host),
        host.mob(entity),
        host.living(entity),
    ) else {
        return bot;
    };
    let here: Vec<_> = runners
        .iter()
        .filter(|(runner, ..)| runner.level(&*host) == Some(level))
        .map(|(runner, _, at)| (*runner, *at))
        .collect();
    let Some((runner, to, far)) = rules::nearest(at, &here).filter(|found| found.2 < LOST) else {
        dismiss(host, bot);
        bot.entity = None;
        bot.back = lasted + BACK / 2;
        return bot;
    };
    let (sword, armour) = rules::gear(lasted);
    if bot.sword != sword {
        let item = Identifier::parse(sword)
            .ok()
            .and_then(|id| host.item_key(&id));
        let _ = living.set_equipment(host, EquipmentSlot::MainHand, item.map(ItemStack::of));
        living.set_attribute_base(host, "minecraft:armor", armour);
        bot.sword = sword;
    }
    let prey = host.living(runner.entity());
    mob.set_target(host, prey);
    if mob.is_done(&*host) == Some(true) && far > 3.0 {
        mob.move_to(host, to, 1.0);
    }
    let stuck = rules::distance(at, bot.was) < 0.4 && far > 2.2;
    bot.was = at;
    if stuck && on(host, DIG) {
        toil(host, level, entity, at, to);
    }
    bot
}

/// Digs or climbs on when it gets nowhere.
fn toil(host: &mut dyn ServerHost, level: LevelRef, entity: EntityRef, at: V3, to: V3) {
    let me = block_of(at);
    let dig = |host: &mut dyn ServerHost, pos: [i32; 3]| {
        if free(&*host, level, pos) {
            return false;
        }
        // Nothing a player couldn't soon break, and nobody's chests.
        let soft = level.block_state(&*host, pos).is_some_and(|state| {
            let states = host.block_states();
            states
                .destroy_speed(state)
                .is_some_and(|hard| (0.0..=5.0).contains(&hard))
                && states.has_block_entity(state) == Some(false)
        });
        if soft {
            let _ = level.destroy_block(host, pos, true, None, false);
        }
        soft
    };
    match rules::work(me, block_of(to)) {
        Work::Dig(blocks) => {
            for pos in blocks {
                if dig(host, pos) {
                    return;
                }
            }
        }
        Work::Climb(above) => {
            if !dig(host, above) && free(&*host, level, above) {
                let stone = host.block_state_id("minecraft:cobblestone");
                if let Some(stone) = stone {
                    let [x, y, z] = middle(me);
                    entity.teleport_to(host, [x, y + 1.0, z], None);
                    let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS;
                    let _ = level.set_block(host, me, stone, flags);
                    let place = "minecraft:block.stone.place";
                    level.play_sound(host, place, at, SoundSource::Blocks, 1.0, 0.8);
                }
            }
        }
    }
}

/// Whether nothing solid is there.
fn free(host: &dyn Host, level: LevelRef, at: [i32; 3]) -> bool {
    let state = level.block_state(host, at);
    let collides = state.and_then(|state| host.block_states().collision(state));
    matches!(collides, Some(StateCollision::Fixed(boxes)) if boxes.is_empty())
}

/// Comes from out of sight, some way off.
fn appear(host: &mut dyn ServerHost, runner: PlayerRef, number: usize) -> Option<EntityRef> {
    let level = runner.level(&*host)?;
    let [x, y, z] = runner.entity().position(&*host)?;
    let [yaw, _] = runner.entity().rotation(&*host)?;
    for turn in 0..24 {
        let (aside, far) = level.with_random(host, |random| {
            (random.next_double() - 0.5, random.next_double())
        })?;
        // Behind first, then farther and farther round.
        let angle = f64::from(yaw).to_radians() + aside * (2.0 + f64::from(turn) * 0.18);
        let far = 26.0 + far * 16.0;
        let (bx, bz) = (x + angle.sin() * far, z - angle.cos() * far);
        let spot = (0..28)
            .map(|down| block_of([bx, y + 12.0 - f64::from(down), bz]))
            .find(|[x, y, z]| {
                !free(&*host, level, [*x, y - 1, *z])
                    && (0..2).all(|up| free(&*host, level, [*x, y + up, *z]))
            });
        let Some(spot) = spot else {
            continue;
        };
        let wet = level
            .fluid_state(&*host, spot)
            .is_none_or(|fluid| !fluid.is_empty());
        if wet {
            continue;
        }
        let entity = level.spawn_mob(host, BODY, middle(spot), SpawnReason::Event)?;
        // Nothing of it is left in a saved world.
        entity.set_saved(host, false);
        entity.set_silent(host, true);
        let title = Text::literal(format!("Hunter {}", number + 1));
        let _ = entity.set_custom_name(host, Some(title));
        entity.set_custom_name_visible(host, true);
        let mut looks = host.entity_type_keys().into_iter();
        let look = looks.find(|kind| kind.id(&*host) == LOOK);
        let _ = entity.set_disguise(host, look);
        if let Some(mob) = host.mob(entity) {
            mob.set_persistence_required(host);
        }
        if let Some(living) = host.living(entity) {
            for (what, base) in [
                ("max_health", 20.0),
                ("attack_damage", 1.0),
                ("movement_speed", 0.36),
                ("follow_range", 80.0),
                ("step_height", 1.0),
            ] {
                living.set_attribute_base(host, &format!("minecraft:{what}"), base);
            }
            living.set_health(host, 20.0);
        }
        return Some(entity);
    }
    None
}
