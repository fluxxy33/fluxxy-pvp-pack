//! What the server makes of the hooks thrown.
use crate::rules::{self, Hook, V3};
use crate::{CAUGHT, FREE, HELD, ROPE, Rope, in_hand};
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// How far away players see a rope.
const SEEN: f64 = 96.0;
/// Ticks between two news of a rope that holds.
const NEWS: u64 = 20;
/// Ticks a catch is pulled for at most.
const HAUL: u64 = 60;
/// Ticks a fall is spared after the rope is let go.
const SPARED: u64 = 200;

struct Hanging {
    anchor: V3,
    hook: Hook,
    since: u64,
}

struct State {
    ticks: u64,
    /// What players sent since the last tick.
    throws: Vec<(u128, i32, V3, i32)>,
    hanging: BTreeMap<u128, Hanging>,
    /// Off the rope and not on the ground yet, since when.
    falling: BTreeMap<u128, u64>,
    /// What is being pulled, by whom and since when.
    caught: BTreeMap<u32, (u128, u64)>,
}

static STATE: Mutex<State> = Mutex::new(State {
    ticks: 0,
    throws: Vec::new(),
    hanging: BTreeMap::new(),
    falling: BTreeMap::new(),
    caught: BTreeMap::new(),
});

fn lock() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn clear() {
    let mut state = lock();
    state.throws.clear();
    state.hanging.clear();
    state.falling.clear();
    state.caught.clear();
}

pub fn left(player: u128) {
    let mut state = lock();
    state.hanging.remove(&player);
    state.falling.remove(&player);
}

pub fn thrown(player: u128, what: i32, at: V3, entity: i32) {
    let mut state = lock();
    // No one throws so often: what is over it is a client gone wrong.
    if state.throws.len() < 256 {
        state.throws.push((player, what, at, entity));
    }
}

/// Tells who is near the rope of `player`; the player too when `back`, whose rope the server cut.
fn tell(host: &mut dyn ServerHost, player: PlayerRef, state: i32, hook: Hook, at: V3, back: bool) {
    let (Some(from), Some(level)) = (player.entity().position(host), player.level(host)) else {
        return;
    };
    let Ok(id) = i32::try_from(player.entity().id()) else {
        return;
    };
    let [x, y, z] = at;
    let rope = Rope {
        player: VarInt(id),
        state: VarInt(state),
        hook: VarInt(hook as i32),
        x,
        y,
        z,
    };
    for other in level.online_players(host).unwrap_or_default() {
        let near = other
            .entity()
            .distance_to_sqr(host, from)
            .is_some_and(|far| far < SEEN * SEEN);
        if near && (back || other != player) {
            let _ = ROPE.get().map(|token| token.send(host, other, &rope));
        }
    }
}

fn throw(host: &mut dyn ServerHost, ticks: u64, (uuid, what, at, entity): (u128, i32, V3, i32)) {
    let Some(player) = host.player(uuid) else {
        return;
    };
    let me = player.entity();
    let (Some(from), Some(level)) = (me.position(host), player.level(host)) else {
        return;
    };
    let held = in_hand(host, player);
    let was = lock().hanging.remove(&uuid);
    if let Some(was) = &was {
        lock().falling.insert(uuid, ticks);
        if what == FREE {
            tell(host, player, FREE, was.hook, from, false);
        }
    }
    let Some((hook, hand)) = held.filter(|_| player.is_spectator(host) != Some(true)) else {
        if what != FREE {
            tell(host, player, FREE, Hook::Iron, from, true);
        }
        return;
    };
    // Where the player's own game has them is a few ticks ahead.
    let reach = hook.spec().reach + 6.0;
    let sound = match what {
        HELD => {
            let block = at.map(|at| at.floor() as i32);
            let around = |d: [i32; 3]| [block[0] + d[0], block[1] + d[1], block[2] + d[2]];
            let near = [
                [0, 0, 0],
                [1, 0, 0],
                [-1, 0, 0],
                [0, 1, 0],
                [0, -1, 0],
                [0, 0, 1],
                [0, 0, -1],
            ];
            // A point on a face is in the block or in the one before it.
            let solid = near.into_iter().any(|d| {
                level
                    .block_state(host, around(d))
                    .is_some_and(|state| !state.block().id(host).ends_with("air"))
            });
            if !solid || rules::len(rules::sub(at, from)) > reach {
                tell(host, player, FREE, hook, from, true);
                return;
            }
            lock().hanging.insert(
                uuid,
                Hanging {
                    anchor: at,
                    hook,
                    since: ticks,
                },
            );
            tell(host, player, HELD, hook, at, false);
            "minecraft:item.trident.hit_ground"
        }
        CAUGHT => {
            let caught = u32::try_from(entity).ok().and_then(|id| host.entity(id));
            let Some(caught) = caught.filter(|caught| *caught != me) else {
                return;
            };
            // A player is only pulled where players may be hurt by others.
            let near = caught
                .distance_to_sqr(host, from)
                .is_some_and(|far| far < reach * reach);
            let spared = host
                .living(caught)
                .and_then(|living| living.player(host))
                .is_some_and(|other| {
                    other.is_creative(host) == Some(true)
                        || other.is_spectator(host) == Some(true)
                        || !pvp(host)
                });
            if !near || spared || caught.level(host) != Some(level) {
                return;
            }
            lock().caught.insert(caught.id(), (uuid, ticks));
            "minecraft:item.trident.hit"
        }
        _ => return,
    };
    level.play_sound_except(
        host,
        sound,
        at,
        SoundSource::Players,
        0.8,
        1.3,
        Some(player),
    );
    if player.has_infinite_materials(host) != Some(true)
        && let Some(living) = host.living(me)
    {
        let slot = match hand {
            Hand::Off => EquipmentSlot::OffHand,
            _ => EquipmentSlot::MainHand,
        };
        living.hurt_and_break(host, slot, 1);
    }
}

fn pvp(host: &dyn ServerHost) -> bool {
    !matches!(
        host.game_rule("minecraft:pvp"),
        Ok(GameRuleValue::Bool(false))
    )
}

pub fn tick(host: &mut dyn ServerHost) {
    let (ticks, throws) = {
        let mut state = lock();
        state.ticks += 1;
        (state.ticks, std::mem::take(&mut state.throws))
    };
    for thrown in throws {
        throw(host, ticks, thrown);
    }
    let spares = !matches!(host.game_rule(crate::FALLS), Ok(GameRuleValue::Bool(true)));
    let hanging: Vec<_> = lock()
        .hanging
        .iter()
        .map(|(id, on)| (*id, on.anchor, on.hook, on.since))
        .collect();
    for (uuid, anchor, hook, since) in hanging {
        let Some(player) = host.player(uuid) else {
            left(uuid);
            continue;
        };
        let me = player.entity();
        let far = me
            .position(host)
            .map(|at| rules::len(rules::sub(at, anchor)));
        let holds = in_hand(host, player).is_some_and(|(held, _)| held == hook);
        if !holds
            || me.is_alive(host) != Some(true)
            || far.is_none_or(|far| far > hook.spec().reach + 12.0)
        {
            lock().hanging.remove(&uuid);
            lock().falling.insert(uuid, ticks);
            tell(host, player, FREE, hook, anchor, true);
            continue;
        }
        me.set_fall_distance(host, 0.0);
        if (ticks - since) % NEWS == NEWS - 1 {
            tell(host, player, HELD, hook, anchor, false);
        }
    }
    let falling: Vec<_> = lock()
        .falling
        .iter()
        .map(|(id, since)| (*id, *since))
        .collect();
    for (uuid, since) in falling {
        let player = host.player(uuid);
        let over = player.is_none_or(|player| player.entity().on_ground(host) == Some(true));
        // The first tick may still see the ground they left.
        if !spares || over && ticks - since > 2 || ticks - since > SPARED {
            lock().falling.remove(&uuid);
        } else if let Some(player) = player {
            player.entity().set_fall_distance(host, 0.0);
        }
    }
    let caught: Vec<_> = lock().caught.iter().map(|(id, by)| (*id, *by)).collect();
    for (id, (uuid, since)) in caught {
        let pulled = host
            .entity(id)
            .zip(host.player(uuid))
            .and_then(|(entity, player)| {
                let (at, to) = (entity.position(host)?, player.entity().position(host)?);
                let speed = rules::haul(at, to).filter(|_| ticks - since < HAUL)?;
                match host.living(entity).and_then(|living| living.player(host)) {
                    Some(other) => other.set_velocity(host, speed),
                    None => entity.set_velocity(host, speed),
                };
                entity.set_fall_distance(host, 0.0);
                Some(())
            });
        if pulled.is_none() {
            lock().caught.remove(&id);
        }
    }
}
