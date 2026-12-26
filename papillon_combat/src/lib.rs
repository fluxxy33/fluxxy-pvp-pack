//! Papillon Combat Animations: melee weapons swing in six-step combos with their own animations, and
//! charged swings hit everyone in their arc.
//!
//! The hit on the entity aimed at stays the game's. The server adds the others in the arc once the
//! tick has run, each through the game's own `Player.attack`, so armour, enchantments, teams and
//! protection mods count as ever. It registers nothing: without the mod on the server only the
//! animations play.
mod pose;
mod rules;

use mod_api::*;
use rules::{Combo, Motion, Style};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

const ID: &str = "papillon_combat";
const DISCORD: &str = "https://discord.com/invite/K5HhUzF38W";
/// How far away players see the swing.
const SEEN: f64 = 64.0;
/// Entities around a player looked at for one swing: a mob farm holds hundreds.
const MOST_AROUND: usize = 128;
/// Monsters that leave you alone until you hit one, and the dragon, whose parts take its hits. The
/// arc takes the first only once they are after you.
const LEFT_ALONE: [&str; 4] = [
    "minecraft:enderman",
    "minecraft:zombified_piglin",
    "minecraft:piglin",
    "minecraft:ender_dragon",
];

/// Server to client: the player `entity` swings. For the player themselves it says which step of
/// the combo the server counted.
#[derive(PayloadCodec)]
struct Swung {
    entity: VarInt,
    style: VarInt,
    step: VarInt,
}

static SWUNG: OnceLock<ToClient<Swung>> = OnceLock::new();
static SWEEP: OnceLock<ParticleKey> = OnceLock::new();

/// The charge an attack would spend.
#[derive(Clone, Copy)]
struct Charge {
    scale: f32,
    ticker: i32,
    weapon: ItemKey,
}

#[derive(Clone, Copy)]
struct Strike {
    charge: Charge,
    /// The entity the game's own hit went to, and whether it is a living one.
    aimed: Option<(u32, bool)>,
}

#[derive(Clone, Copy, Default)]
struct Fighter {
    /// The charge at the end of the last tick, until a swing spends it.
    ready: Option<Charge>,
    /// The attack under way: the swing that goes with it comes next.
    attack: Option<Strike>,
    /// A swing, for the end of the tick.
    swing: Option<Strike>,
    combo: Combo<ItemKey>,
    /// When the last swing shown started.
    shown: Option<u64>,
    ticks: u64,
}

/// A swing on screen.
#[derive(Clone, Copy)]
struct Swing {
    style: Style,
    step: usize,
    start: u64,
}

struct Client {
    ticks: u64,
    /// The window's own player and what they hold.
    me: Option<u32>,
    weapon: Option<ItemKey>,
    combo: Combo<ItemKey>,
    swings: BTreeMap<u32, Swing>,
}

impl Client {
    const NEW: Self = Self {
        ticks: 0,
        me: None,
        weapon: None,
        combo: Combo::NEW,
        swings: BTreeMap::new(),
    };

    /// The swing of player `entity` and how far it is, from 0 to 1.
    fn swing(&self, entity: u32, partial: f32) -> Option<(Motion, f32)> {
        let swing = self.swings.get(&entity)?;
        let t = (self.ticks.saturating_sub(swing.start) as f32 + partial) / swing.style.ticks();
        (0.0..1.0)
            .contains(&t)
            .then(|| (swing.style.motion(swing.step), t))
    }

    /// Whether a swing of player `entity` would cut short the one under way.
    fn busy(&self, entity: u32) -> bool {
        self.swings
            .get(&entity)
            .is_some_and(|swing| !swing.style.over(self.ticks.saturating_sub(swing.start)))
    }
}

static FIGHTERS: Mutex<BTreeMap<u128, Fighter>> = Mutex::new(BTreeMap::new());
static CLIENT: Mutex<Client> = Mutex::new(Client::NEW);
/// The arc's own attacks are under way: they are not swings.
static STRIKING: AtomicBool = AtomicBool::new(false);

/// Never held across a call that could come back into the mod.
fn lock<T>(state: &'static Mutex<T>) -> MutexGuard<'static, T> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

fn is(host: &dyn Host, item: ItemKey, id: &str) -> bool {
    Identifier::parse(id).ok().and_then(|id| host.item_key(&id)) == Some(item)
}

fn style(host: &dyn Host, item: ItemKey) -> Option<Style> {
    let tagged = |id: &str| {
        let tag = Identifier::parse(id)
            .ok()
            .and_then(|id| host.tags().key(&id));
        tag.is_some_and(|tag| host.tags().is_in_tag(item, tag) == Some(true))
    };
    if tagged("minecraft:swords") {
        Some(Style::Sword)
    } else if tagged("minecraft:axes") {
        Some(Style::Axe)
    } else if tagged("minecraft:hoes") {
        Some(Style::Scythe)
    } else if is(host, item, "minecraft:mace") {
        Some(Style::Mace)
    } else if is(host, item, "minecraft:trident") {
        Some(Style::Trident)
    } else {
        None
    }
}

fn weapon(host: &dyn Host, player: PlayerRef) -> Option<ItemKey> {
    Some(
        host.living(player.entity())?
            .hand_item(host, Hand::Main)?
            .item(),
    )
}

fn attribute(host: &dyn Host, player: PlayerRef, id: &str, or: f64) -> f64 {
    let value = host
        .living(player.entity())
        .and_then(|living| living.attribute_value(host, id));
    value.filter(|value| value.is_finite()).unwrap_or(or)
}

/// The way `yaw` and `pitch` look.
fn ahead([yaw, pitch]: [f32; 2]) -> [f64; 3] {
    let (yaw, pitch) = (f64::from(yaw).to_radians(), f64::from(pitch).to_radians());
    [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ]
}

/// Whether the player's click goes to a block: they may be digging. Grass and flowers don't count.
fn aims_at_block(host: &dyn Host, player: PlayerRef) -> bool {
    let entity = player.entity();
    let (Some(level), Some(eye), Some(look)) = (
        player.level(host),
        entity.eye_position(host),
        entity.rotation(host),
    ) else {
        return true;
    };
    let reach = attribute(host, player, "minecraft:block_interaction_range", 4.5);
    let to = std::array::from_fn(|i| eye[i] + ahead(look)[i] * reach);
    level
        .clip(host, eye, to, ClipBlock::Collider, ClipFluid::None)
        .is_none_or(|hit| !hit.miss)
}

fn charge(host: &dyn Host, player: PlayerRef) -> Option<Charge> {
    Some(Charge {
        scale: player.attack_strength_scale(host, 0.5)?,
        ticker: player.attack_strength_ticker(host)?,
        weapon: weapon(host, player)?,
    })
}

/// Whether the arc of `player` hits `entity`: monsters, whoever is after them, and players they may
/// hurt. Never animals, villagers, pets or the mob they ride.
fn is_foe(host: &dyn Host, player: PlayerRef, entity: EntityRef) -> bool {
    let me = player.entity();
    let Some(living) = host.living(entity) else {
        return false;
    };
    if entity.is_alive(host) != Some(true) || entity.root_vehicle(host) == me.root_vehicle(host) {
        return false;
    }
    if let Some(other) = living.player(host) {
        return player.can_harm(host, other) == Some(true);
    }
    let Some(kind) = entity.kind(host) else {
        return false;
    };
    let id = kind.id(host);
    let hunts = host
        .mob(entity)
        .and_then(|mob| mob.target(host))
        .is_some_and(|t| t.id() == me.id());
    if LEFT_ALONE.contains(&id.as_str()) {
        return hunts && id != "minecraft:ender_dragon";
    }
    hunts || kind.category(host) == Some(MobCategory::Monster)
}

/// The enemies in the arc, the nearest first.
fn foes(
    host: &dyn Host,
    player: PlayerRef,
    style: Style,
    step: usize,
    aimed: Option<u32>,
) -> Option<Vec<EntityRef>> {
    let me = player.entity();
    let (eye, look) = (me.eye_position(host)?, me.rotation(host)?);
    let reach = attribute(host, player, "minecraft:entity_interaction_range", 3.0).clamp(0.0, 64.0);
    let around = player.level(host)?.entities_in(
        host,
        eye.map(|at| at - reach),
        eye.map(|at| at + reach),
    )?;
    let mut swept: Vec<(f64, EntityRef)> = around
        .into_iter()
        .filter(|entity| entity.id() != me.id() && Some(entity.id()) != aimed)
        .take(MOST_AROUND)
        .filter_map(|entity| {
            let [width, height] = entity.dimensions(host)?;
            let body = rules::Body {
                feet: entity.position(host)?,
                width,
                height,
            };
            let hit = rules::sweeps(eye, look, style.arc(step), reach, &body);
            hit.then(|| (body.distance(eye), entity))
        })
        .collect();
    swept.sort_by(|a, b| a.0.total_cmp(&b.0));
    let sight = host.living(me)?;
    let foes = swept
        .into_iter()
        .map(|(_, entity)| entity)
        .filter(|entity| {
            is_foe(host, player, *entity) && sight.has_line_of_sight(host, *entity) == Some(true)
        });
    Some(foes.take(rules::MOST_TARGETS).collect())
}

/// Shows the swing to the players around, the one who made it included.
fn show(host: &mut dyn ServerHost, level: LevelRef, me: EntityRef, style: Style, step: usize) {
    let (Some(token), Some(at)) = (SWUNG.get(), me.position(&*host)) else {
        return;
    };
    let swung = Swung {
        entity: VarInt(me.id() as i32),
        style: VarInt(style.code()),
        step: VarInt(step as i32),
    };
    for other in level.online_players(&*host).unwrap_or_default() {
        let near = other.entity().position(&*host).is_some_and(|there| {
            let square: f64 = there.iter().zip(&at).map(|(a, b)| (a - b) * (a - b)).sum();
            square <= SEEN * SEEN
        });
        if near {
            // One without the mod isn't sent it.
            let _ = token.send(host, other, &swung);
        }
    }
}

/// The sweep's arc and sound, as the game has them for its own.
fn sweep(host: &mut dyn ServerHost, level: LevelRef, me: EntityRef, style: Style, step: usize) {
    let (Some(eye), Some([yaw, _])) = (me.eye_position(&*host), me.rotation(&*host)) else {
        return;
    };
    let pitch = match style {
        Style::Sword | Style::Trident => 1.0,
        Style::Scythe => 0.9,
        Style::Axe | Style::Mace => 0.75,
    };
    let sound = "minecraft:entity.player.attack.sweep";
    level.play_sound(host, sound, eye, SoundSource::Players, 0.7, pitch);
    if style.arc(step).sideways >= 60.0
        && let Some(key) = SWEEP.get()
    {
        let way = ahead([yaw, 0.0]);
        let at = [eye[0] + way[0], eye[1] - 0.6, eye[2] + way[2]];
        let options = ParticleOptions::simple(*key);
        level.send_particles(host, &options, None, at, [way[0], 0.0, way[2]], 0.0, 0);
    }
}

/// Ends the arc's attacks however they end.
struct Striking;

impl Striking {
    fn begin() -> Self {
        STRIKING.store(true, Ordering::Relaxed);
        Self
    }
}

impl Drop for Striking {
    fn drop(&mut self) {
        STRIKING.store(false, Ordering::Relaxed);
    }
}

/// A swing. Charged, whoever is in its arc takes the same hit as the entity aimed at.
fn strike(host: &mut dyn ServerHost, level: LevelRef, player: PlayerRef, swing: Strike) {
    let me = player.entity();
    let Strike { charge, aimed } = swing;
    // The weapon that was charged, not one swapped in since.
    if me.is_alive(&*host) != Some(true)
        || player.is_spectator(&*host) != Some(false)
        || weapon(&*host, player) != Some(charge.weapon)
        || aimed.is_some_and(|(_, living)| !living)
    {
        return;
    }
    let Some(style) = style(&*host, charge.weapon) else {
        return;
    };
    let digs = aimed.is_none() && aims_at_block(&*host, player);
    let (mut combo, shown, now) = {
        let mut fighters = lock(&FIGHTERS);
        let fighter = fighters.entry(player.uuid()).or_default();
        (fighter.combo, fighter.shown, fighter.ticks)
    };
    let charged = charge.scale >= rules::CHARGED;
    // A weak one is only seen, and not over the one before it.
    if !charged && (digs || shown.is_some_and(|shown| !style.over(now.saturating_sub(shown)))) {
        return;
    }
    let step = combo.swing(charge.weapon, now);
    let made = |combo| {
        let mut fighters = lock(&FIGHTERS);
        let fighter = fighters.entry(player.uuid()).or_default();
        (fighter.combo, fighter.shown) = (combo, Some(now));
    };
    if !charged {
        made(combo);
        show(host, level, me, style, step);
        return;
    }
    let foes = foes(&*host, player, style, step, aimed.map(|(id, _)| id)).unwrap_or_default();
    // Digging is no swing, unless an enemy stands in the way of it.
    if digs && foes.is_empty() {
        return;
    }
    made(combo);
    show(host, level, me, style, step);
    // The game has its own sweep for a sword that hits.
    if aimed.is_none() || (style != Style::Sword && !foes.is_empty()) {
        sweep(host, level, me, style, step);
    }
    let Some(ticker) = player
        .attack_strength_ticker(&*host)
        .filter(|_| !foes.is_empty())
    else {
        return;
    };
    let striking = Striking::begin();
    for foe in foes {
        // The weapon may break on the way, and thorns may kill.
        if weapon(&*host, player) != Some(charge.weapon) || me.is_alive(&*host) != Some(true) {
            break;
        }
        // Every hit of the swing has the charge the swing had.
        player.set_attack_strength_ticker(host, charge.ticker);
        // One a mod protects, or that is gone, is passed over.
        let _ = player.attack(host, foe);
    }
    drop(striking);
    player.set_attack_strength_ticker(host, ticker);
}

/// The server says player `entity` swings.
fn seen(entity: u32, style: Style, step: usize) {
    let mut client = lock(&CLIENT);
    let start = client.ticks;
    if client.me == Some(entity) {
        let started = client.swings.contains_key(&entity);
        if let Some(weapon) = client.weapon.filter(|_| !started) {
            client.combo.swing(weapon, start);
        }
        client.combo.correct(step);
        // Their own swing started with the click, unless it looked like digging.
        if started {
            return;
        }
    }
    if client.busy(entity) {
        return;
    }
    client.swings.insert(entity, Swing { style, step, start });
}

#[derive(Default)]
struct PapillonCombat;

#[mod_api::horizon_mod]
impl Hooks for PapillonCombat {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for (key, label) in [
            ("body", "papillon_combat.setting.body"),
            ("hand", "papillon_combat.setting.hand"),
        ] {
            let setting = SettingSpec::toggle(key, label, true)
                .tooltip(format!("papillon_combat.setting.{key}.tooltip"));
            // A refused setting leaves the animation on.
            let _ = r.register_setting(setting);
        }
        // Either choice opens it: settings have no buttons.
        let open = "papillon_combat.setting.discord.open";
        let discord =
            SettingSpec::choice("discord", "papillon_combat.setting.discord", [open; 2], 0)
                .tooltip("papillon_combat.setting.discord.tooltip");
        let _ = r.register_setting(discord);
        let _ = SWEEP.set(r.particle_key("minecraft:sweep_attack"));
        let mut payloads = r.payload_handlers();
        // Optional: servers and clients without the mod are played as ever.
        let mut view = payloads.registrar("1").optional();
        let swung = view.play_to_client_typed::<Swung>(
            PayloadId("papillon_combat:swung".into()),
            |swung, _| {
                let style = Style::from_code(swung.style.0);
                if let (Some(style), Ok(entity)) = (style, u32::try_from(swung.entity.0)) {
                    let step = usize::try_from(swung.step.0).unwrap_or(0) % rules::STEPS;
                    seen(entity, style, step);
                }
                Ok(())
            },
        );
        let _ = SWUNG.set(swung);
    }

    /// The game's hit, before it spends the charge. A sweep asks about its victims here too, after:
    /// the first of a swing is the one aimed at.
    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        if STRIKING.load(Ordering::Relaxed) {
            return Flow::Continue;
        }
        let host: &dyn Host = &*host;
        let Some(player) = host.acting_player() else {
            return Flow::Continue;
        };
        let (Some(charge), Ok(id)) = (charge(host, player), u32::try_from(event.entity)) else {
            return Flow::Continue;
        };
        let living = host
            .entity(id)
            .and_then(|entity| host.living(entity))
            .is_some();
        let mut fighters = lock(&FIGHTERS);
        let fighter = fighters.entry(player.uuid()).or_default();
        fighter.attack.get_or_insert(Strike {
            charge,
            aimed: Some((id, living)),
        });
        Flow::Continue
    }

    /// The swing itself, whether it hit or not.
    fn player_attack_cooldown_reset(
        &self,
        _: &mut dyn ServerHost,
        event: &mut PlayerAttackCooldownResetEvent<'_>,
    ) {
        let mut fighters = lock(&FIGHTERS);
        let Some(fighter) = fighters.get_mut(&event.player) else {
            return;
        };
        let missed = fighter.ready.take().map(|charge| Strike {
            charge,
            aimed: None,
        });
        let strike = fighter.attack.take().or(missed);
        if fighter.swing.is_none() {
            fighter.swing = strike;
        }
    }

    /// The arc's own hits don't sweep on top.
    fn sweep_attack(&self, host: HostSide, event: &mut SweepAttackEvent<'_>) -> Flow {
        if matches!(host, HostSide::Server(_)) && STRIKING.load(Ordering::Relaxed) {
            event.sweeping = false;
        }
        Flow::Continue
    }

    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        let HostSide::Server(host) = host else {
            return;
        };
        for player in event.level.online_players(&*host).unwrap_or_default() {
            let swing = {
                let mut fighters = lock(&FIGHTERS);
                let fighter = fighters.entry(player.uuid()).or_default();
                fighter.ticks += 1;
                fighter.attack = None;
                fighter.swing.take()
            };
            if let Some(swing) = swing {
                strike(host, event.level, player, swing);
            }
            let ready = charge(&*host, player);
            lock(&FIGHTERS).entry(player.uuid()).or_default().ready = ready;
        }
    }

    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        lock(&FIGHTERS).remove(&event.player);
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        let host: &dyn ClientHost = &*host;
        let player = host.local_player();
        let held = player.and_then(|player| weapon(host, player));
        let mut client = lock(&CLIENT);
        client.ticks += 1;
        client.me = player.map(|player| player.entity().id());
        if client.weapon != held {
            client.weapon = held;
            if let Some(me) = client.me {
                client.swings.remove(&me);
            }
        }
        let now = client.ticks;
        client
            .swings
            .retain(|_, swing| now.saturating_sub(swing.start) as f32 <= swing.style.ticks());
    }

    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        *lock(&CLIENT) = Client::NEW;
    }

    /// A click to attack: the player's own swing starts at once, as the game's does.
    fn client_attack_target(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientAttackTargetEvent<'_>,
    ) -> Flow {
        let host: &dyn ClientHost = &*host;
        let Some(player) = host.local_player() else {
            return Flow::Continue;
        };
        let held = weapon(host, player);
        let digs = event.targets.is_empty() && aims_at_block(host, player);
        let style = held.filter(|_| !digs).and_then(|held| style(host, held));
        let me = player.entity().id();
        let mut client = lock(&CLIENT);
        let (Some(held), Some(style)) = (held, style) else {
            client.swings.remove(&me);
            return Flow::Continue;
        };
        // Charged or not: what a weak hit does stays the game's.
        if !client.busy(me) {
            let start = client.ticks;
            let step = client.combo.swing(held, start);
            client.swings.insert(me, Swing { style, step, start });
        }
        Flow::Continue
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut SettingChangedEvent<'_>) {
        if event.key == "discord" {
            host.open_url(DISCORD);
        }
    }

    fn set_player_pose(&self, host: &dyn ClientHost, event: &mut SetPlayerPoseEvent<'_>) {
        let swing = lock(&CLIENT).swing(event.player.id, event.player.partial);
        let Some((motion, t)) = swing else {
            return;
        };
        if event.player.death_time > 0 || !host.on(ID) || !host.setting_bool("body").unwrap_or(true)
        {
            return;
        }
        let left = event.player_ref.entity().main_arm(host) == Some(MainHand::Left);
        use HumanoidPart::{Body, Head, LeftArm, LeftLeg, RightArm, RightLeg};
        let sides = [RightArm, LeftArm, RightLeg, LeftLeg];
        let [arm, other_arm, leg, other_leg] = if left {
            [LeftArm, RightArm, LeftLeg, RightLeg]
        } else {
            sides
        };
        let limb = |part| {
            let pose = event.pose.get(part).unwrap_or(PartPose::ZERO);
            pose::Limb {
                at: [pose.x, pose.y, pose.z],
                turn: [pose.x_rot, pose.y_rot, pose.z_rot],
            }
        };
        let game = pose::Body {
            head: limb(Head),
            chest: limb(Body),
            arm: limb(arm),
            other_arm: limb(other_arm),
            leg: limb(leg),
            other_leg: limb(other_leg),
        };
        let (body, elbow, bow) = pose::body(motion, t, left, &game);
        for (part, limb) in [
            (Head, body.head),
            (Body, body.chest),
            (arm, body.arm),
            (other_arm, body.other_arm),
            (leg, body.leg),
            (other_leg, body.other_leg),
        ] {
            // Its scale stays: a baby's or another mod's.
            let mut pose = event.pose.get(part).unwrap_or(PartPose::ZERO);
            [pose.x, pose.y, pose.z] = limb.at;
            [pose.x_rot, pose.y_rot, pose.z_rot] = limb.turn;
            let _ = event.pose.set(part, pose);
        }
        let _ = event.pose.set_bend(arm, 0.0, elbow);
        let _ = event.pose.set_bend(Body, 0.0, bow);
        let (turn, up) = pose::whole(motion, t, left);
        if (turn, up) != (0.0, 0.0) {
            let mut root = event.pose.root().unwrap_or(PartPose::ZERO);
            root.y_rot += turn;
            root.y -= up;
            let _ = event.pose.set_root(root);
        }
    }

    fn render_hand(&self, host: &dyn ClientHost, event: &mut RenderHandEvent<'_, '_>) -> Flow {
        let render = &mut *event.render;
        if render.hand != Hand::Main || render.stack.is_none() {
            return Flow::Continue;
        }
        let Ok(me) = u32::try_from(render.player_entity_id) else {
            return Flow::Continue;
        };
        let swing = lock(&CLIENT).swing(me, render.partial);
        let (Some((motion, t)), Some(player)) = (swing, host.local_player()) else {
            return Flow::Continue;
        };
        // An item in use is held another way: a trident drawn back.
        let uses = host
            .living(player.entity())
            .and_then(|living| living.used_item_hand(host));
        if uses == Some(Hand::Main) || !host.on(ID) || !host.setting_bool("hand").unwrap_or(true) {
            return Flow::Continue;
        }
        let left = player.entity().main_arm(host) == Some(MainHand::Left);
        let (shift, turn) = pose::view(motion, t, left, render.swing, render.equip);
        (render.translation, render.rotation) = (shift, turn);
        Flow::Continue
    }
}

#[cfg(test)]
mod world_tests;
