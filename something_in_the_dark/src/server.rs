//! Its mind. Each player has a dread that grows in the dark; what it does to them follows from it.
use crate::creature::HUNTING;
use crate::rules::{self, Act, Around, V3};
use crate::{ID, STATE, State};
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

const APPETITE: &str = "something_in_the_dark:hunger_percent";
const NIGHTS: &str = "something_in_the_dark:quiet_days";
const SNUFFS: &str = "something_in_the_dark:puts_out_torches";
/// Ticks without a chase after one, or after a death.
const RESTS: u64 = 6000;
/// The longest chase, and how long light must hold it off.
const CHASES: u64 = 560;
const HELD_OFF: u32 = 50;
/// What it takes in a chase before it runs, of its 120.
const DRIVEN_OFF: f32 = 45.0;
/// How near a ward candle must burn.
const WARD: i32 = 7;
/// Light it won't cross.
const BRIGHT: i32 = 12;

static SMOKE: OnceLock<ParticleKey> = OnceLock::new();

/// It, in the world.
struct Being {
    prey: u128,
    act: Act,
    since: u64,
    /// Ticks it was in plain sight, or held off by light.
    seen: u32,
    health: f32,
    last_hit: u64,
}

#[derive(Default, Clone)]
struct Haunt {
    dread: f64,
    /// No chase before.
    rests: u64,
    /// Torches left to put out, and when the next goes.
    snuffs: Vec<[i32; 3]>,
    next_snuff: u64,
}

struct Mind {
    ticks: u64,
    haunts: BTreeMap<u128, Haunt>,
    beings: BTreeMap<u32, Being>,
}

static MIND: Mutex<Mind> = Mutex::new(Mind {
    ticks: 0,
    haunts: BTreeMap::new(),
    beings: BTreeMap::new(),
});

fn lock() -> MutexGuard<'static, Mind> {
    MIND.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar) {
    let _ = SMOKE.set(r.particle_key("minecraft:squid_ink"));
    let category = "something_in_the_dark:something_in_the_dark";
    let _ = r.game_rule_category(category);
    let _ = r.game_rule_int(APPETITE, category, 100, 0, 300);
    let _ = r.game_rule_int(NIGHTS, category, 1, 0, 100);
    let _ = r.game_rule_bool(SNUFFS, category, true);
}

pub fn clear() {
    let mut mind = lock();
    mind.haunts.clear();
    mind.beings.clear();
}

pub fn left(player: u128) {
    lock().haunts.remove(&player);
}

fn number(host: &dyn ServerHost, rule: &str, else_: i32) -> i32 {
    match host.game_rule(rule) {
        Ok(GameRuleValue::Int(n)) => n,
        _ => else_,
    }
}

fn play(host: &mut dyn ServerHost, level: LevelRef, name: &str, at: V3, volume: f32, pitch: f32) {
    level.play_sound(
        host,
        &format!("{ID}:{name}"),
        at,
        SoundSource::Hostile,
        volume,
        pitch,
    );
}

fn dice(host: &mut dyn ServerHost, level: LevelRef) -> f64 {
    level
        .with_random(host, |random| random.next_double())
        .unwrap_or(0.5)
}

fn block_of(at: V3) -> [i32; 3] {
    at.map(|v| v.floor() as i32)
}
fn middle([x, y, z]: [i32; 3]) -> V3 {
    [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5]
}

fn light(host: &dyn Host, level: LevelRef, at: [i32; 3]) -> i32 {
    level.brightness(host, LightLayer::Block, at).unwrap_or(15)
}

fn block_name(host: &dyn Host, level: LevelRef, at: [i32; 3]) -> String {
    level
        .block_state(host, at)
        .map_or_else(String::new, |state| state.block().id(host))
}

/// The blocks named `names` within `reach`, and half that up and down.
fn around(
    host: &dyn Host,
    level: LevelRef,
    at: [i32; 3],
    reach: i32,
    names: &[String],
) -> Vec<[i32; 3]> {
    let keys: Vec<BlockKey> = names
        .iter()
        .filter_map(|name| host.block_key(name))
        .collect();
    let mut found = Vec::new();
    for y in at[1] - reach / 2..=at[1] + reach / 2 {
        for z in at[2] - reach..=at[2] + reach {
            for x in at[0] - reach..=at[0] + reach {
                if level
                    .block(host, [x, y, z])
                    .is_some_and(|block| keys.contains(&block))
                {
                    found.push([x, y, z]);
                }
            }
        }
    }
    found
}

fn warded(host: &dyn Host, player: PlayerRef, level: LevelRef, at: [i32; 3]) -> bool {
    let lantern = format!("{ID}:quiet_lantern");
    let holds = host.living(player.entity()).is_some_and(|living| {
        [Hand::Main, Hand::Off].into_iter().any(|hand| {
            living
                .hand_item(host, hand)
                .is_some_and(|stack| stack.item().id(host) == lantern)
        })
    });
    holds || !around(host, level, at, WARD, &[format!("{ID}:ward_candle")]).is_empty()
}

/// May it be after that player at all?
fn fair_game(host: &dyn Host, player: PlayerRef) -> bool {
    player.is_creative(host) != Some(true)
        && player.is_spectator(host) != Some(true)
        && player.entity().is_alive(host) == Some(true)
}

fn surroundings(
    host: &dyn ServerHost,
    player: PlayerRef,
    level: LevelRef,
    at: V3,
    look_for_wards: bool,
) -> Around {
    let feet = block_of(at);
    let head = [feet[0], feet[1] + 1, feet[2]];
    let ground = host.surface_heights(
        level.dimension_id(),
        &[(feet[0], feet[2])],
        Heightmap::MotionBlockingNoLeaves,
    );
    let ground = ground
        .ok()
        .and_then(|heights| heights.first().copied().flatten())
        .unwrap_or(feet[1]);
    let sky = level.brightness(host, LightLayer::Sky, head).unwrap_or(15);
    let company = level
        .online_players(host)
        .unwrap_or_default()
        .into_iter()
        .any(|other| {
            other != player
                && other
                    .entity()
                    .distance_to_sqr(host, at)
                    .is_some_and(|far| far < 256.0)
        });
    Around {
        buried: sky == 0 && ground - feet[1] > 6,
        depth: f64::from(ground - feet[1]),
        light: light(host, level, head),
        company,
        warded: look_for_wards && warded(host, player, level, feet),
    }
}

/// A place to stand among `tries`: solid under, high enough, dark, and seen from `eye` if asked.
fn stand(
    host: &dyn Host,
    level: LevelRef,
    tries: &[[i32; 3]],
    eye: V3,
    in_sight: bool,
    darkest: i32,
) -> Option<V3> {
    let free = |at: [i32; 3]| {
        let state = level.block_state(host, at);
        let collides = state.and_then(|state| host.block_states().collision(state));
        match collides {
            Some(StateCollision::Fixed(boxes)) => boxes.is_empty(),
            _ => false,
        }
    };
    let down = |[x, y, z]: [i32; 3]| {
        (0..7)
            .map(|by| [x, y + 2 - by, z])
            .find(|[x, y, z]| !free([*x, y - 1, *z]) && (0..3).all(|up| free([*x, y + up, *z])))
    };
    tries.iter().filter_map(|at| down(*at)).find_map(|at| {
        let feet = middle(at);
        let head = [feet[0], feet[1] + 2.2, feet[2]];
        let dark = light(host, level, at) <= darkest
            && level.brightness(host, LightLayer::Sky, at) == Some(0);
        let far = rules::len(rules::sub(feet, eye)) > 6.0;
        let water = block_name(host, level, at) == "minecraft:water";
        let seen = || {
            let clip = level.clip(host, eye, head, ClipBlock::Visual, ClipFluid::None);
            clip.is_some_and(|hit| hit.miss)
        };
        (dark && far && !water && seen() == in_sight).then_some(feet)
    })
}

/// Puts it in the world, facing the player.
fn appear(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    uuid: u128,
    at: V3,
    act: Act,
) -> Option<EntityRef> {
    let mut spawn = EntitySpawn::new(SpawnBody::Living {
        reason: SpawnReason::Event,
    });
    let to = player.entity().position(&*host)?;
    spawn.rotation = Some([rules::facing(at, to), 0.0]);
    let it = level.spawn_entity(host, &format!("{ID}:it"), at, &spawn)?;
    // Its mind is here: nothing of it is left in a saved world.
    it.set_saved(host, false);
    if let Some(mob) = host.mob(it) {
        mob.reset_goals(host);
        mob.set_persistence_required(host);
    }
    if act == Act::Chase {
        it.set_pose(host, HUNTING, true);
    }
    let health = host
        .living(it)
        .and_then(|living| living.health(&*host))
        .unwrap_or(0.0);
    let mut mind = lock();
    let since = mind.ticks;
    mind.beings.insert(
        it.id(),
        Being {
            prey: uuid,
            act,
            since,
            seen: 0,
            health,
            last_hit: 0,
        },
    );
    Some(it)
}

fn vanish(host: &mut dyn ServerHost, it: EntityRef) {
    lock().beings.remove(&it.id());
    if let (Some([x, y, z]), Some(level), Some(smoke)) =
        (it.position(&*host), it.level(&*host), SMOKE.get())
    {
        let puff = ParticleOptions::simple(*smoke);
        level.send_particles(
            host,
            &puff,
            None,
            [x, y + 1.4, z],
            [0.25, 0.8, 0.25],
            0.02,
            30,
        );
        play(host, level, "step", [x, y, z], 0.8, 1.2);
    }
    it.discard(host);
}

/// Does `act` to the player. False when there was no place for it.
pub fn act(host: &mut dyn ServerHost, player: PlayerRef, act: Act) -> bool {
    let me = player.entity();
    let (Some(uuid), Some(at), Some(level)) = (
        me.known_uuid(&*host),
        me.position(&*host),
        player.level(&*host),
    ) else {
        return false;
    };
    let Some([yaw, _]) = me.rotation(&*host) else {
        return false;
    };
    let look = rules::look(yaw, 0.0);
    let eye = me.eye_position(&*host).unwrap_or(at);
    let numbers: Vec<f64> = (0..160).map(|_| dice(host, level)).collect();
    let mut numbers = numbers.into_iter();
    let mut roll = || numbers.next().unwrap_or(0.5);
    match act {
        Act::Noise => {
            let far = 7.0 + roll() * 7.0;
            let turn = (roll() - 0.5) * 1.6;
            let away = rules::look(yaw + 180.0 + (turn as f32).to_degrees(), 0.0);
            let from = std::array::from_fn(|i| at[i] + away[i] * far);
            let names = ["step", "whisper", "breath", "knock", "growl"];
            let name = names[(roll() * names.len() as f64) as usize % names.len()];
            play(host, level, name, from, 1.0, 0.9 + roll() as f32 * 0.2);
            award(host, player, "root");
            true
        }
        Act::Glimpse | Act::Follow | Act::Chase => {
            if lock().beings.values().any(|being| being.prey == uuid) {
                return false;
            }
            let ahead = act == Act::Glimpse;
            let far = if ahead { [13.0, 26.0] } else { [9.0, 18.0] };
            let tries = rules::spots(at, look, far, ahead, &mut roll);
            let place = stand(
                &*host,
                level,
                &tries,
                eye,
                ahead,
                if act == Act::Chase { 9 } else { 6 },
            );
            // In a narrow place it may be anywhere behind a corner.
            let place =
                place.or_else(|| stand(&*host, level, &tries, eye, !ahead, 6).filter(|_| !ahead));
            // With a wall behind, a hunt starts from the dark ahead.
            let place = place.or_else(|| {
                let tries = rules::spots(at, look, [12.0, 24.0], true, &mut roll);
                stand(&*host, level, &tries, eye, true, 6).filter(|_| act == Act::Chase)
            });
            let Some(place) = place else {
                return false;
            };
            if appear(host, level, player, uuid, place, act).is_none() {
                return false;
            }
            match act {
                Act::Chase => {
                    play(host, level, "scream", place, 3.0, 1.0);
                    award(host, player, "chased");
                }
                Act::Follow => play(host, level, "step", place, 1.0, 0.9),
                _ => award(host, player, "seen"),
            }
            true
        }
        Act::Snuff => {
            if matches!(host.game_rule(SNUFFS), Ok(GameRuleValue::Bool(false))) {
                return false;
            }
            let names = ["torch", "wall_torch"].map(|name| format!("minecraft:{name}"));
            let mut torches = around(&*host, level, block_of(at), 9, &names);
            if torches.is_empty() {
                return false;
            }
            // The farthest first: the dark comes to them.
            let far = |torch: &[i32; 3]| rules::len(rules::sub(middle(*torch), at));
            torches.sort_by(|a, b| far(a).total_cmp(&far(b)));
            torches.truncate(5);
            let mut mind = lock();
            let ticks = mind.ticks;
            if let Some(haunt) = mind.haunts.get_mut(&uuid) {
                (haunt.snuffs, haunt.next_snuff) = (torches, ticks);
            }
            true
        }
    }
}

fn award(host: &mut dyn ServerHost, player: PlayerRef, name: &str) {
    if let Some(name_of) = player.name(&*host) {
        let line = format!("advancement grant {name_of} only {ID}:{name}");
        host.commands().run_command(&line);
    }
}

/// One of a player's torches goes out, and falls: nothing is lost.
fn snuff(host: &mut dyn ServerHost, level: LevelRef, at: [i32; 3]) {
    // It may have been taken meanwhile.
    if block_name(&*host, level, at).ends_with("torch") {
        let _ = level.destroy_block(host, at, true, None, false);
        play(host, level, "snuff", middle(at), 0.9, 1.0);
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let ticks = {
        let mut mind = lock();
        mind.ticks += 1;
        mind.ticks
    };
    let beings: Vec<u32> = lock().beings.keys().copied().collect();
    for id in beings {
        live(host, ticks, id);
    }
    for player in host.players().server_players() {
        let Some(uuid) = player.entity().known_uuid(&*host) else {
            continue;
        };
        let torch = {
            let mut mind = lock();
            mind.haunts
                .get_mut(&uuid)
                .filter(|haunt| ticks >= haunt.next_snuff)
                .and_then(|haunt| {
                    haunt.next_snuff = ticks + 14;
                    haunt.snuffs.pop()
                })
        };
        if let (Some(torch), Some(level)) = (torch, player.level(&*host)) {
            snuff(host, level, torch);
        }
        if ticks % 20 == 0 {
            second(host, ticks, player, uuid);
        }
    }
}

/// A second of a player's dread.
fn second(host: &mut dyn ServerHost, ticks: u64, player: PlayerRef, uuid: u128) {
    let (Some(at), Some(level)) = (player.entity().position(&*host), player.level(&*host)) else {
        return;
    };
    let mut haunt = lock().haunts.get(&uuid).cloned().unwrap_or_default();
    let days = level.game_time(&*host).unwrap_or(0) / 24_000;
    let awake =
        days >= i64::from(number(host, NIGHTS, 1)) && level.difficulty(&*host) != Some("peaceful");
    if fair_game(&*host, player) && awake {
        // Wards are looked for only once there is something to keep away.
        let around = surroundings(&*host, player, level, at, haunt.dread > 10.0);
        let appetite = f64::from(number(host, APPETITE, 100)) / 100.0;
        haunt.dread = rules::dread(haunt.dread, around, appetite);
        let (when, which) = (dice(host, level), dice(host, level));
        let next = rules::choose(haunt.dread, when, which, ticks >= haunt.rests);
        lock().haunts.insert(uuid, haunt.clone());
        if let Some(next) = next.filter(|_| around.buried && !around.warded)
            && act(host, player, next)
            && next == Act::Chase
        {
            haunt.rests = ticks + CHASES + RESTS;
            if let Some(kept) = lock().haunts.get_mut(&uuid) {
                kept.rests = haunt.rests;
            }
        }
    } else {
        haunt.dread = (haunt.dread - 5.0).max(0.0);
        lock().haunts.insert(uuid, haunt.clone());
    }
    let (it, hunted) = {
        let mind = lock();
        let being = mind.beings.iter().find(|(_, being)| being.prey == uuid);
        (
            being.map(|(id, _)| *id),
            being.is_some_and(|(_, being)| being.act == Act::Chase),
        )
    };
    let it = it.and_then(|id| i32::try_from(id).ok()).unwrap_or(-1);
    let state = State {
        dread: (haunt.dread / 100.0) as f32,
        hunted,
        it: VarInt(it),
    };
    let _ = STATE.get().map(|token| token.send(host, player, &state));
}

/// One tick of it.
fn live(host: &mut dyn ServerHost, ticks: u64, id: u32) {
    let Some((prey, act, since, was, last_hit)) = lock().beings.get(&id).map(|being| {
        (
            being.prey,
            being.act,
            being.since,
            being.health,
            being.last_hit,
        )
    }) else {
        return;
    };
    let Some(it) = host
        .entity(id)
        .filter(|it| it.is_alive(&*host) == Some(true))
    else {
        lock().beings.remove(&id);
        return;
    };
    let player = host
        .player(prey)
        .filter(|player| fair_game(&*host, *player));
    let same = player.is_some_and(|player| player.level(&*host) == it.level(&*host));
    let (Some(player), Some(level), Some(at)) = (
        player.filter(|_| same),
        it.level(&*host),
        it.position(&*host),
    ) else {
        return vanish(host, it);
    };
    let me = player.entity();
    let (Some(to), Some(eye), Some([yaw, pitch])) = (
        me.position(&*host),
        me.eye_position(&*host),
        me.rotation(&*host),
    ) else {
        return vanish(host, it);
    };
    let Some(mob) = host.mob(it) else {
        return;
    };
    let lived = ticks - since;
    let far = rules::len(rules::sub(to, at));
    let head = [at[0], at[1] + 2.0, at[2]];
    let look = rules::look(yaw, pitch);
    let in_view = rules::on_screen(eye, look, head)
        && level
            .clip(&*host, eye, head, ClipBlock::Visual, ClipFluid::None)
            .is_some_and(|hit| hit.miss);
    let bright = light(&*host, level, block_of(at)) >= BRIGHT;
    mob.look_at(host, eye);
    match act {
        Act::Glimpse => {
            let stared = in_view && rules::off_sight(eye, look, head) < 12.0;
            let seen = count(id, stared);
            if seen > 14 || far < 8.0 || lived > 160 {
                vanish(host, it);
            }
        }
        Act::Follow => {
            if in_view {
                mob.stop(host);
            } else if ticks.is_multiple_of(5) {
                mob.move_to(host, to, 0.9);
            }
            if lived % 90 == 60 && !in_view {
                play(host, level, "breath", at, 0.7, 1.0);
            }
            let hurt = host
                .living(it)
                .and_then(|living| living.health(&*host))
                .unwrap_or(0.0)
                < was;
            if far < 2.2 && !in_view {
                // A cold hand on the shoulder.
                let _ = mob.do_hurt_target(host, me);
                blind(host, player, 50);
                play(host, level, "whisper", eye, 1.5, 0.8);
                vanish(host, it);
            } else if bright || hurt || lived > 900 || count(id, in_view) > 100 {
                vanish(host, it);
            }
        }
        _ => {
            let lost = was
                - host
                    .living(it)
                    .and_then(|living| living.health(&*host))
                    .unwrap_or(was);
            let safe = light(&*host, level, block_of(eye)) >= BRIGHT
                || level
                    .brightness(&*host, LightLayer::Sky, block_of(eye))
                    .unwrap_or(0)
                    > 6;
            let held = count(id, safe || bright);
            let ward = ticks.is_multiple_of(20) && warded(&*host, player, level, block_of(to));
            if lost >= DRIVEN_OFF || held > HELD_OFF || ward || lived > CHASES {
                play(
                    host,
                    level,
                    if lost >= DRIVEN_OFF { "hurt" } else { "growl" },
                    at,
                    2.0,
                    0.9,
                );
                if let Some(haunt) = lock().haunts.get_mut(&prey) {
                    (haunt.dread, haunt.rests) = (0.0, ticks + RESTS);
                }
                award(host, player, "survived");
                return vanish(host, it);
            }
            if safe {
                mob.stop(host);
            } else if ticks.is_multiple_of(4) {
                mob.move_to(host, to, 1.0);
            }
            if lived % 70 == 40 {
                play(host, level, "growl", at, 1.6, 1.0);
            }
            if far < 2.4 && ticks >= last_hit + 22 && !safe {
                if let Some(being) = lock().beings.get_mut(&id) {
                    being.last_hit = ticks;
                }
                if let Some(living) = host.living(it) {
                    living.swing(host, Hand::Main, false);
                }
                let _ = mob.do_hurt_target(host, me);
                blind(host, player, 40);
            }
        }
    }
}

/// Counts the ticks in a row that something holds.
fn count(id: u32, holds: bool) -> u32 {
    let mut mind = lock();
    let Some(being) = mind.beings.get_mut(&id) else {
        return 0;
    };
    being.seen = if holds { being.seen + 1 } else { 0 };
    being.seen
}

fn blind(host: &mut dyn ServerHost, player: PlayerRef, ticks: i32) {
    if let (Some(key), Some(living)) = (
        host.effect_key("minecraft:darkness"),
        host.living(player.entity()),
    ) {
        living.add_effect(host, &ActiveEffect::new(key, ticks, 0, false, false, false));
    }
}

/// It died, or killed.
pub fn died(host: &mut dyn ServerHost, entity: u32, by: Option<PlayerRef>) {
    let being = lock().beings.remove(&entity);
    if let Some(being) = being {
        let mut mind = lock();
        let ticks = mind.ticks;
        if let Some(haunt) = mind.haunts.get_mut(&being.prey) {
            (haunt.dread, haunt.rests) = (0.0, ticks + RESTS * 4);
        }
        drop(mind);
        if let Some(player) = by {
            award(host, player, "killed");
        }
        return;
    }
    let uuid = host
        .entity(entity)
        .and_then(|entity| entity.known_uuid(&*host));
    if let Some(uuid) = uuid {
        let mut mind = lock();
        let ticks = mind.ticks;
        if let Some(haunt) = mind.haunts.get_mut(&uuid) {
            (haunt.dread, haunt.rests) = (0.0, ticks + RESTS);
        }
    }
}

/// Every player's dread to zero, and it is gone.
pub fn calm(host: &mut dyn ServerHost) {
    lock().haunts.clear();
    let beings: Vec<u32> = lock().beings.keys().copied().collect();
    for it in beings
        .into_iter()
        .filter_map(|id| host.entity(id))
        .collect::<Vec<_>>()
    {
        vanish(host, it);
    }
}
