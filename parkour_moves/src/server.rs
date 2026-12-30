//! What the server makes of the moves: sounds, falls spared, and the news for those around.
use crate::rules::Move;
use crate::{ID, JUMPS, MAY, May, ROLLS, RULES, SEEN, Seen};
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

pub static CLOUD: OnceLock<ParticleKey> = OnceLock::new();
/// How far away players see a move.
const NEAR: f64 = 64.0;
/// Ticks a roll waits for the ground.
const ROLL: u64 = 15;
/// Moves a player may tell in a second: more is no game of ours.
const MOST: u32 = 20;

struct State {
    ticks: u64,
    told: Vec<(u128, Move)>,
    count: BTreeMap<u128, u32>,
    /// Who rolls, by entity, and until when.
    rolling: BTreeMap<u32, u64>,
    /// What each player was last told is allowed.
    knows: BTreeMap<u128, (i32, i32)>,
}

static STATE: Mutex<State> = Mutex::new(State {
    ticks: 0,
    told: Vec::new(),
    count: BTreeMap::new(),
    rolling: BTreeMap::new(),
    knows: BTreeMap::new(),
});

fn lock() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn clear() {
    let mut state = lock();
    state.told.clear();
    state.count.clear();
    state.rolling.clear();
    state.knows.clear();
}

pub fn left(player: u128) {
    let mut state = lock();
    state.knows.remove(&player);
    state.count.remove(&player);
}

pub fn told(player: u128, what: i32) {
    let Some(what) = Move::from_index(what) else {
        return;
    };
    let mut state = lock();
    let count = state.count.entry(player).or_default();
    *count += 1;
    if *count <= MOST {
        state.told.push((player, what));
    }
}

/// Whether this entity lands in a roll. Asked by the client's game and the server's in turn, so
/// the answer stays until it runs out.
pub fn rolls(entity: u32) -> bool {
    let state = lock();
    state
        .rolling
        .get(&entity)
        .is_some_and(|until| state.ticks <= *until)
}

fn on(host: &dyn ServerHost, rule: &str) -> bool {
    !matches!(host.game_rule(rule), Ok(GameRuleValue::Bool(false)))
}

/// The extra jumps and the moves, as [`May`] tells them.
fn allowed(host: &dyn ServerHost) -> (i32, i32) {
    let jumps = match host.game_rule(JUMPS) {
        Ok(GameRuleValue::Int(jumps)) => jumps,
        _ => 1,
    };
    let moves = RULES
        .iter()
        .enumerate()
        .filter(|(_, rule)| on(host, &format!("{ID}:{rule}")))
        .fold(0, |bits, (i, _)| bits | 1 << i);
    (jumps, moves)
}

fn sound(what: Move) -> (&'static str, f32, f32) {
    match what {
        Move::Jump => ("minecraft:entity.breeze.jump", 0.35, 1.5),
        Move::WallJump => ("minecraft:entity.goat.long_jump", 0.5, 1.4),
        Move::RunLeft | Move::RunRight => ("minecraft:block.stone.step", 0.4, 1.2),
        Move::Cling => ("minecraft:block.gravel.step", 0.25, 0.7),
        Move::Climb => ("minecraft:item.armor.equip_leather", 0.7, 1.1),
        Move::Slide => ("minecraft:block.sand.break", 0.5, 0.8),
        Move::Dash => ("minecraft:entity.breeze.slide", 0.6, 1.4),
        Move::Roll => ("minecraft:item.armor.equip_generic", 0.8, 0.7),
    }
}

fn does(host: &mut dyn ServerHost, ticks: u64, uuid: u128, what: Move) {
    let Some(player) = host.player(uuid) else {
        return;
    };
    let me = player.entity();
    let (Some(at), Some(level)) = (me.position(host), player.level(host)) else {
        return;
    };
    if player.is_spectator(host) == Some(true) || me.is_alive(host) != Some(true) {
        return;
    }
    let (jumps, moves) = allowed(&*host);
    let may = match what {
        Move::Jump => jumps > 0,
        Move::WallJump | Move::RunLeft | Move::RunRight | Move::Cling => moves & 1 != 0,
        Move::Climb => moves & 2 != 0,
        Move::Slide => moves & 4 != 0,
        Move::Dash => moves & 8 != 0,
        Move::Roll => on(&*host, ROLLS),
    };
    if !may {
        return;
    }
    if what.breaks_fall() {
        me.reset_fall_distance(host);
    }
    if what == Move::Roll {
        lock().rolling.insert(me.id(), ticks + ROLL);
    }
    let tired = match what {
        Move::Jump | Move::WallJump | Move::Dash => 0.2,
        Move::Climb => 0.1,
        _ => 0.0,
    };
    if tired > 0.0 {
        player.add_exhaustion(host, tired);
    }
    if matches!(what, Move::Jump | Move::Dash)
        && let Some(cloud) = CLOUD.get().copied()
    {
        let cloud = ParticleOptions::simple(cloud);
        level.send_particles(host, &cloud, None, at, [0.25, 0.02, 0.25], 0.03, 6);
    }
    let (name, volume, pitch) = sound(what);
    // The player's own game has already played it.
    let from = SoundSource::Players;
    level.play_sound_except(host, name, at, from, volume, pitch, Some(player));
    let Ok(id) = i32::try_from(me.id()) else {
        return;
    };
    let seen = Seen {
        player: VarInt(id),
        what: VarInt(what as i32),
    };
    for other in level.online_players(host).unwrap_or_default() {
        let near = other
            .entity()
            .distance_to_sqr(host, at)
            .is_some_and(|far| far < NEAR * NEAR);
        if near && other != player {
            let _ = SEEN.get().map(|token| token.send(host, other, &seen));
        }
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let (ticks, told) = {
        let mut state = lock();
        state.ticks += 1;
        let ticks = state.ticks;
        if ticks.is_multiple_of(20) {
            state.count.clear();
            state.rolling.retain(|_, until| ticks <= *until);
        }
        (ticks, std::mem::take(&mut state.told))
    };
    for (uuid, what) in told {
        does(host, ticks, uuid, what);
    }
    if ticks.is_multiple_of(10) {
        let now = allowed(&*host);
        let everyone: Vec<PlayerRef> = host.players().server_players().into_iter().collect();
        for player in everyone {
            if lock().knows.get(&player.uuid()) == Some(&now) {
                continue;
            }
            let may = May {
                jumps: VarInt(now.0),
                moves: VarInt(now.1),
            };
            if MAY
                .get()
                .is_some_and(|token| token.send(host, player, &may).is_ok())
            {
                lock().knows.insert(player.uuid(), now);
            }
        }
    }
}

/// The sound of a move for who makes it.
pub fn own_sound(host: &dyn ClientHost, what: Move, at: [f64; 3]) {
    let (name, volume, pitch) = sound(what);
    let sound = SoundPlay::at(name, SoundSource::Players, at)
        .with_volume(volume)
        .with_pitch(pitch);
    let _ = host.play_local_sound(&sound, 0);
}
