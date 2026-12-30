//! The forms players have, the one they are in, and what it gives them.
use crate::rules::{self, Gift, Power};
use crate::{FLYING, FORMS, Forms, ID, IGNORED, PLAYERS, POWERS, START};
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Ticks between two givings of a form's effects, and how long each lasts.
const GIVES: u64 = 40;
const LASTS: i32 = 320;
/// Ticks mobs remember who hit one of them.
const ANGRY: u64 = 400;

/// The forms a player has, and the one they are in.
pub static PLAYER: AttachmentType<Compound> = AttachmentType {
    namespace: ID,
    name: "forms",
    default: Compound::new,
    codec: Some(AttachmentCodec {
        encode: |data| Ok(data.clone()),
        decode: |data| Ok(data.clone()),
    }),
    copy_on_death: true,
    sync: false,
};

/// Mojang's value of a skin and its signature.
type Skin = (String, Option<String>);

#[derive(Clone, Debug, PartialEq)]
pub enum Wish {
    /// To be this kind; empty to be oneself.
    Become(String),
    Power,
    /// The client is there and asks what it may be.
    Forms,
}

struct State {
    ticks: u64,
    wishes: Vec<(u128, Wish)>,
    /// Who is in a form now.
    forms: BTreeMap<u128, String>,
    /// When each player may use each power again.
    rest: BTreeMap<(u128, &'static str), u64>,
    /// Who hit a mob, and until when mobs mind.
    angry: BTreeMap<u32, u64>,
    /// The own skin of those who wear another player's. The game doesn't tell the world owner's
    /// apart from one a mod set, so it is kept before.
    own: BTreeMap<u128, Option<Skin>>,
    /// Players just back in the world, to put in their form.
    back: Vec<u128>,
    /// The rule by which mobs leave forms alone.
    ignored: bool,
}

static STATE: Mutex<State> = Mutex::new(State {
    ticks: 0,
    wishes: Vec::new(),
    forms: BTreeMap::new(),
    rest: BTreeMap::new(),
    angry: BTreeMap::new(),
    own: BTreeMap::new(),
    back: Vec::new(),
    ignored: true,
});

fn lock() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn clear() {
    let mut state = lock();
    state.wishes.clear();
    state.forms.clear();
    state.rest.clear();
    state.angry.clear();
    state.own.clear();
    state.back.clear();
}

pub fn wish(player: u128, wish: Wish) {
    let mut state = lock();
    // No one clicks so often.
    if state.wishes.len() < 256 {
        state.wishes.push((player, wish));
    }
}

pub fn back(player: u128) {
    lock().back.push(player);
}

pub fn left(player: u128) {
    let mut state = lock();
    state.forms.remove(&player);
    state.own.remove(&player);
    state.rest.retain(|(whose, _), _| *whose != player);
}

fn on(host: &dyn ServerHost, rule: &str) -> bool {
    matches!(host.game_rule(rule), Ok(GameRuleValue::Bool(true)))
}

fn string(tag: &Tag) -> Option<String> {
    match tag {
        Tag::String(text) => text.to_string().ok(),
        _ => None,
    }
}

fn data(host: &mut dyn ServerHost, player: u128) -> Compound {
    let data = PLAYER.get_existing(host, Holder::Player(player));
    data.ok().flatten().unwrap_or_default()
}

/// The forms won, and the one the player was in.
fn saved(host: &mut dyn ServerHost, player: u128) -> (Vec<String>, String) {
    let data = data(host, player);
    let won = match data.get(&"won".into()) {
        Some(Tag::List(list)) => list.as_slice().iter().filter_map(string).collect(),
        _ => Vec::new(),
    };
    let now = data.get(&"now".into()).and_then(string);
    (won, now.unwrap_or_default())
}

fn save(host: &mut dyn ServerHost, player: u128, won: &[String], now: &str) {
    let won: Vec<Tag> = won.iter().map(|kind| Tag::String(kind.as_str().into())).collect();
    let mut data = data(host, player);
    data.insert("won".into(), Tag::List(won));
    data.insert("now".into(), Tag::String(now.into()));
    // A player who left has nothing to keep.
    let _ = PLAYER.set(host, Holder::Player(player), data);
}

/// Where the skin of a player who was killed is kept.
fn skin_keys(who: u128) -> [String; 2] {
    [format!("skin {who:032x}"), format!("signature {who:032x}")]
}

fn save_skin(host: &mut dyn ServerHost, player: u128, who: u128, skin: Option<Skin>) {
    let mut data = data(host, player);
    let (value, signature) = skin.map_or((None, None), |(value, by)| (Some(value), by));
    for (key, what) in skin_keys(who).into_iter().zip([value, signature]) {
        match what {
            Some(what) => data.insert(key.as_str().into(), Tag::String(what.as_str().into())),
            None => data.remove(&key.as_str().into()),
        };
    }
    let _ = PLAYER.set(host, Holder::Player(player), data);
}

fn saved_skin(host: &mut dyn ServerHost, player: u128, who: u128) -> Option<Skin> {
    let data = data(host, player);
    let [value, signature] = skin_keys(who).map(|key| data.get(&key.as_str().into()).and_then(string));
    Some((value?, signature))
}

/// The skin a player joined with, whoever they look like now.
fn own_skin(host: &dyn ServerHost, player: u128) -> Option<Skin> {
    if let Some(own) = lock().own.get(&player) {
        return own.clone();
    }
    let has = host.profile_by_uuid(player)?.properties;
    let skin = has.into_iter().find(|it| it.name == "textures")?;
    Some((skin.value, skin.signature))
}

/// Gives a player the skin and the name tag of another, or their own back.
fn look_like(host: &mut dyn ServerHost, player: PlayerRef, kind: &str) {
    let uuid = player.uuid();
    let (skin, name) = if let Some((who, name)) = rules::person(kind) {
        let own = own_skin(host, uuid);
        lock().own.insert(uuid, own);
        (saved_skin(host, uuid, who), Some(name))
    } else if let Some(own) = lock().own.remove(&uuid) {
        (own, None)
    } else {
        return;
    };
    // None at all is the game's default skin.
    let (value, signature) = skin.unwrap_or_default();
    player.set_profile_property(host, "textures", &value, signature.as_deref());
    // A name the game refuses leaves their own.
    let _ = player.set_profile_name(host, name);
    player.apply_skin(host);
}

/// Whether a kind is a mob one can be.
fn is_form(host: &dyn Host, kind: &str) -> bool {
    !rules::never(kind)
        && host
            .entity_type_default_attribute(kind, "minecraft:max_health")
            .is_some()
}

/// What a player may be: all in creative, else what they won.
fn may_be(host: &mut dyn ServerHost, player: PlayerRef) -> Vec<String> {
    let players = on(host, PLAYERS);
    let (mut won, _) = saved(host, player.uuid());
    won.retain(|kind| players || rules::person(kind).is_none());
    if player.is_creative(host) == Some(true) || on(host, START) {
        won.retain(|kind| rules::person(kind).is_some());
        let host = &*host;
        let kinds = host.entity_type_keys().into_iter().map(|kind| kind.id(host));
        won.extend(kinds.filter(|kind| is_form(host, kind)));
    }
    won
}

fn tell(host: &mut dyn ServerHost, player: PlayerRef, open: bool) {
    let list = Forms {
        may: may_be(host, player),
        now: lock().forms.get(&player.uuid()).cloned().unwrap_or_default(),
        open,
    };
    // Players without the mod have no use for it.
    let _ = FORMS.get().map(|token| token.send(host, player, &list));
}

fn kind_name(kind: &str) -> Text {
    Text::translate(format!("entity.minecraft.{}", rules::name(kind)), vec![])
}

fn say(host: &mut dyn ServerHost, player: PlayerRef, key: &str, fallback: &str, with: Vec<Text>) {
    let text = Text::translate_with_fallback(format!("{ID}.message.{key}"), fallback, with);
    let _ = player.action_bar(host, text);
}

fn player_of(host: &dyn ServerHost, entity: u32) -> Option<PlayerRef> {
    host.living(host.entity(entity)?)?.player(host)
}

/// A mob or a player died by a player's hand: they may be it from now on.
pub fn killed(host: &mut dyn ServerHost, by: i32, entity: u32, kind: &str) {
    let by = u32::try_from(by).ok().filter(|by| *by != entity);
    let Some(player) = by.and_then(|by| player_of(host, by)) else {
        return;
    };
    let (kind, name) = if kind == "minecraft:player" {
        let dead = player_of(host, entity).filter(|_| on(host, PLAYERS));
        let Some((who, name)) = dead.and_then(|dead| Some((dead.uuid(), dead.name(host)?))) else {
            return;
        };
        // Whoever they look like, it is them. A new skin takes the place of the one they had.
        let skin = own_skin(host, who);
        save_skin(host, player.uuid(), who, skin);
        (rules::person_form(who, &name), Text::literal(name))
    } else if is_form(host, kind) {
        (kind.to_owned(), kind_name(kind))
    } else {
        return;
    };
    let (mut won, now) = saved(host, player.uuid());
    let new = rules::win(&mut won, &kind);
    save(host, player.uuid(), &won, &now);
    if !new {
        return;
    }
    tell(host, player, false);
    say(host, player, "won", "New form: %s", vec![name]);
    let me = player.entity();
    me.play_bound_sound(
        host,
        "minecraft:block.amethyst_block.chime",
        SoundSource::Players,
        1.0,
        0.8,
    );
}

fn size_of(host: &dyn Host, kind: &str) -> Option<[f32; 3]> {
    let size = host.entity_type_dimensions(kind)?;
    Some([size.width, size.height, size.eye_height])
}

fn modifier(name: &str, amount: f64) -> Option<AttributeModifier> {
    let id = Identifier::parse(&format!("{ID}:{name}")).ok()?;
    Some(AttributeModifier::new(id, amount, AttributeOperation::AddValue))
}

const HEALTH: &str = "minecraft:max_health";
const STRENGTH: &str = "minecraft:attack_damage";

/// Gives the health and strength of `kind`, or takes back those of the last form.
fn strength(host: &mut dyn ServerHost, player: PlayerRef, kind: Option<&str>) {
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let share = living.health(host).zip(living.max_health(host));
    for (attribute, own) in [(HEALTH, 20.0), (STRENGTH, 1.0)] {
        let Some(modifier) = kind
            .and_then(|kind| host.entity_type_default_attribute(kind, attribute))
            // A fist is never weaker for it.
            .map(|has| if attribute == STRENGTH { has.max(own) } else { has })
            .and_then(|has| modifier("form", has - own))
        else {
            if let Some(gone) = modifier("form", 0.0) {
                living.remove_attribute_modifier(host, attribute, &gone.id);
            }
            continue;
        };
        living.replace_attribute_modifier(host, attribute, modifier, ModifierLifetime::Transient);
    }
    if let Some(((now, most), next)) = share.zip(living.max_health(host))
        // The dead stay dead.
        && now > 0.0
    {
        living.set_health(host, rules::share(now, most, next));
    }
}

fn flight(host: &mut dyn ServerHost, player: PlayerRef, flies: bool) {
    let free = player.is_creative(host) == Some(true) || player.is_spectator(host) == Some(true);
    if let Some(mut can) = player.abilities(host).filter(|can| !free && can.may_fly != flies) {
        can.may_fly = flies;
        can.flying &= flies;
        player.set_abilities(host, can);
    }
}

/// The effects of each gift. They run out by themselves, so nothing is left if the mod goes.
fn effects(gift: Gift) -> &'static [(&'static str, i32)] {
    match gift {
        Gift::Swim => &[("water_breathing", 0), ("dolphins_grace", 0)],
        Gift::Fireproof => &[("fire_resistance", 0)],
        Gift::Leap => &[("jump_boost", 2)],
        Gift::Fast => &[("speed", 1)],
        Gift::NightSight => &[("night_vision", 0)],
        Gift::Fly | Gift::Light | Gift::Climb => &[],
    }
}

fn give(host: &mut dyn ServerHost, player: PlayerRef, kind: &str) {
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    for gift in Gift::ALL.into_iter().filter(|gift| gift.of(kind)) {
        for (name, level) in effects(gift) {
            if let Some(key) = host.effect_key(&format!("minecraft:{name}")) {
                let effect = ActiveEffect::new(key, LASTS, *level, true, false, false);
                living.add_effect(host, &effect);
            }
        }
    }
}

fn take_back(host: &mut dyn ServerHost, player: PlayerRef, kind: &str) {
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    for gift in Gift::ALL.into_iter().filter(|gift| gift.of(kind)) {
        for (name, _) in effects(gift) {
            let Some(key) = host.effect_key(&format!("minecraft:{name}")) else {
                continue;
            };
            // Only what this mod gave: a potion lasts longer or shows.
            let ours = living
                .effect(host, key)
                .is_some_and(|has| has.ambient && has.duration <= LASTS);
            if ours {
                living.remove_effect(host, key);
            }
        }
    }
}

/// Puts a player in a form, or back in their own. Says no where there is no room for it.
fn become_it(host: &mut dyn ServerHost, player: PlayerRef, kind: &str) -> bool {
    let me = player.entity();
    let uuid = player.uuid();
    let next = (!kind.is_empty()).then_some(kind);
    let size = next.and_then(|kind| size_of(host, kind));
    if let (Some([wide, high, _]), Some([x, y, z]), Some(level)) =
        (size, me.position(host), player.level(host))
    {
        let half = f64::from(wide) / 2.0 - 0.01;
        let top = y + f64::from(high) - 0.01;
        let room = [x - half, y + 0.01, z - half, x + half, top, z + half];
        if level.has_collisions(host, room) == Some(true) {
            say(host, player, "no_room", "Not enough room here", vec![]);
            return false;
        }
    }
    let shown = next.and_then(|kind| {
        let mut all = host.entity_type_keys().into_iter();
        all.find(|key| key.id(host) == kind)
    });
    // A player's form needs no other body.
    let mob = next.is_some_and(|kind| rules::person(kind).is_none());
    if mob != shown.is_some() || me.set_disguise(host, shown).is_err() {
        return false;
    }
    let was = {
        let mut state = lock();
        match next {
            Some(kind) => state.forms.insert(uuid, kind.to_owned()),
            None => state.forms.remove(&uuid),
        }
    };
    if let Some(was) = was {
        take_back(host, player, &was);
    }
    crate::sizes(me.id(), size);
    crate::is(me.id(), kind);
    me.refresh_dimensions(host);
    look_like(host, player, kind);
    strength(host, player, next);
    let flies = next.is_some_and(|kind| Gift::Fly.of(kind)) && on(host, FLYING);
    flight(host, player, flies);
    if let Some(kind) = next {
        give(host, player, kind);
    }
    true
}

fn puff(host: &mut dyn ServerHost, player: PlayerRef, kind: &str) {
    let me = player.entity();
    let (Some([x, y, z]), Some(level)) = (me.position(host), player.level(host)) else {
        return;
    };
    if let Some(cloud) = crate::POOF.get().copied() {
        let cloud = ParticleOptions::simple(cloud);
        let at = [x, y + 0.7, z];
        level.send_particles(host, &cloud, None, at, [0.4, 0.5, 0.4], 0.05, 25);
    }
    let from = SoundSource::Players;
    me.play_bound_sound(host, "minecraft:entity.illusioner.mirror_move", from, 0.7, 1.2);
    if !kind.is_empty() && rules::person(kind).is_none() {
        me.play_bound_sound(host, &rules::voice(kind), from, 1.0, 1.0);
    }
}

fn run(host: &mut dyn ServerHost, me: EntityRef, line: &str) {
    me.run_command_silent(host, line, PermissionLevel::Gamemasters);
}

/// Throws `what` where the player looks, `fast` blocks a tick.
fn shoot(host: &mut dyn ServerHost, me: EntityRef, what: &str, fast: f64, more: &str) {
    let Some([x, y, z]) = me.view_vector(host).map(|way| way.map(|v| v * fast)) else {
        return;
    };
    let line = format!(
        "execute anchored eyes run summon minecraft:{what} ^ ^ ^1.6 {{Motion:[{x:.4}d,{y:.4}d,{z:.4}d]{more}}}"
    );
    run(host, me, &line);
}

/// Uses the power of `kind`; its voice when it has none.
fn power(host: &mut dyn ServerHost, player: PlayerRef, kind: &str) {
    let me = player.entity();
    let uuid = player.uuid();
    let from = SoundSource::Players;
    let ticks = lock().ticks;
    let power = Power::of(kind).filter(|_| on(host, POWERS));
    let which = (uuid, power.map_or("voice", Power::key));
    if lock().rest.get(&which).is_some_and(|until| ticks < *until) {
        return;
    }
    let rest = power.map_or(10, Power::rest);
    lock().rest.insert(which, ticks + rest);
    let Some(power) = power else {
        me.play_bound_sound(host, &rules::voice(kind), from, 1.0, 1.0);
        return;
    };
    let (Some(at), Some(level)) = (me.position(host), player.level(host)) else {
        return;
    };
    let sound = match power {
        Power::Explode => {
            let how = ExplosionInteraction::Mob;
            let middle = [at[0], at[1] + 0.8, at[2]];
            let _ = level.explode(
                host,
                Some(me),
                middle,
                3.0,
                false,
                how,
                ExplosionSettings::default(),
            );
            return;
        }
        Power::Teleport => {
            let Some(hit) = me.pick(host, 48.0).filter(|hit| !hit.miss) else {
                return;
            };
            let [bx, by, bz] = hit.block;
            let free = |up: i32| {
                [0, 1, 2].iter().all(|more| {
                    let y = f64::from(by + up + more);
                    let (x, z) = (f64::from(bx), f64::from(bz));
                    let cell = [x + 0.2, y + 0.01, z + 0.2, x + 0.8, y + 0.9, z + 0.8];
                    level.has_collisions(host, cell) == Some(false)
                })
            };
            // On the block looked at, or on the top of its wall when that is near.
            let Some(up) = (1..=3).find(|up| free(*up)) else {
                return;
            };
            let to = [f64::from(bx) + 0.5, f64::from(by + up), f64::from(bz) + 0.5];
            me.teleport_to(host, to, None);
            me.reset_fall_distance(host);
            "entity.enderman.teleport"
        }
        Power::SmallFireball => {
            shoot(host, me, "small_fireball", 0.9, ",acceleration_power:0.1d");
            "entity.blaze.shoot"
        }
        Power::Fireball => {
            shoot(
                host,
                me,
                "fireball",
                0.9,
                ",acceleration_power:0.1d,ExplosionPower:1b",
            );
            "entity.ghast.shoot"
        }
        Power::WitherSkull => {
            shoot(host, me, "wither_skull", 0.9, ",acceleration_power:0.1d");
            "entity.wither.shoot"
        }
        Power::Arrow => {
            shoot(host, me, "arrow", 2.2, ",damage:2.5d,pickup:0b");
            "entity.skeleton.shoot"
        }
        Power::Snowball => {
            shoot(host, me, "snowball", 1.5, "");
            "entity.snow_golem.shoot"
        }
        Power::WindCharge => {
            shoot(host, me, "wind_charge", 1.2, "");
            "entity.breeze.shoot"
        }
        Power::Spit => {
            shoot(host, me, "llama_spit", 1.5, "");
            "entity.llama.spit"
        }
        Power::Fangs => {
            for n in 1..=8 {
                let far = f64::from(n) * 1.25 + 0.5;
                let line = format!(
                    "execute rotated ~ 0 run summon minecraft:evoker_fangs ^ ^ ^{far} {{Warmup:{n}}}"
                );
                run(host, me, &line);
            }
            "entity.evoker.cast_spell"
        }
        Power::SonicBoom => {
            run(host, me, &format!("tag @s add {ID}_self"));
            for n in 1..=15 {
                let there = format!("execute anchored eyes positioned ^ ^ ^{n}");
                run(host, me, &format!("{there} run particle minecraft:sonic_boom ~ ~ ~"));
                run(
                    host,
                    me,
                    &format!(
                        "{there} as @e[distance=..2,tag=!{ID}_self,type=!item] run damage @s 10 minecraft:sonic_boom by @p[tag={ID}_self]"
                    ),
                );
            }
            run(host, me, &format!("tag @s remove {ID}_self"));
            "entity.warden.sonic_boom"
        }
        Power::LayEgg => {
            run(
                host,
                me,
                "summon minecraft:item ~ ~0.2 ~ {Item:{id:\"minecraft:egg\",count:1},PickupDelay:20s}",
            );
            "entity.chicken.egg"
        }
    };
    me.play_bound_sound(host, &format!("minecraft:{sound}"), from, 1.0, 1.0);
}

/// Whether falls spare this player.
pub fn is_light(entity: u32) -> bool {
    crate::form(entity).is_some_and(|kind| Gift::Light.of(&kind))
}

/// Whether this player blows up at will.
pub fn explodes(entity: u32) -> bool {
    crate::form(entity).is_some_and(|kind| Power::of(&kind) == Some(Power::Explode))
}

/// A mob was hit: mobs now know who did it.
pub fn hit(by: i32) {
    if let Ok(by) = u32::try_from(by) {
        let mut state = lock();
        let until = state.ticks + ANGRY;
        state.angry.insert(by, until);
    }
}

/// Whether mobs take this player for one of their own.
pub fn unseen(entity: u32) -> bool {
    let state = lock();
    state.ignored && !state.angry.contains_key(&entity) && crate::form(entity).is_some()
}

pub fn died(host: &mut dyn ServerHost, player: u128) {
    let Some(player) = host.player(player) else {
        return;
    };
    let (won, _) = saved(host, player.uuid());
    save(host, player.uuid(), &won, "");
    become_it(host, player, "");
    tell(host, player, false);
}

pub fn tick(host: &mut dyn ServerHost) {
    let (ticks, wishes, back) = {
        let mut state = lock();
        state.ticks += 1;
        let ticks = state.ticks;
        state.angry.retain(|_, until| ticks <= *until);
        (
            ticks,
            std::mem::take(&mut state.wishes),
            std::mem::take(&mut state.back),
        )
    };
    for uuid in back {
        if let Some(player) = host.player(uuid) {
            let (_, now) = saved(host, uuid);
            // Flight is saved with a player: one who left as a bird and comes back as nothing.
            let gone = rules::person(&now).is_some() && !on(host, PLAYERS);
            if now.is_empty() || gone || !become_it(host, player, &now) {
                flight(host, player, false);
            }
            tell(host, player, false);
        }
    }
    for (uuid, wish) in wishes {
        let Some(player) = host.player(uuid) else {
            continue;
        };
        let free = player.is_spectator(host) != Some(true)
            && player.entity().is_alive(host) == Some(true);
        match wish {
            Wish::Forms => tell(host, player, true),
            Wish::Become(kind) if free => {
                if !kind.is_empty() && !may_be(host, player).contains(&kind) {
                    continue;
                }
                if become_it(host, player, &kind) {
                    let (won, _) = saved(host, uuid);
                    save(host, uuid, &won, &kind);
                    puff(host, player, &kind);
                }
                tell(host, player, false);
            }
            Wish::Power if free => {
                let kind = lock().forms.get(&uuid).cloned();
                match kind {
                    Some(kind) if rules::person(&kind).is_some() => {
                        say(host, player, "no_power", "This form has no power", vec![]);
                    }
                    Some(kind) => power(host, player, &kind),
                    None => say(host, player, "human", "Take a form first", vec![]),
                }
            }
            _ => {}
        }
    }
    if ticks.is_multiple_of(GIVES) {
        let ignored = on(host, IGNORED);
        lock().ignored = ignored;
        let forms: Vec<_> = lock().forms.clone().into_iter().collect();
        for (uuid, kind) in forms {
            if let Some(player) = host.player(uuid) {
                give(host, player, &kind);
                let flies = Gift::Fly.of(&kind) && on(host, FLYING);
                flight(host, player, flies);
            }
        }
    }
}
