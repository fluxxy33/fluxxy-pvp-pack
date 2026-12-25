//! Papillon Kill Animations: the player you kill plays one of 28 animations, at random.
//!
//! Drawn on this window alone, from what any server tells it: nothing is sent and nothing about the
//! fight changes. While the game shows the dead body, that body is posed. A server may take it away
//! at once (most PvP ones do), and the game does after a second: a glowing shape of it goes on.
mod body;
mod moves;

use body::{AT_REST, Body, Part, Parts};
use mod_api::*;
use moves::{ALL, Move, ease};
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

const ID: &str = "papillon_kill";
const COMMAND: &str = "papillonkill";
/// An animation, in ticks.
const LENGTH: f32 = 30.0;
/// A death this many ticks after your last hit is your kill, as the game counts it.
const CREDIT: u64 = 100;
/// So is a player who is gone this soon after it: how servers that show no death take the loser away.
const GONE: u64 = 20;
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
}

#[derive(Clone, Copy, Debug)]
struct Kill {
    play: Move,
    start: u64,
    at: [f64; 3],
    yaw: f32,
    /// The last tick the game's own body showed it.
    posed: Option<u64>,
}

struct Client {
    ticks: u64,
    me: Option<(u32, [f64; 3])>,
    hits: BTreeMap<u32, Hit>,
    kills: BTreeMap<u32, Kill>,
    /// The last animation played, by its place in the list.
    last: usize,
    random: u64,
}

impl Client {
    const NEW: Self = Self {
        ticks: 0,
        me: None,
        hits: BTreeMap::new(),
        kills: BTreeMap::new(),
        last: ALL.len() - 1,
        random: 0x9E37_79B9_7F4A_7C15,
    };

    /// Another animation than the last one.
    fn draw_lot(&mut self) -> Move {
        // xorshift64, stirred by when it is asked.
        self.random ^= self.ticks << 32 | 1;
        self.random ^= self.random << 13;
        self.random ^= self.random >> 7;
        self.random ^= self.random << 17;
        let step = 1 + (self.random >> 33) as usize % (ALL.len() - 1);
        self.last = (self.last + step) % ALL.len();
        ALL[self.last]
    }

    fn kill(&mut self, id: u32, hit: Hit, body: bool) {
        let play = self.draw_lot();
        let start = self.ticks;
        let kill = Kill {
            play,
            start,
            at: hit.at,
            yaw: hit.yaw,
            posed: body.then_some(start),
        };
        self.kills.insert(id, kill);
    }

    /// How far a kill's animation is, 0 to 1.
    fn progress(&self, kill: &Kill, partial: f32) -> f32 {
        (self.ticks.saturating_sub(kill.start) as f32 + partial) / LENGTH
    }
}

static CLIENT: Mutex<Client> = Mutex::new(Client::NEW);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn hit(host: &dyn ClientHost, target: EntityRef) {
    let player = target
        .kind(host)
        .is_some_and(|kind| kind.id(host) == "minecraft:player");
    // Hitting a dead body is no second kill.
    let dead = target.is_alive(host) == Some(false);
    let Some(at) = target.position(host).filter(|_| player && !dead) else {
        return;
    };
    let mut client = lock(&CLIENT);
    if client.me.is_some_and(|(me, _)| me == target.id()) {
        return;
    }
    let tick = client.ticks;
    let yaw = client.hits.get(&target.id()).map_or(0.0, |hit| hit.yaw);
    client.hits.insert(target.id(), Hit { tick, at, yaw });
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

#[derive(Default)]
struct PapillonKill;

#[mod_api::horizon_mod]
impl Hooks for PapillonKill {
    fn client_attack_target(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientAttackTargetEvent<'_>,
    ) -> Flow {
        for target in event.targets.iter() {
            hit(&*host, *target);
        }
        Flow::Continue
    }

    /// Arrows and the like, which no click tells of.
    fn client_living_hurt(&self, host: &mut dyn ClientHost, event: &mut ClientLivingHurtEvent) {
        let me = lock(&CLIENT).me.map(|(me, _)| me);
        let by = event.causing_entity.map(|by| by.id());
        if by.is_some() && by == me {
            hit(&*host, event.entity);
        }
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        let host: &dyn ClientHost = &*host;
        let me = host.local_player().and_then(|player| {
            let me = player.entity();
            Some((me.id(), me.position(host)?))
        });
        let mut client = lock(&CLIENT);
        client.ticks += 1;
        let now = client.ticks;
        let stayed = match (client.me, me) {
            (Some((_, from)), Some((_, to))) => {
                let far: f64 = (0..3).map(|i| (to[i] - from[i]).powi(2)).sum();
                far <= TELEPORT * TELEPORT
            }
            _ => false,
        };
        client.me = me;
        if !stayed {
            client.hits.clear();
            client.kills.clear();
        }

        for (id, mut hit) in std::mem::take(&mut client.hits) {
            let age = now - hit.tick;
            let seen = host.entity(id).and_then(|entity| {
                let alive = entity.is_alive(host) != Some(false);
                Some((entity.position(host)?, alive))
            });
            match seen {
                Some((at, true)) if age <= CREDIT => {
                    hit.at = at;
                    client.hits.insert(id, hit);
                }
                Some((at, false)) if age <= CREDIT => client.kill(id, Hit { at, ..hit }, true),
                None if age <= GONE => client.kill(id, hit, false),
                _ => {}
            }
        }
        let Client { kills, .. } = &mut *client;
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
    }

    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        *lock(&CLIENT) = Client::NEW;
    }

    fn set_player_pose(&self, host: &dyn ClientHost, event: &mut SetPlayerPoseEvent<'_>) {
        let player = event.player;
        let mut client = lock(&CLIENT);
        if let Some(hit) = client.hits.get_mut(&player.id) {
            hit.yaw = player.body_yaw;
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
            };
            client.kills.insert(me, kill);
        }
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests;
