//! What the disasters do to the world.
use crate::rules::{self, Column, Crack, Dice, Kind, Meteor, V3};
use crate::{FALLS, Falls, ID, NEWS, News};
use mod_api::*;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

const DAYS: &str = "natural_disasters:days_between_disasters";
const BLOCKS: &str = "natural_disasters:disasters_change_blocks";
/// How far players hear of a disaster that has a place, and see it.
const TOLD: f64 = 220.0;
/// Blocks a tornado keeps in the air at once.
const DEBRIS: usize = 70;
/// Monsters a blood moon keeps around a player.
const CROWD: usize = 10;
/// Marks them.
const MOON_TAG: &str = "natural_disasters.blood_moon";

static SMOKE: OnceLock<ParticleKey> = OnceLock::new();
static CLOUD: OnceLock<ParticleKey> = OnceLock::new();
static FLAME: OnceLock<ParticleKey> = OnceLock::new();
static LAVA: OnceLock<ParticleKey> = OnceLock::new();

/// What a disaster has begun and not ended.
enum Work {
    Nothing,
    Crack {
        all: Vec<Crack>,
        next: usize,
    },
    Volcano {
        all: Vec<Column>,
        built: Vec<i32>,
        floor: Vec<Option<i32>>,
    },
    Meteors(Vec<Meteor>),
}

struct Active {
    id: i32,
    kind: Kind,
    level: LevelRef,
    at: V3,
    yaw: f64,
    /// Below 0, it is only announced.
    age: i64,
    dice: Dice,
    work: Work,
    debris: Vec<EntityRef>,
    /// Did it set the weather?
    weather: bool,
}

struct State {
    ticks: u64,
    next: i32,
    all: Vec<Active>,
    stop: bool,
}

static STATE: Mutex<State> = Mutex::new(State {
    ticks: 0,
    next: 1,
    all: Vec::new(),
    stop: false,
});

fn lock() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar) {
    // A refusal already stops the mod from loading, with its reason.
    let category = "natural_disasters:natural_disasters";
    let _ = r.game_rule_category(category);
    let _ = r.game_rule_int(DAYS, category, 3, 0, 1000);
    let _ = r.game_rule_bool(BLOCKS, category, true);
    for (cell, name) in [
        (&SMOKE, "campfire_cosy_smoke"),
        (&CLOUD, "cloud"),
        (&FLAME, "flame"),
        (&LAVA, "lava"),
    ] {
        let _ = cell.set(r.particle_key(&format!("minecraft:{name}")));
    }
}

pub fn clear() {
    let mut state = lock();
    state.all.clear();
    state.stop = false;
}

pub fn stop() {
    lock().stop = true;
}

fn may_change(host: &dyn ServerHost) -> bool {
    !matches!(host.game_rule(BLOCKS), Ok(GameRuleValue::Bool(false)))
}

fn text(key: &str, plain: &str, arguments: Vec<Text>, color: &str) -> Text {
    // Players without the mod read the plain words.
    let mut text = Text::translate_with_fallback(format!("{ID}.{key}"), plain, arguments);
    text.style.color = Some(color.into());
    text
}

fn name(kind: Kind) -> Text {
    let plain = match kind {
        Kind::Tornado => "Tornado",
        Kind::Meteors => "Meteor shower",
        Kind::Earthquake => "Earthquake",
        Kind::Volcano => "Volcano",
        Kind::BloodMoon => "Blood moon",
        Kind::Superstorm => "Superstorm",
        Kind::Blizzard => "Blizzard",
    };
    text(
        &format!("kind.{}", kind.name()),
        plain,
        vec![],
        kind.color(),
    )
}

fn particles(
    host: &mut dyn ServerHost,
    level: LevelRef,
    key: &OnceLock<ParticleKey>,
    at: V3,
    spread: V3,
    speed: f64,
    count: i32,
) {
    if let Some(key) = key.get() {
        level.send_particles(
            host,
            &ParticleOptions::simple(*key),
            None,
            at,
            spread,
            speed,
            count,
        );
    }
}

fn sound(host: &mut dyn ServerHost, level: LevelRef, name: &str, at: V3, volume: f32, pitch: f32) {
    level.play_sound(
        host,
        &format!("minecraft:{name}"),
        at,
        SoundSource::Weather,
        volume,
        pitch,
    );
}

/// The heights of the ground in `columns`, leaves left out.
fn ground(host: &dyn ServerHost, level: LevelRef, columns: &[(i32, i32)]) -> Vec<Option<i32>> {
    host.surface_heights(
        level.dimension_id(),
        columns,
        Heightmap::MotionBlockingNoLeaves,
    )
    .unwrap_or_else(|_| vec![None; columns.len()])
}

fn ground_at(host: &dyn ServerHost, level: LevelRef, [x, _, z]: V3) -> Option<i32> {
    ground(host, level, &[(x.floor() as i32, z.floor() as i32)]).pop()?
}

fn block_id(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    Some(level.block_state(host, pos)?.block().id(host))
}

/// Puts `block` at `pos`, unless something there has to stay.
fn put(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], block: &str) {
    if block_id(host, level, pos).is_none_or(|id| rules::kept(&id)) {
        return;
    }
    if let Some(state) = host
        .block_key(block)
        .and_then(|key| host.block_state_default(key))
    {
        // Told to clients and to what flows or falls next to it.
        let _ = level.set_block(
            host,
            pos,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
    }
}

fn number(value: f64) -> Tag {
    Tag::Double(value.to_bits())
}

/// The block at `pos` as one that flies, `motion` blocks a tick.
fn throw(
    host: &mut dyn ServerHost,
    level: LevelRef,
    block: &str,
    at: V3,
    motion: V3,
    drops: bool,
) -> Option<EntityRef> {
    let data = [
        ("BlockState".into(), Tag::String(block.into())),
        ("Motion".into(), Tag::List(motion.map(number).to_vec())),
        ("Time".into(), Tag::Int(1)),
        ("DropItem".into(), Tag::Byte(0)),
        ("CancelDrop".into(), Tag::Byte(i8::from(!drops))),
        ("HurtEntities".into(), Tag::Byte(1)),
        ("FallHurtAmount".into(), Tag::Float(0.6_f32.to_bits())),
        ("FallHurtMax".into(), Tag::Int(8)),
    ];
    let id = host.summon(
        level.dimension_id(),
        "minecraft:falling_block",
        at,
        data.into(),
    )?;
    host.entity(id)
}

/// A player disasters are for: in the world, and not above such things.
fn exposed(host: &dyn ServerHost, player: PlayerRef) -> Option<V3> {
    let entity = player.entity();
    let mode = player.game_mode(host)?;
    let plays = matches!(mode, GameMode::Survival | GameMode::Adventure);
    (plays && entity.is_alive(host) == Some(true)).then(|| entity.position(host))?
}

/// Announces `kind` near `at`; `here` when a command asked for it, which waits less.
pub fn start(host: &mut dyn ServerHost, level: LevelRef, kind: Kind, at: V3, here: bool) {
    let seed = level
        .with_random(host, |r| r.next_double())
        .unwrap_or(0.5)
        .to_bits();
    let mut dice = Dice(seed);
    let [low, high] = kind.distance();
    let mut place = dice.around(at, low, high);
    if let Some(y) = ground_at(host, level, place) {
        place[1] = f64::from(y);
    }
    if kind == Kind::BloodMoon && here && !level.day_time(host).is_some_and(rules::night) {
        // Asked for by day: the night comes with it.
        host.commands().run_command("time set 13000");
    }
    let warning = if here {
        kind.warning().min(100)
    } else {
        kind.warning()
    };
    // A tornado comes the way of the player it is for.
    let yaw = (at[2] - place[2]).atan2(at[0] - place[0]);
    let mut state = lock();
    let id = state.next;
    state.next = state.next.wrapping_add(1).max(1);
    state.all.push(Active {
        id,
        kind,
        level,
        at: place,
        yaw,
        age: -warning,
        dice,
        work: Work::Nothing,
        debris: Vec::new(),
        weather: false,
    });
    drop(state);
    for player in level.online_players(host).unwrap_or_default() {
        let Some(from) = player.entity().position(host) else {
            continue;
        };
        if kind.has_place() && (from[0] - place[0]).hypot(from[2] - place[2]) > TOLD {
            continue;
        }
        let advice = match kind {
            Kind::Tornado => "Get underground!",
            Kind::Meteors => "Find a roof of stone!",
            Kind::Earthquake => "Leave the caves, watch the ground!",
            Kind::Volcano => "Stay far from the smoke!",
            Kind::BloodMoon => "The dead are restless. Survive until dawn!",
            Kind::Superstorm => "Stay away from trees and hills!",
            Kind::Blizzard => "Find a roof and a fire!",
        };
        let _ = player.title(host, name(kind));
        let _ = player.subtitle(
            host,
            text(&format!("advice.{}", kind.name()), advice, vec![], "white"),
        );
        player.play_sound(
            host,
            "minecraft:event.raid.horn",
            SoundSource::Weather,
            40.0,
            0.7,
        );
    }
}

/// Tells players where it is, and those with the mod how it stands.
fn tell(host: &mut dyn ServerHost, active: &Active, power: f64, ticks: u64) {
    let [x, y, z] = active.at;
    let news = News {
        id: VarInt(active.id),
        kind: VarInt(active.kind.number()),
        x,
        y,
        z,
        power: power as f32,
    };
    for player in active.level.online_players(host).unwrap_or_default() {
        let Some(from) = player.entity().position(host) else {
            continue;
        };
        let (dx, dz) = (x - from[0], z - from[2]);
        let far = dx.hypot(dz);
        if active.kind.has_place() && far > TOLD * 1.3 {
            continue;
        }
        // One without the mod can't be told: the particles are for them.
        let _ = NEWS.get().map(|token| token.send(host, player, &news));
        if !ticks.is_multiple_of(20) {
            continue;
        }
        let line = if active.age < 0 {
            let seconds = Text::literal((-active.age / 20).to_string());
            text(
                "in",
                "%s in %s s",
                vec![name(active.kind), seconds],
                "white",
            )
        } else if active.kind.has_place() {
            let way = rules::wind_rose(dx, dz);
            let way = text(
                &format!("way.{way}"),
                &way.replace('_', "-"),
                vec![],
                "white",
            );
            let far = Text::literal((far as i32).to_string());
            text(
                "at",
                "%s: %s m, %s",
                vec![name(active.kind), far, way],
                "white",
            )
        } else {
            continue;
        };
        let _ = player.action_bar(host, line);
    }
}

pub fn tick(host: &mut dyn ServerHost) {
    let (ticks, mut all, stop) = {
        let mut state = lock();
        state.ticks += 1;
        let stop = std::mem::take(&mut state.stop);
        (state.ticks, std::mem::take(&mut state.all), stop)
    };
    if ticks % 1200 == 0 && all.is_empty() {
        by_chance(host);
    }
    let change = !all.is_empty() && may_change(host);
    all.retain_mut(|active| {
        active.age += 1;
        let dawn = active.kind == Kind::BloodMoon
            && active.age > 0
            && !active.level.day_time(host).is_some_and(rules::night);
        if stop || dawn || active.age >= active.kind.life() {
            end(host, active, dawn);
            return false;
        }
        let power = if active.age < 0 {
            0.0
        } else {
            rules::strength(active.kind, active.age)
        };
        if ticks % crate::client::NEWS == 0 {
            tell(host, active, power, ticks);
        }
        if active.age >= 0 {
            match active.kind {
                Kind::Tornado => tornado(host, active, power, change),
                Kind::Meteors => meteors(host, active, change),
                Kind::Earthquake => earthquake(host, active, power, change),
                Kind::Volcano => volcano(host, active, change),
                Kind::BloodMoon => blood_moon(host, active),
                Kind::Superstorm => superstorm(host, active),
                Kind::Blizzard => blizzard(host, active, power, change),
            }
        }
        true
    });
    // What a tick itself started is after what went on.
    let mut state = lock();
    all.append(&mut state.all);
    state.all = all;
}

fn by_chance(host: &mut dyn ServerHost) {
    let days = match host.game_rule(DAYS) {
        Ok(GameRuleValue::Int(days)) => days,
        _ => 3,
    };
    let Some(level) = host.level("minecraft:overworld") else {
        return;
    };
    let players: Vec<V3> = level
        .online_players(host)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|player| exposed(host, player))
        .collect();
    let seed = level.with_random(host, |r| r.next_double()).unwrap_or(1.0);
    let mut dice = Dice(seed.to_bits());
    if !rules::comes(days, dice.roll()) {
        return;
    }
    if let Some(at) = dice.pick(&players) {
        let night = level
            .day_time(host)
            .is_some_and(|time| (12_500..14_000).contains(&time.rem_euclid(24_000)));
        let kind = rules::which(night, may_change(host), &mut dice);
        start(host, level, kind, at, false);
    }
}

fn end(host: &mut dyn ServerHost, active: &Active, dawn: bool) {
    if active.weather {
        active.level.set_weather(host, 6000, 0, false, false);
    }
    if active.age < 0 {
        return;
    }
    for player in active.level.online_players(host).unwrap_or_default() {
        let Some(at) = exposed(host, player) else {
            continue;
        };
        let near = (at[0] - active.at[0]).hypot(at[2] - active.at[2]) < TOLD;
        if active.kind.has_place() && !near {
            continue;
        }
        let line = if dawn {
            text(
                "survived.dawn",
                "Dawn breaks. You survived the blood moon!",
                vec![],
                "gold",
            )
        } else {
            text("survived", "It is over. You survived!", vec![], "green")
        };
        let _ = player.action_bar(host, line);
        for name in ["root", active.kind.name()] {
            let id = player.entity().uuid(host).map(uuid_text);
            if let Some(id) = id {
                host.commands().run_command(&format!(
                    "execute as {id} run advancement grant @s only {ID}:{name}"
                ));
            }
        }
    }
}

/// A UUID as commands take it.
fn uuid_text(uuid: u128) -> String {
    let hex = format!("{uuid:032x}");
    [
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..],
    ]
    .join("-")
}

/// Moves what the wind of the tornado reaches, and tears the ground.
fn tornado(host: &mut dyn ServerHost, active: &mut Active, power: f64, change: bool) {
    let level = active.level;
    let dice = &mut active.dice;
    if !active.weather {
        active.weather = true;
        level.set_weather(host, 0, Kind::Tornado.life() as i32, true, true);
    }
    active.yaw += dice.between(-0.05, 0.05);
    let ahead = [
        active.at[0] + active.yaw.cos() * 0.17,
        active.at[1],
        active.at[2] + active.yaw.sin() * 0.17,
    ];
    if let Some(y) = ground_at(host, level, ahead) {
        // Over hills and down valleys, without a jump.
        let y = active.at[1] + (f64::from(y) - active.at[1]).clamp(-0.4, 0.4);
        active.at = [ahead[0], y, ahead[2]];
    } else {
        // The edge of the loaded world: it turns back.
        active.yaw += std::f64::consts::PI;
    }
    let foot = active.at;
    let reach = rules::REACH;
    let min = [foot[0] - reach, foot[1] - 6.0, foot[2] - reach];
    let max = [foot[0] + reach, foot[1] + rules::TALL, foot[2] + reach];
    for entity in level.entities_in(host, min, max).unwrap_or_default() {
        let (Some(at), Some(old)) = (entity.position(host), entity.velocity(host)) else {
            continue;
        };
        let rel = std::array::from_fn(|i| at[i] - foot[i]);
        let Some(wind) = rules::wind(rel, power) else {
            continue;
        };
        let player = host.living(entity).and_then(|living| living.player(host));
        if let Some(player) = player {
            // Every other tick is enough for their own game, and a roof or the ground shelters.
            let roofed = level.can_see_sky(
                host,
                [at[0], at[1] + 1.0, at[2]].map(|at| at.floor() as i32),
            ) == Some(false);
            if active.age % 2 != 0 || roofed || exposed(host, player).is_none() {
                continue;
            }
        }
        let t = if player.is_some() { 0.32 } else { 0.22 };
        let speed: V3 = std::array::from_fn(|i| old[i] + (wind[i] - old[i]) * t);
        match player {
            Some(player) => player.set_velocity(host, speed),
            None => entity.set_velocity(host, speed),
        };
    }
    active
        .debris
        .retain(|entity| entity.is_alive(host) == Some(true));
    let mut torn = Vec::new();
    for _ in 0..(power * 9.0) as u32 {
        let at = dice.around(foot, 0.0, 4.0 + 9.0 * power);
        torn.push((at[0].floor() as i32, at[2].floor() as i32));
    }
    let tops = host
        .surface_heights(level.dimension_id(), &torn, Heightmap::MotionBlocking)
        .unwrap_or_default();
    for ((x, z), top) in torn.into_iter().zip(tops) {
        let Some(top) = top.filter(|_| active.debris.len() < DEBRIS) else {
            continue;
        };
        let pos = [x, top - 1, z];
        let Some(id) = block_id(host, level, pos) else {
            continue;
        };
        if rules::looseness(&id).is_none_or(|loose| loose > power) {
            continue;
        }
        if change {
            put(host, level, pos, "minecraft:air");
        } else if !active.dice.one_in(4) {
            continue;
        }
        let at = [f64::from(x) + 0.5, f64::from(top), f64::from(z) + 0.5];
        // Leaves are blown to nothing; the rest comes down somewhere.
        let lands = change && !id.contains("leaves") && active.dice.one_in(3);
        active
            .debris
            .extend(throw(host, level, &id, at, [0.0, 0.7, 0.0], lands));
    }
    if active.age % 2 == 0 {
        let base = [foot[0], foot[1] + 1.0, foot[2]];
        particles(host, level, &CLOUD, base, [4.0, 1.0, 4.0], 0.05, 6);
        let up = active.dice.between(2.0, 30.0);
        let wide = rules::funnel(up, power) * 0.6;
        particles(
            host,
            level,
            &SMOKE,
            [foot[0], foot[1] + up, foot[2]],
            [wide, 2.0, wide],
            0.02,
            5,
        );
    }
}

fn meteors(host: &mut dyn ServerHost, active: &mut Active, change: bool) {
    let level = active.level;
    let age = active.age;
    if !matches!(active.work, Work::Meteors(_)) {
        active.work = Work::Meteors(Vec::new());
    }
    let last = age == Kind::Meteors.life() - 160;
    let mut fresh = Vec::new();
    if last || (age < Kind::Meteors.life() - 100 && active.dice.one_in(14)) {
        for player in level.online_players(host).unwrap_or_default() {
            let Some(at) = player.entity().position(host) else {
                continue;
            };
            let [low, high] = if last { [22.0, 40.0] } else { [6.0, 60.0] };
            let mut to = active.dice.around(at, low, high);
            let Some(y) = ground_at(host, level, to) else {
                continue;
            };
            to[1] = f64::from(y);
            fresh.push(rules::meteor(to, age, last, &mut active.dice));
            if fresh.len() >= 6 {
                break;
            }
        }
    }
    for meteor in &fresh {
        let falls = Falls {
            from_x: meteor.from[0],
            from_y: meteor.from[1],
            from_z: meteor.from[2],
            x: meteor.to[0],
            y: meteor.to[1],
            z: meteor.to[2],
            size: meteor.size as f32,
        };
        for player in level.online_players(host).unwrap_or_default() {
            let _ = FALLS.get().map(|token| token.send(host, player, &falls));
        }
    }
    let Work::Meteors(sky) = &mut active.work else {
        return;
    };
    sky.extend(fresh);
    let (landed, flying): (Vec<_>, Vec<_>) = std::mem::take(sky)
        .into_iter()
        .partition(|m| m.lands <= age);
    *sky = flying;
    for meteor in sky.iter() {
        let t = 1.0 - (meteor.lands - age) as f64 / rules::FLIGHT as f64;
        let at = std::array::from_fn(|i| meteor.from[i] + (meteor.to[i] - meteor.from[i]) * t);
        particles(host, level, &FLAME, at, [0.4; 3], 0.02, 4);
        particles(host, level, &SMOKE, at, [0.4; 3], 0.01, 2);
    }
    for meteor in landed {
        impact(host, level, meteor, change, &mut active.dice);
    }
}

fn impact(
    host: &mut dyn ServerHost,
    level: LevelRef,
    meteor: Meteor,
    change: bool,
    dice: &mut Dice,
) {
    let great = meteor.size >= 5.0;
    let center = [meteor.to[0], meteor.to[1] + 0.5, meteor.to[2]];
    let how = if change {
        ExplosionInteraction::Tnt
    } else {
        ExplosionInteraction::None
    };
    let _ = level.explode(
        host,
        None,
        center,
        meteor.size as f32,
        change,
        how,
        ExplosionSettings::default(),
    );
    particles(host, level, &LAVA, center, [1.0, 0.5, 1.0], 0.1, 20);
    if !change {
        return;
    }
    // The stone itself, on the floor of its crater.
    let r = (meteor.size * 0.8).ceil() as i32;
    let [mx, mz] = [meteor.to[0].floor() as i32, meteor.to[2].floor() as i32];
    let columns: Vec<(i32, i32)> = (-r..=r)
        .flat_map(|x| (-r..=r).map(move |z| (mx + x, mz + z)))
        .collect();
    let floor = ground(host, level, &columns);
    for ((x, z), y) in columns.into_iter().zip(floor) {
        let far = f64::from(x - mx).hypot(f64::from(z - mz)) / f64::from(r);
        let Some(y) = y.filter(|_| far <= 1.0) else {
            continue;
        };
        if let Some(block) = rules::meteorite(far, great, dice) {
            put(host, level, [x, y - 1, z], block);
            if great && far < 0.35 {
                put(host, level, [x, y, z], "minecraft:magma_block");
            }
        }
    }
}

fn earthquake(host: &mut dyn ServerHost, active: &mut Active, power: f64, change: bool) {
    let level = active.level;
    if matches!(active.work, Work::Nothing) {
        let all = if change {
            rules::crack(active.at, &mut active.dice)
        } else {
            Vec::new()
        };
        active.work = Work::Crack { all, next: 0 };
    }
    if active.age % 30 == 1 {
        let pitch = active.dice.between(0.4, 0.6) as f32;
        sound(
            host,
            level,
            "entity.generic.explode",
            active.at,
            6.0 * power as f32 + 0.5,
            pitch,
        );
        sound(host, level, "block.deepslate.break", active.at, 6.0, 0.5);
    }
    let around = 40.0;
    if active.age % 7 == 0 {
        let min = active.at.map(|at| at - around);
        let max = active.at.map(|at| at + around);
        for entity in level.entities_in(host, min, max).unwrap_or_default() {
            if entity.on_ground(host) != Some(true) || !active.dice.one_in(3) {
                continue;
            }
            let hop = [
                active.dice.between(-0.14, 0.14),
                0.22 * power,
                active.dice.between(-0.14, 0.14),
            ];
            match host.living(entity).and_then(|living| living.player(host)) {
                Some(player) if exposed(host, player).is_some() => {
                    player.set_velocity(host, hop);
                }
                Some(_) => {}
                None => {
                    entity.set_velocity(host, hop);
                }
            }
        }
    }
    // Stones come loose over whoever is below ground.
    if change && active.age % 10 == 0 {
        for player in level.online_players(host).unwrap_or_default() {
            let Some(at) = exposed(host, player) else {
                continue;
            };
            if (at[0] - active.at[0]).hypot(at[2] - active.at[2]) > 90.0 {
                continue;
            }
            let spot = active.dice.around(at, 0.0, 5.0).map(|at| at.floor() as i32);
            let roof = (2..9)
                .map(|up| [spot[0], spot[1] + up, spot[2]])
                .find(|pos| {
                    block_id(host, level, *pos)
                        .is_some_and(|id| id.contains("stone") || id.contains("slate"))
                });
            if let Some([x, y, z]) = roof {
                let at = [f64::from(x) + 0.5, f64::from(y) - 1.0, f64::from(z) + 0.5];
                throw(
                    host,
                    level,
                    "minecraft:cobblestone",
                    at,
                    [0.0; 3],
                    active.dice.one_in(2),
                );
            }
        }
    }
    let Work::Crack { all, next } = &mut active.work else {
        return;
    };
    // Open in the first two thirds of the quake.
    let due = (all.len() as i64 * active.age / (Kind::Earthquake.life() * 2 / 3))
        .min(all.len() as i64) as usize;
    let opening: Vec<Crack> = all[*next..due.max(*next)].to_vec();
    *next = due.max(*next);
    let columns: Vec<_> = opening.iter().map(|crack| (crack.x, crack.z)).collect();
    let tops = ground(host, level, &columns);
    for (crack, top) in opening.into_iter().zip(tops) {
        let Some(top) = top else {
            continue;
        };
        for y in (top - crack.deep..top + 1).rev() {
            put(host, level, [crack.x, y, crack.z], "minecraft:air");
        }
        if crack.deep > 18 {
            put(
                host,
                level,
                [crack.x, top - crack.deep - 1, crack.z],
                "minecraft:magma_block",
            );
        }
        let at = [
            f64::from(crack.x) + 0.5,
            f64::from(top),
            f64::from(crack.z) + 0.5,
        ];
        particles(host, level, &SMOKE, at, [0.5, 0.2, 0.5], 0.03, 2);
    }
}

fn volcano(host: &mut dyn ServerHost, active: &mut Active, change: bool) {
    let level = active.level;
    let [x0, y0, z0] = active.at.map(|at| at.floor() as i32);
    if matches!(active.work, Work::Nothing) {
        let all = if change {
            rules::volcano(&mut active.dice)
        } else {
            Vec::new()
        };
        let columns: Vec<_> = all.iter().map(|c| (x0 + c.x, z0 + c.z)).collect();
        let floor = host
            .surface_heights(level.dimension_id(), &columns, Heightmap::OceanFloor)
            .unwrap_or_else(|_| vec![None; columns.len()]);
        active.work = Work::Volcano {
            built: vec![0; all.len()],
            all,
            floor,
        };
    }
    let grown = rules::grown(active.age);
    let Work::Volcano { all, built, floor } = &mut active.work else {
        return;
    };
    // A twentieth of it each tick: all of it once a second.
    let from = (active.age % 20) as usize;
    for i in (from..all.len()).step_by(20) {
        let column = all[i];
        let Some(floor) = floor[i] else {
            continue;
        };
        let due = (f64::from(column.high) * grown) as i32;
        while built[i] < due {
            let up = built[i];
            // The lava only once the crater is done.
            let block = rules::rock(column, up, &mut active.dice);
            put(
                host,
                level,
                [x0 + column.x, floor + up, z0 + column.z],
                block,
            );
            built[i] += 1;
        }
    }
    let peak = all.iter().map(|c| c.high).max().unwrap_or(0);
    let mouth = [
        f64::from(x0) + 0.5,
        f64::from(y0) + f64::from(peak) * grown + 1.0,
        f64::from(z0) + 0.5,
    ];
    if active.age % 3 == 0 {
        particles(host, level, &SMOKE, mouth, [2.0, 1.0, 2.0], 0.06, 6);
        particles(host, level, &LAVA, mouth, [1.5, 0.3, 1.5], 0.1, 3);
    }
    if active.age % 50 == 0 {
        sound(host, level, "entity.generic.explode", mouth, 7.0, 0.5);
    }
    if grown >= 1.0 && active.age % 9 == 0 {
        // Bombs of burning rock.
        let turn = active.dice.between(0.0, std::f64::consts::TAU);
        let far = active.dice.between(0.25, 0.75);
        let motion = [
            turn.cos() * far,
            active.dice.between(0.9, 1.4),
            turn.sin() * far,
        ];
        throw(
            host,
            level,
            "minecraft:magma_block",
            [mouth[0], mouth[1] + 2.0, mouth[2]],
            motion,
            true,
        );
        particles(host, level, &FLAME, mouth, [1.0; 3], 0.2, 12);
    }
}

fn blood_moon(host: &mut dyn ServerHost, active: &mut Active) {
    if active.age % 50 != 0 {
        return;
    }
    let level = active.level;
    for player in level.online_players(host).unwrap_or_default() {
        let Some(at) = exposed(host, player) else {
            continue;
        };
        let near = level
            .entities_in(host, at.map(|at| at - 40.0), at.map(|at| at + 40.0))
            .unwrap_or_default();
        let crowd = near
            .into_iter()
            .filter(|entity| marked(host, *entity))
            .count();
        if crowd >= CROWD {
            continue;
        }
        let mut spot = active.dice.around(at, 14.0, 28.0);
        let Some(y) = ground_at(host, level, spot) else {
            continue;
        };
        // Not down in the valley under them, nor on the hill over them.
        if (f64::from(y) - at[1]).abs() > 16.0 {
            continue;
        }
        spot[1] = f64::from(y);
        let Some(kind) = active.dice.pick(&rules::MONSTERS) else {
            continue;
        };
        let Some(mob) = level.spawn_mob(host, kind, spot, SpawnReason::Event) else {
            continue;
        };
        mob.add_tag(host, MOON_TAG);
        if let Some(living) = host.living(mob) {
            for (effect, level) in [("minecraft:speed", 0), ("minecraft:strength", 0)] {
                if let Some(key) = host.effect_key(effect) {
                    living.add_effect(
                        host,
                        &ActiveEffect::new(key, 12_000, level, false, false, false),
                    );
                }
            }
        }
        if let Some(mob) = host.mob(mob) {
            let prey = host.living(player.entity());
            mob.set_target(host, prey);
        }
        particles(host, level, &SMOKE, spot, [0.3, 0.8, 0.3], 0.02, 6);
    }
}

fn marked(host: &dyn ServerHost, entity: EntityRef) -> bool {
    entity
        .tags(host)
        .is_some_and(|tags| tags.iter().any(|tag| tag == MOON_TAG))
}

/// One of the blood moon's own fell: some of them carry a treasure.
pub fn died(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    if !marked(host, entity) {
        return;
    }
    let (Some(level), Some([x, y, z])) = (entity.level(host), entity.position(host)) else {
        return;
    };
    let seed = level.with_random(host, |r| r.next_double()).unwrap_or(1.0);
    let mut dice = Dice(seed.to_bits());
    if !dice.one_in(4) {
        return;
    }
    let treasure = dice.pick(&rules::TREASURES);
    let stack = treasure.and_then(|(item, count)| {
        let key = host.item_key(&Identifier::parse(item).ok()?)?;
        ItemStack::new(key, count)
    });
    if let Some(stack) = stack {
        let _ = level.spawn_item(host, x, y + 0.5, z, stack, 10);
    }
}

fn superstorm(host: &mut dyn ServerHost, active: &mut Active) {
    let level = active.level;
    if !active.weather {
        active.weather = true;
        level.set_weather(host, 0, Kind::Superstorm.life() as i32, true, true);
    }
    if active.age % 8 != 0 {
        return;
    }
    for player in level.online_players(host).unwrap_or_default() {
        let Some(at) = player.entity().position(host) else {
            continue;
        };
        if active.dice.one_in(3) {
            let mut spot = active.dice.around(at, 7.0, 56.0);
            if let Some(y) = ground_at(host, level, spot) {
                spot[1] = f64::from(y);
                // The near ones are only light, so that nobody dies of what they can't see coming.
                let near = (spot[0] - at[0]).hypot(spot[2] - at[2]) < 12.0;
                level.strike_lightning(host, spot, near);
            }
        }
    }
    if active.age % 24 == 0 && active.dice.one_in(2) {
        let gust = active.dice.between(0.0, std::f64::consts::TAU);
        for player in level.online_players(host).unwrap_or_default() {
            let Some(at) = exposed(host, player) else {
                continue;
            };
            let head = [at[0], at[1] + 1.0, at[2]].map(|at| at.floor() as i32);
            if level.can_see_sky(host, head) == Some(true) {
                player.set_velocity(host, [gust.cos() * 0.45, 0.12, gust.sin() * 0.45]);
            }
        }
    }
}

fn blizzard(host: &mut dyn ServerHost, active: &mut Active, power: f64, change: bool) {
    let level = active.level;
    if !active.weather {
        active.weather = true;
        level.set_weather(host, 0, Kind::Blizzard.life() as i32, true, false);
    }
    for player in level.online_players(host).unwrap_or_default() {
        let Some(at) = player.entity().position(host) else {
            continue;
        };
        if change && active.dice.roll() < power * 0.9 {
            let spot = active.dice.around(at, 0.0, 26.0);
            let (x, z) = (spot[0].floor() as i32, spot[2].floor() as i32);
            if let Some(y) = host
                .surface_heights(level.dimension_id(), &[(x, z)], Heightmap::MotionBlocking)
                .ok()
                .and_then(|mut tops| tops.pop()?)
            {
                snow(host, level, [x, y, z]);
            }
        }
        if exposed(host, player).is_none() || active.age % 2 != 0 {
            continue;
        }
        let head = [at[0], at[1] + 1.0, at[2]].map(|at| at.floor() as i32);
        let living = host.living(player.entity());
        let cold = level.can_see_sky(host, head) == Some(true)
            // A torch in the hand is no fire, a campfire nearby is.
            && level.brightness(host, LightLayer::Block, head).is_none_or(|light| light < 11)
            && living.and_then(|living| living.can_freeze(host)) == Some(true);
        if cold && power > 0.3 {
            // It thaws two a tick on its own: this wins slowly, over some twenty seconds.
            let frozen = player.entity().ticks_frozen(host).unwrap_or(0);
            player
                .entity()
                .set_ticks_frozen(host, (frozen + 5).min(160));
        }
        if active.age % 40 == 0 {
            particles(
                host,
                level,
                &CLOUD,
                [at[0], at[1] + 2.0, at[2]],
                [8.0, 2.0, 8.0],
                0.1,
                12,
            );
        }
    }
}

/// One more layer of snow at `pos`, where it can lie.
fn snow(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let [x, y, z] = pos;
    let below = block_id(host, level, [x, y - 1, z]).unwrap_or_default();
    let lies = !["water", "lava", "ice", "air", "leaves", "snow"]
        .iter()
        .any(|word| below.contains(word));
    if block_id(host, level, pos).as_deref() == Some("minecraft:air") && lies {
        put(host, level, pos, "minecraft:snow");
    } else if below == "minecraft:water" {
        put(host, level, [x, y - 1, z], "minecraft:ice");
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_uuid_reads_as_commands_take_it() {
        let id = 0x01234567_89ab_cdef_0123_456789abcdef_u128;
        assert_eq!(super::uuid_text(id), "01234567-89ab-cdef-0123-456789abcdef");
    }
}
