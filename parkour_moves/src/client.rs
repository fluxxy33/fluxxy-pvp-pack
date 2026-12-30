//! The player's own moves, and how those of the others look.
use crate::rules::{self, Allowed, Around, Input, Move, Runner, SIDES, V3};
use crate::{DASH, DOES, Does, ID, server};
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Ticks between two steps of a run along a wall.
const STEP: u64 = 5;
/// Ticks a move is seen on its player's body.
const LOOKS: u64 = 9;

struct Client {
    ticks: u64,
    /// None until the server says so.
    allowed: Option<Allowed>,
    input: Input,
    runner: Runner,
    sneaked: bool,
    /// Jump was pressed since the last tick, however shortly.
    tapped: bool,
    me: Option<u32>,
    /// The camera's roll, the last tick's and this one's.
    tilt: [f32; 2],
    /// Each player's last move, and when.
    seen: BTreeMap<u32, (Move, u64)>,
}

static CLIENT: Mutex<Option<Client>> = Mutex::new(None);

fn lock() -> MutexGuard<'static, Option<Client>> {
    CLIENT.lock().unwrap_or_else(PoisonError::into_inner)
}

fn with<T>(act: impl FnOnce(&mut Client) -> T) -> T {
    act(lock().get_or_insert_with(|| Client {
        ticks: 0,
        allowed: None,
        input: Input::default(),
        runner: Runner::default(),
        sneaked: false,
        tapped: false,
        me: None,
        tilt: [0.0; 2],
        seen: BTreeMap::new(),
    }))
}

pub fn clear() {
    *lock() = None;
}

pub fn allowed(jumps: i32, moves: i32) {
    let has = |bit: i32| moves & 1 << bit != 0;
    let allowed = Allowed {
        jumps: u32::try_from(jumps).unwrap_or(0).min(5),
        walls: has(0),
        climb: has(1),
        slide: has(2),
        dash: has(3),
    };
    with(|client| client.allowed = Some(allowed));
}

pub fn seen(player: i32, what: i32) {
    if let (Ok(player), Some(what)) = (u32::try_from(player), Move::from_index(what)) {
        with(|client| client.seen.insert(player, (what, client.ticks)));
    }
}

pub fn keys(event: &MovementInputEvent) {
    with(|client| {
        client.input.forward = event.forward;
        client.input.strafe = event.strafe;
        client.input.jump = event.jump;
        client.input.sneak = event.sneak;
    });
}

/// Jump went down.
pub fn jumps() {
    with(|client| client.tapped = true);
}

/// The box a player stands in, `side` wider and moved by `by`.
fn body(at: V3, by: V3) -> [f64; 6] {
    let [x, y, z] = [at[0] + by[0], at[1] + by[1], at[2] + by[2]];
    let half = 0.29;
    [x - half, y, z - half, x + half, y + 1.79, z + half]
}

fn around(host: &dyn ClientHost, level: LevelRef, at: V3, speed: V3, yaw: f32) -> Around {
    // What isn't loaded is no wall.
    let hits = |area| level.has_collisions(host, area) == Some(true);
    let grounded = host.local_is_on_ground();
    let mut around = Around {
        grounded,
        speed,
        ..Around::default()
    };
    if grounded {
        return around;
    }
    let half = 0.29;
    around.walls = SIDES.map(|[x, z]| {
        // At the height of the hips and of the shoulders: a fence post or a step is no wall.
        [0.5, 1.3].iter().all(|up| {
            let [cx, cy, cz] = [at[0] - x * 0.25, at[1] + up, at[2] - z * 0.25];
            hits([
                cx - half,
                cy,
                cz - half,
                cx + half,
                cy + 0.1,
                cz + half,
            ])
        })
    });
    let [dx, dz] = rules::ahead(yaw);
    let ahead = [dx * 0.4, 0.0, dz * 0.4];
    if speed[1] < 0.12 && hits(body(at, ahead)) {
        around.ledge = (4..=15)
            .map(|step| f64::from(step) / 10.0)
            .find(|up| !hits(body(at, [ahead[0], *up, ahead[2]])))
            // There must be room to go up, too.
            .filter(|up| !hits(body(at, [0.0, *up, 0.0])))
            .filter(|up| *up > 0.6);
    }
    around
}

fn tell(host: &mut dyn ClientHost, what: Move, at: V3) {
    let does = Does {
        what: VarInt(what as i32),
    };
    let _ = DOES.get().map(|token| token.send(host, &does));
    if host.setting_bool("sound").unwrap_or(true) {
        server::own_sound(&*host, what, at);
    }
}

pub fn tick(host: &mut dyn ClientHost, player: PlayerRef) {
    let dash = host.consume_click(ID, DASH);
    let me = player.entity();
    let (allowed, sneaked) = with(|client| {
        client.ticks += 1;
        client.me = Some(me.id());
        client.tilt[0] = client.tilt[1];
        client.tilt[1] *= 0.75;
        let ticks = client.ticks;
        client.seen.retain(|_, (_, since)| ticks - *since < LOOKS);
        let sneaked = std::mem::replace(&mut client.sneaked, client.input.sneak);
        (client.allowed, sneaked)
    });
    let Some(mut allowed) = allowed else {
        return;
    };
    let (Some(at), Some(speed), Some([yaw, _])) = (
        me.position(&*host),
        me.velocity(&*host),
        host.local_rotation(),
    ) else {
        return;
    };
    let Some(level) = player.level(&*host) else {
        return;
    };
    let busy = [
        me.is_in_water(&*host),
        me.is_in_lava(&*host),
        me.is_passenger(&*host),
        player.is_spectator(&*host),
        me.is_alive(&*host).map(|alive| !alive),
    ]
    .contains(&Some(true))
        || host.local_is_flying()
        || host.local_is_fall_flying()
        || host.local_is_swimming();
    if busy {
        with(|client| client.runner = Runner::default());
        return;
    }
    if player.abilities(&*host).is_some_and(|can| can.may_fly) {
        // Jump twice is how one flies there.
        allowed.jumps = 0;
    }
    let around = around(&*host, level, at, speed, yaw);
    let input = with(|client| {
        client.input.yaw = yaw;
        client.input.dash = dash;
        let tapped = std::mem::take(&mut client.tapped);
        Input {
            jump: client.input.jump || tapped,
            ..client.input
        }
    });
    // Ducking right before the ground rolls out of the fall.
    if input.sneak && !sneaked && !around.grounded && speed[1] < -0.5 {
        let far = -speed[1] * 7.0;
        let [x0, y0, z0, x1, _, z1] = body(at, [0.0; 3]);
        let soon = level.has_collisions(&*host, [x0, y0 - far, z0, x1, y0, z1]) == Some(true);
        if soon {
            tell(host, Move::Roll, at);
            with(|client| {
                client.tilt[1] = 14.0;
                client.seen.insert(me.id(), (Move::Roll, client.ticks));
            });
        }
    }
    let done = with(|client| client.runner.step(around, input, allowed));
    let Some((speed, what, new)) = done else {
        return;
    };
    host.set_local_player_velocity(speed);
    if what.breaks_fall() {
        host.reset_local_fall_distance();
    }
    let ticks = with(|client| {
        let lean = match what {
            Move::RunLeft => 13.0,
            Move::RunRight => -13.0,
            Move::Slide => -4.0,
            _ => client.tilt[1],
        };
        client.tilt[1] += (lean - client.tilt[1]) * 0.35;
        client.seen.insert(me.id(), (what, client.ticks));
        client.ticks
    });
    let goes_on = matches!(what, Move::RunLeft | Move::RunRight);
    if new || goes_on && ticks.is_multiple_of(STEP) {
        tell(host, what, at);
    }
}

/// How much the camera leans, `partial` ticks after the last.
pub fn tilt(partial: f32) -> f32 {
    with(|client| client.tilt[0] + (client.tilt[1] - client.tilt[0]) * partial)
}

/// Shows a move on its player's body.
pub fn pose(event: &mut SetPlayerPoseEvent<'_>) {
    let Some((what, age)) = with(|client| {
        let (what, since) = client.seen.get(&event.player.id)?;
        Some((*what, client.ticks - since))
    }) else {
        return;
    };
    // Comes at once, goes away gently.
    let much = 1.0 - (age as f32 / LOOKS as f32).powi(2);
    use HumanoidPart::{LeftArm, LeftLeg, RightArm, RightLeg};
    let to: &[(HumanoidPart, [f32; 3])] = match what {
        // Knees up, arms out.
        Move::Jump | Move::WallJump => &[
            (LeftLeg, [-1.1, 0.0, -0.1]),
            (RightLeg, [-0.5, 0.0, 0.1]),
            (LeftArm, [-0.6, 0.0, -1.2]),
            (RightArm, [-0.6, 0.0, 1.2]),
        ],
        Move::RunLeft => &[(LeftArm, [-0.3, 0.0, -1.5])],
        Move::RunRight => &[(RightArm, [-0.3, 0.0, 1.5])],
        Move::Cling | Move::Climb => &[
            (LeftArm, [-2.7, 0.0, 0.1]),
            (RightArm, [-2.7, 0.0, -0.1]),
            (LeftLeg, [-0.6, 0.0, 0.0]),
        ],
        Move::Slide => &[
            (LeftLeg, [-1.45, -0.15, 0.0]),
            (RightLeg, [-1.2, 0.15, 0.0]),
            (LeftArm, [0.9, 0.0, -0.5]),
            (RightArm, [0.9, 0.0, 0.5]),
        ],
        Move::Dash => &[(LeftArm, [1.2, 0.0, -0.3]), (RightArm, [1.2, 0.0, 0.3])],
        Move::Roll => &[
            (LeftArm, [-1.4, 0.4, 0.0]),
            (RightArm, [-1.4, -0.4, 0.0]),
            (LeftLeg, [-1.6, 0.0, 0.0]),
            (RightLeg, [-1.6, 0.0, 0.0]),
        ],
    };
    for (part, [x, y, z]) in to {
        let mut pose = event.pose.get(*part).unwrap_or(PartPose::ZERO);
        pose.x_rot += (x - pose.x_rot) * much;
        pose.y_rot += (y - pose.y_rot) * much;
        pose.z_rot += (z - pose.z_rot) * much;
        let _ = event.pose.set(*part, pose);
    }
}
