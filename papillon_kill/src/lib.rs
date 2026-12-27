//! Papillon Kill Animations: the player you kill plays one of 44 animations, at random, and so do you
//! when you die.
//!
//! Drawn on this window alone, from what any server tells it: nothing is sent and nothing about the
//! fight changes. While the game shows the dead body, that body is posed. A server may take it away
//! at once (most PvP ones do), and the game does after a second: a glowing shape of it goes on.
mod body;
mod moves;
mod show;

use body::{AT_REST, Body, Part, Parts};
use mod_api::*;
use moves::{ALL, Move, ease};
use show::{Bit, Way};
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

const ID: &str = "papillon_kill";
const COMMAND: &str = "papillonkill";
const DISCORD: &str = "https://discord.com/invite/K5HhUzF38W";
/// An animation, in ticks.
const LENGTH: f32 = 60.0;
/// The ticks each beat of `show` lasts.
const BEAT: u64 = 2;
/// A death this many ticks after your last hit the server took is your kill, as the game counts it.
const CREDIT: u64 = 100;
/// So is a player who is gone this soon after it: how servers that show no death take the loser away.
const GONE: u64 = 60;
/// Further than a pearl thrown in a fight goes: the server took them away.
const TAKEN: f64 = 24.0;
/// Ticks an explosion you set off has to hurt someone: the way to the server and back.
const FUSE: u64 = 20;
/// The entity event of a totem of undying that saves its holder.
const TOTEM: u8 = 35;
/// Ticks after it in which nothing counts as their death: what the server says of the blow comes with it.
const SAVED: u64 = 5;
/// As far as a respawn anchor's or an end crystal's explosion hurts.
const BLAST: f64 = 12.0;
/// Going further than this in a tick is a teleport: whoever is gone then was left behind.
const TELEPORT: f64 = 8.0;
/// A block, in the model's texels: players are drawn a little smaller than their model.
const BLOCK: f32 = 16.0 / 0.9375;

/// A player hit by this window's.
#[derive(Clone, Copy, Debug)]
struct Hit {
    tick: u64,
    at: [f64; 3],
    yaw: f32,
    look: Look,
}

/// What a server shows of another player, to tell a death it hides. It shows neither their health
/// nor their armour to a mod.
#[derive(Clone, Copy, Debug, Default)]
struct Look {
    spectator: bool,
    invisible: bool,
}

impl Look {
    fn at(host: &dyn ClientHost, entity: EntityRef) -> Self {
        let mode = || {
            let name = entity.name(host)?;
            let tab = host.client_session().client_tab_list()?;
            let entry = tab.entries.iter().find(|entry| entry.name == name)?;
            Some(entry.game_mode)
        };
        Self {
            spectator: mode() == Some(GameMode::Spectator),
            invisible: host
                .client_entity_flags(entity)
                .is_some_and(|flags| flags.invisible),
        }
    }

    /// Whether someone who looked like `self` when you hit them and now looks like `now` has died
    /// since, though the server keeps them alive: a spectator, hidden, or taken `moved` blocks away.
    fn died(self, now: Self, moved: f64) -> bool {
        now.spectator && !self.spectator || now.invisible && !self.invisible || moved > TAKEN
    }
}

#[derive(Clone, Copy, Debug)]
struct Kill {
    play: Move,
    start: u64,
    at: [f64; 3],
    yaw: f32,
    /// The last tick the game's own body showed it.
    posed: Option<u64>,
    /// The next tick of the animation to be heard and seen.
    next: u64,
}

struct Client {
    ticks: u64,
    me: Option<(u32, [f64; 3])>,
    /// Your own death has been shown.
    died: bool,
    /// The view to go back to once you are alive.
    camera: Option<CameraType>,
    /// The explosions you set off: when and where.
    blasts: Vec<(u64, [f64; 3])>,
    /// The players you swung at, and when: a hit only once the server shows that it hurt.
    swings: BTreeMap<u32, u64>,
    /// How red each player was last drawn, as they turn red again at each hurt.
    red: BTreeMap<u32, i32>,
    hits: BTreeMap<u32, Hit>,
    kills: BTreeMap<u32, Kill>,
    /// Who a totem saved, and when.
    saved: BTreeMap<u32, u64>,
    /// The animations still to come before any comes again, by their place in the list.
    deck: Vec<usize>,
    /// The last one played.
    last: usize,
    random: u64,
}

impl Client {
    const NEW: Self = Self {
        ticks: 0,
        me: None,
        died: false,
        camera: None,
        blasts: Vec::new(),
        swings: BTreeMap::new(),
        red: BTreeMap::new(),
        hits: BTreeMap::new(),
        kills: BTreeMap::new(),
        saved: BTreeMap::new(),
        deck: Vec::new(),
        last: ALL.len() - 1,
        random: 0x9E37_79B9_7F4A_7C15,
    };

    /// An animation at random: all of them come before one comes again.
    fn draw_lot(&mut self, at: [f64; 3]) -> Move {
        // Stirred by when and where: a mod has no clock, and each start of the game is the same.
        for stir in [self.ticks, at[0].to_bits(), at[2].to_bits()] {
            // Odd, so that it never gets stuck at zero.
            self.random = (self.random ^ stir) | 1;
            next(&mut self.random);
        }
        if self.deck.is_empty() {
            // Not the last one twice in a row.
            self.deck = (0..ALL.len()).filter(|each| *each != self.last).collect();
        }
        let pick = (next(&mut self.random) >> 33) as usize % self.deck.len();
        self.last = self.deck.swap_remove(pick);
        ALL[self.last]
    }

    /// Whether you swung at player `id` so lately that what the server shows may come of it.
    fn swung(&self, id: u32) -> bool {
        let swing = self.swings.get(&id);
        swing.is_some_and(|from| self.ticks - from <= FUSE)
    }

    /// Whether a totem has just saved player `id`.
    fn just_saved(&self, id: u32) -> bool {
        let saved = self.saved.get(&id);
        saved.is_some_and(|from| self.ticks - from <= SAVED)
    }

    fn kill(&mut self, id: u32, hit: Hit, body: bool) {
        let play = self.draw_lot(hit.at);
        let start = self.ticks;
        let kill = Kill {
            play,
            start,
            at: hit.at,
            yaw: hit.yaw,
            posed: body.then_some(start),
            next: 0,
        };
        self.kills.insert(id, kill);
        self.hits.remove(&id);
    }

    /// Whether an explosion you just set off reaches `at`.
    fn blown_up(&self, at: [f64; 3]) -> bool {
        let live = |from: u64| self.ticks.saturating_sub(from) <= FUSE;
        self.blasts
            .iter()
            .any(|(from, there)| live(*from) && far(*there, at) <= BLAST)
    }

    fn blast(&mut self, at: [f64; 3]) {
        let now = self.ticks;
        self.blasts.retain(|(from, _)| now - from <= FUSE);
        // A held button asks every tick.
        self.blasts.retain(|(_, there)| *there != at);
        self.blasts.push((now, at));
    }

    /// How far a kill's animation is, 0 to 1.
    fn progress(&self, kill: &Kill, partial: f32) -> f32 {
        (self.ticks.saturating_sub(kill.start) as f32 + partial) / LENGTH
    }
}

static PARTICLES: OnceLock<Vec<ParticleKey>> = OnceLock::new();
static CLIENT: Mutex<Client> = Mutex::new(Client::NEW);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The next of a row of random numbers (xorshift64).
fn next(random: &mut u64) -> u64 {
    *random ^= *random << 13;
    *random ^= *random >> 7;
    *random ^= *random << 17;
    *random
}

/// A random number from -1 to 1.
fn roll(random: &mut u64) -> f64 {
    (next(random) >> 40) as f64 / f64::from(1 << 23) - 1.0
}

fn far(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

fn is(host: &dyn ClientHost, entity: EntityRef, kind: &str) -> bool {
    entity.kind(host).is_some_and(|own| own.id(host) == kind)
}

/// `target` is hit by this window's player, says the server, maybe once they are dead already.
fn hit(host: &dyn ClientHost, target: EntityRef) {
    if !is(host, target, "minecraft:player") {
        return;
    }
    let Some(at) = target.position(host) else {
        return;
    };
    let look = Look::at(host, target);
    let mut client = lock(&CLIENT);
    // Hitting a body that is down is no second kill, and hurting yourself none at all.
    let down = target.is_alive(host) == Some(false);
    if down && client.kills.contains_key(&target.id())
        || client.me.is_some_and(|(me, _)| me == target.id())
    {
        return;
    }
    let tick = client.ticks;
    let yaw = client.hits.get(&target.id()).map_or(0.0, |hit| hit.yaw);
    client.hits.insert(
        target.id(),
        Hit {
            tick,
            at,
            yaw,
            look,
        },
    );
}

/// Whether `line` names both players, as a server's "Steve was slain by Alex" does.
fn names_both(line: &str, one: &str, other: &str) -> bool {
    let says = |name: &str| {
        line.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .any(|word| word == name)
    };
    says(one) && says(other)
}

/// Where a point of the model is in the world, for a body at `at` facing `yaw`.
fn in_world([x, y, z]: [f32; 3], at: [f64; 3], yaw: f32) -> [f64; 3] {
    let (sin, cos) = (180.0 - yaw).to_radians().sin_cos();
    let (x, z) = (-x, z);
    let moved = [cos * x + sin * z, 24.0 - y, cos * z - sin * x];
    std::array::from_fn(|i| at[i] + f64::from(moved[i] / BLOCK))
}

/// The glowing shape of `body` at `t`, as this camera sees it.
fn soul(body: &Body, kill: &Kill, t: f32, camera: [f64; 3]) -> Vec<WorldQuad> {
    let alpha = (170.0 * (1.0 - ease(t, 0.7, 1.0))) as u32;
    let faces = body.faces().filter_map(|(corners, middle)| {
        let corners = corners.map(|corner| in_world(corner, kill.at, kill.yaw));
        let middle = in_world(middle, kill.at, kill.yaw);
        let face: [f64; 3] = std::array::from_fn(|i| (corners[0][i] + corners[2][i]) / 2.0);
        let dot = |to: [f64; 3]| -> f64 { (0..3).map(|i| (face[i] - middle[i]) * to[i]).sum() };
        // Only the sides that face the camera: the others would show through.
        if dot(std::array::from_fn(|i| camera[i] - face[i])) <= 0.0 {
            return None;
        }
        // Lighter the more it faces up, so that the shape reads.
        let out: f64 = (0..3).map(|i| (face[i] - middle[i]).powi(2)).sum();
        let light = 0.8 + 0.2 * (face[1] - middle[1]) / out.sqrt().max(1e-6);
        let [r, g, b] = [200.0, 150.0, 255.0].map(|part| (part * light) as u32);
        let color = alpha << 24 | r << 16 | g << 8 | b;
        Some(WorldQuad::new(corners, color, WorldDepth::Tested))
    });
    faces.collect()
}

/// What to hear and see of `kill` from its tick `from` to its tick `to`.
fn play(host: &mut dyn ClientHost, kill: &Kill, from: u64, to: u64, random: &mut u64) {
    let t = to as f32 / LENGTH;
    let (from, to) = (from.div_ceil(BEAT), to / BEAT);
    if from > to {
        return;
    }
    let (sounds, puffs) = show::show(kill.play);
    if host.setting_bool("sounds").unwrap_or(true) {
        for (_, id, volume, pitch) in sounds.iter().filter(|sound| (from..=to).contains(&sound.0)) {
            let id = format!("minecraft:{id}");
            let sound = SoundPlay::at(&id, SoundSource::Players, kill.at)
                .with_volume(*volume)
                .with_pitch(*pitch);
            let _ = host.play_local_sound(&sound, 0);
        }
    }
    let Some(particles) = PARTICLES
        .get()
        .filter(|_| host.setting_bool("effects").unwrap_or(true))
    else {
        return;
    };
    let body = Body::new(&moves::pose(kill.play, t), &AT_REST, t);
    let middle = in_world(body.middle(), kill.at, kill.yaw);
    for (first, last, bit, count, way) in puffs.iter().chain([&show::LAST]) {
        if to < *first || from > *last {
            continue;
        }
        let options = ParticleOptions::simple(particles[*bit as usize]);
        for _ in 0..*count {
            let [x, y, z] = std::array::from_fn(|_| roll(random));
            let round = |wide: f64| [middle[0] + x * wide, middle[1] + y, middle[2] + z * wide];
            let (at, mut flies) = match *way {
                Way::Burst(fast) => (middle, [x * fast, y * fast, z * fast]),
                Way::Ring(fast) => {
                    let (sin, cos) = (x * std::f64::consts::PI).sin_cos();
                    let at = [
                        middle[0] + cos * 0.4,
                        kill.at[1] + 0.1,
                        middle[2] + sin * 0.4,
                    ];
                    (at, [cos * fast, 0.02, sin * fast])
                }
                Way::Around(fast) => (round(0.7), [0.0, fast, 0.0]),
                Way::Under => (
                    [middle[0] + x * 0.2, middle[1] - 0.9, middle[2] + z * 0.2],
                    [x * 0.03, -0.12, z * 0.03],
                ),
            };
            // A note's colour is how fast it flies along x.
            if *bit == Bit::Note {
                flies = [(x + 1.0) / 2.0, 0.0, 0.0];
            }
            host.add_particle(&options, at, flies);
        }
    }
    if kill.play == Move::Fireworks && (from..=to).contains(&17) {
        let explosion = |shape, colors: &[u32]| FireworkExplosion {
            shape,
            colors: colors.to_vec(),
            fade_colors: vec![0xFFFFFF],
            trail: true,
            twinkle: true,
        };
        host.create_fireworks(&FireworksRequest {
            at: middle,
            velocity: [0.0; 3],
            explosions: vec![
                explosion(FireworkShape::LargeBall, &[0x3F8CFF, 0x7FD4FF, 0xB05CFF]),
                explosion(FireworkShape::Star, &[0xFFD23F, 0xFF5C8A]),
            ],
            // Its sounds are among the animation's.
            audible: false,
        });
    }
}

#[derive(Default)]
struct PapillonKill;

#[mod_api::horizon_mod]
impl Hooks for PapillonKill {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for key in ["own", "sounds", "effects"] {
            let label = format!("papillon_kill.setting.{key}");
            let tooltip = format!("{label}.tooltip");
            // A refused setting leaves it on.
            let _ = r.register_setting(SettingSpec::toggle(key, label, true).tooltip(tooltip));
        }
        // Either choice opens it: settings have no buttons.
        let open = "papillon_kill.setting.discord.open";
        let discord = SettingSpec::choice("discord", "papillon_kill.setting.discord", [open; 2], 0)
            .tooltip("papillon_kill.setting.discord.tooltip");
        let _ = r.register_setting(discord);
        let _ = PARTICLES.set(show::BITS.iter().map(|id| r.particle_key(id)).collect());
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut SettingChangedEvent<'_>) {
        if event.key == "discord" {
            host.open_url(DISCORD);
        }
    }

    fn client_attack_target(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientAttackTargetEvent<'_>,
    ) -> Flow {
        for target in event.targets.iter() {
            // The server may refuse it: too far, too late, or they had moved.
            if is(&*host, *target, "minecraft:player") && target.is_alive(&*host) != Some(false) {
                let mut client = lock(&CLIENT);
                let now = client.ticks;
                client.swings.insert(target.id(), now);
            }
            if is(&*host, *target, "minecraft:end_crystal")
                && let Some(at) = target.position(&*host)
            {
                lock(&CLIENT).blast(at);
            }
        }
        Flow::Continue
    }

    /// A click on a respawn anchor or a bed may blow it up, and no server says who did.
    fn client_click_input(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientClickInputEvent,
    ) -> Option<ClickInput> {
        let ClickInput {
            use_clicks,
            use_down,
            ..
        } = event.vanilla;
        if (use_clicks > 0 || event.held_repeat && use_down)
            && let Some(CrosshairTarget::Block { pos, state, .. }) = host.crosshair_target()
        {
            let id = state.block().id(&*host);
            if id == "minecraft:respawn_anchor" || id.ends_with("_bed") {
                let at = [pos.x, pos.y, pos.z].map(|at| f64::from(at) + 0.5);
                lock(&CLIENT).blast(at);
            }
        }
        None
    }

    /// Arrows, explosions and the like, which no click tells of.
    fn client_living_hurt(&self, host: &mut dyn ClientHost, event: &mut ClientLivingHurtEvent) {
        let me = lock(&CLIENT).me.map(|(me, _)| me);
        let id = event.entity.id();
        let mine = match event.causing_entity {
            Some(by) => Some(by.id()) == me,
            // Many servers don't say whose hit or explosion it was.
            None => {
                let at = event.entity.position(&*host);
                let client = lock(&CLIENT);
                client.swung(id) || at.is_some_and(|at| client.blown_up(at))
            }
        };
        if mine {
            hit(&*host, event.entity);
        } else if event.causing_entity.is_some() {
            // They turn red for somebody else.
            lock(&CLIENT).swings.remove(&id);
        }
    }

    /// Many servers say who killed whom, and show nothing else of it.
    fn client_chat_received(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientChatReceivedEvent<'_>,
    ) -> Flow {
        if !event.system || event.overlay {
            return Flow::Continue;
        }
        let (now, hits) = {
            let client = lock(&CLIENT);
            let mut hits = client.hits.clone();
            // The line is proof enough.
            for (id, tick) in &client.swings {
                if let Some(at) = host.entity(*id).and_then(|them| them.position(host)) {
                    let (yaw, look) = (0.0, Look::default());
                    let hit = Hit {
                        tick: *tick,
                        at,
                        yaw,
                        look,
                    };
                    hits.entry(*id).or_insert(hit);
                }
            }
            (client.ticks, hits)
        };
        let fresh = hits
            .into_iter()
            .filter(|(id, hit)| now - hit.tick <= FUSE && !lock(&CLIENT).just_saved(*id));
        let mine = host.local_player().and_then(|me| me.entity().name(host));
        let line = event.message.plain();
        for (id, hit) in fresh {
            let them = host.entity(id).and_then(|them| them.name(host));
            if let (Some(me), Some(them)) = (&mine, &them)
                && names_both(&line, me, them)
            {
                lock(&CLIENT).kill(id, hit, false);
            }
        }
        Flow::Continue
    }

    /// A totem saved a player: they did not die, whatever else the server shows of it.
    fn entity_event_received(&self, _: &mut dyn ClientHost, event: &mut EntityEventReceivedEvent) {
        if event.event == TOTEM {
            let id = event.entity.id();
            let mut client = lock(&CLIENT);
            let now = client.ticks;
            client.saved.insert(id, now);
            client.swings.remove(&id);
            client.hits.remove(&id);
            client.kills.remove(&id);
        }
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        let own = host.setting_bool("own").unwrap_or(true) && host.on(ID);
        let world = host;
        let host: &dyn ClientHost = &*world;
        let player = host.local_player().map(|player| player.entity());
        let me = player.and_then(|me| Some((me.id(), me.position(host)?)));
        let dead = player.is_some_and(|me| me.is_alive(host) == Some(false));
        let yaw = player
            .and_then(|me| me.rotation(host))
            .map_or(0.0, |look| look[0]);
        let mut client = lock(&CLIENT);
        client.ticks += 1;
        let now = client.ticks;
        let stayed = match (client.me, me) {
            (Some((_, from)), Some((_, to))) => far(from, to) <= TELEPORT,
            _ => false,
        };
        client.me = me;
        client.saved.retain(|_, from| now - *from <= SAVED);
        let dead = dead && !me.is_some_and(|(me, _)| client.just_saved(me));
        if !stayed {
            client.swings.clear();
            client.red.clear();
            client.hits.clear();
            client.kills.clear();
            client.blasts.clear();
        }
        if !dead {
            client.died = false;
            // Unless you changed it yourself since.
            if let Some(view) = client.camera.take()
                && host.camera_type() == CameraType::ThirdPersonBack
            {
                host.set_camera_type(view);
            }
        } else if let Some((id, at)) = me.filter(|_| own && !client.died) {
            client.died = true;
            let look = Look::default();
            let hit = Hit {
                tick: now,
                at,
                yaw,
                look,
            };
            client.kill(id, hit, true);
            // From inside your own head there would be nothing to see.
            let view = host.camera_type();
            if view.is_first_person() {
                client.camera = Some(view);
                host.set_camera_type(CameraType::ThirdPersonBack);
            }
        }

        // Dead right after your swing, and no server word of whose hit it was.
        client.swings.retain(|_, from| now - *from <= FUSE);
        for (id, tick) in client.swings.clone() {
            if let Some(them) = host.entity(id)
                && them.is_alive(host) == Some(false)
                && let Some(at) = them.position(host)
            {
                client.swings.remove(&id);
                let (yaw, look) = (0.0, Look::default());
                client.hits.entry(id).or_insert(Hit {
                    tick,
                    at,
                    yaw,
                    look,
                });
            }
        }
        for (id, mut hit) in std::mem::take(&mut client.hits) {
            let age = now - hit.tick;
            let seen = host.entity(id).and_then(|entity| {
                let alive = entity.is_alive(host) != Some(false);
                Some((entity.position(host)?, alive, Look::at(host, entity)))
            });
            let saved = client.just_saved(id);
            match seen {
                Some((at, _, look)) if saved => {
                    (hit.at, hit.look) = (at, look);
                    client.hits.insert(id, hit);
                }
                Some((at, true, look)) if age <= FUSE && hit.look.died(look, far(hit.at, at)) => {
                    client.kill(id, hit, false);
                }
                Some((at, true, look)) if age <= CREDIT => {
                    (hit.at, hit.look) = (at, look);
                    client.hits.insert(id, hit);
                }
                Some((at, false, _)) if age <= CREDIT => client.kill(id, Hit { at, ..hit }, true),
                None if age <= GONE => client.kill(id, hit, false),
                _ => {}
            }
        }
        let Client { kills, random, .. } = &mut *client;
        let mut random = *random;
        kills.retain(|_, kill| (now - kill.start) as f32 <= LENGTH);
        for (id, kill) in kills.iter_mut() {
            // A body knocked back still flies: its shape goes on from there.
            if let Some(entity) = host.entity(*id)
                && kill.posed.is_some_and(|posed| posed + 1 >= now)
                && entity.is_alive(host) == Some(false)
                && let Some(at) = entity.position(host)
            {
                kill.at = at;
            }
        }
        let shown = host.on(ID);
        let mut playing = Vec::new();
        for kill in kills.values_mut() {
            let to = now - kill.start;
            if shown && kill.next <= to {
                playing.push((*kill, kill.next, to));
                kill.next = to + 1;
            }
        }
        drop(client);
        if playing.is_empty() {
            return;
        }
        for (kill, from, to) in playing {
            play(world, &kill, from, to, &mut random);
        }
        lock(&CLIENT).random = random;
    }

    fn client_player_logging_out(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        let mut client = lock(&CLIENT);
        let old = std::mem::replace(&mut *client, Client::NEW);
        // The next server or match goes on with the animations not seen yet.
        (client.deck, client.last, client.random) = (old.deck, old.last, old.random);
        drop(client);
        if let Some(view) = old.camera {
            host.set_camera_type(view);
        }
    }

    fn set_player_pose(&self, host: &dyn ClientHost, event: &mut SetPlayerPoseEvent<'_>) {
        let player = event.player;
        let mut client = lock(&CLIENT);
        let was = client.red.insert(player.id, player.hurt_time);
        // Many servers only make them turn red.
        if player.hurt_time > was.unwrap_or(0) && client.swung(player.id) {
            drop(client);
            if let Some(them) = host.entity(player.id) {
                hit(host, them);
            }
            client = lock(&CLIENT);
        }
        if let Some(hit) = client.hits.get_mut(&player.id) {
            hit.yaw = player.body_yaw;
        }
        // Blown up by you, though the server only said that they are dead.
        if (1..=3).contains(&player.death_time)
            && !event.who.local
            && !client.kills.contains_key(&player.id)
            && !client.just_saved(player.id)
            && let Some(at) = host.entity(player.id).and_then(|them| them.position(host))
            && client.blown_up(at)
        {
            let (tick, yaw) = (client.ticks, player.body_yaw);
            let look = Look::default();
            let hit = Hit {
                tick,
                at,
                yaw,
                look,
            };
            client.kill(player.id, hit, true);
        }
        let Some(kill) = client.kills.get(&player.id).copied() else {
            return;
        };
        // Back alive, the body is theirs again. Your own is a preview.
        if player.death_time == 0 && !event.who.local && client.ticks > kill.start + 1
            || !host.on(ID)
        {
            return;
        }
        let now = client.ticks;
        let t = client.progress(&kill, player.partial);
        if let Some(kill) = client.kills.get_mut(&player.id) {
            (kill.posed, kill.yaw) = (Some(now), player.body_yaw);
        }
        drop(client);

        use HumanoidPart::{Body as Chest, Head, LeftArm, LeftLeg, RightArm, RightLeg};
        let order = [Head, Chest, RightArm, LeftArm, RightLeg, LeftLeg];
        let game: Parts = order.map(|part| {
            let pose = event.pose.get(part).unwrap_or(PartPose::ZERO);
            Part {
                at: [pose.x, pose.y, pose.z],
                turn: [pose.x_rot, pose.y_rot, pose.z_rot],
            }
        });
        let body = Body::new(&moves::pose(kill.play, t), &game, t);
        let place = |mut pose: PartPose, part: Part| {
            [pose.x, pose.y, pose.z] = part.at;
            [pose.x_rot, pose.y_rot, pose.z_rot] = part.turn;
            pose
        };
        for (part, to) in order.into_iter().zip(body.parts) {
            // Its scale stays: another mod's.
            let pose = event.pose.get(part).unwrap_or(PartPose::ZERO);
            let _ = event.pose.set(part, place(pose, to));
        }
        for (part, bend) in [RightArm, LeftArm, RightLeg, LeftLeg, Chest]
            .into_iter()
            .zip(body.bends)
        {
            let _ = event.pose.set_bend(part, 0.0, bend);
        }
        let tip = if player.death_time > 0 {
            body::tip(player.death_time as f32 + player.partial)
        } else {
            0.0
        };
        let mut root = place(PartPose::ZERO, body.root_against(tip));
        [root.x_scale, root.y_scale, root.z_scale] = body.size;
        let _ = event.pose.set_root(root);
    }

    fn render_level_stage(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        if event.stage != RenderLevelStage::AfterTranslucentBlocks {
            return;
        }
        let client = lock(&CLIENT);
        if client.kills.is_empty() || !host.on(ID) {
            return;
        }
        for kill in client.kills.values() {
            let t = client.progress(kill, event.view.partial_tick);
            // A tick's grace: the body may be posed after this is asked.
            if t > 1.0 || kill.posed.is_some_and(|posed| posed + 1 >= client.ticks) {
                continue;
            }
            let body = Body::new(&moves::pose(kill.play, t), &AT_REST, t);
            // Refused when the view is full: that frame goes without.
            let _ = event.draw.quads(&soul(&body, kill, t, event.view.camera));
        }
    }

    fn register_client_commands(
        &self,
        _: &mut dyn ClientHost,
        event: &mut RegisterClientCommandsEvent<'_>,
    ) {
        event
            .commands
            .push(Command::new(&format!("{COMMAND} [number:integer]")));
    }

    /// `/papillonkill`: your own body plays the next animation, or the one of that number.
    fn command(&self, _: &mut dyn ClientHost, event: &mut CommandEvent<'_>) -> Flow {
        let mut words = event.command.split_whitespace();
        if words.next() != Some(COMMAND) {
            return Flow::Continue;
        }
        let asked = words.next().and_then(|word| word.parse::<usize>().ok());
        let mut client = lock(&CLIENT);
        if let Some((me, at)) = client.me {
            client.last = match asked {
                Some(number) => number.clamp(1, ALL.len()) - 1,
                None => (client.last + 1) % ALL.len(),
            };
            let start = client.ticks;
            let kill = Kill {
                play: ALL[client.last],
                start,
                at,
                yaw: 0.0,
                posed: Some(start),
                next: 0,
            };
            client.kills.insert(me, kill);
        }
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests;
