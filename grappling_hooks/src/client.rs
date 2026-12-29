//! The player's own hook, the ropes of the others, and what is drawn of them.
use crate::rules::{self, Hook, Keys, V3};
use crate::{CAUGHT, FREE, HELD, ID, THROW, Throw, in_hand};
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Ticks without news after which another player's rope is gone.
const SILENCE: u64 = 60;
/// A click this near a block or a mob that answers clicks is theirs.
const AT_HAND: f64 = 4.5;
/// Pieces a rope is drawn in.
const PIECES: usize = 20;

/// What the hook meets.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Meets {
    Block,
    Entity(u32),
    Nothing,
}

#[derive(Clone, Copy, Debug)]
enum Own {
    Home,
    /// On its way, or on its way back when it met nothing.
    Flies {
        from: V3,
        to: V3,
        gone: f64,
        meets: Meets,
        back: bool,
    },
    Holds {
        anchor: V3,
        rope: f64,
        since: u64,
    },
}

/// Another player's rope.
struct Seen {
    anchor: V3,
    hook: Hook,
    heard: u64,
}

struct Client {
    ticks: u64,
    own: Own,
    hook: Hook,
    keys: Keys,
    /// Was jump down last tick? A press is what matters under the hook.
    jumped: bool,
    aim: Option<(f64, bool)>,
    me: Option<u32>,
    others: BTreeMap<u32, Seen>,
    /// Hangings so far this session: the first ones get the keys told.
    taught: u32,
}

static CLIENT: Mutex<Client> = Mutex::new(Client {
    ticks: 0,
    own: Own::Home,
    hook: Hook::Iron,
    keys: Keys {
        reel: false,
        loosen: false,
    },
    jumped: false,
    aim: None,
    me: None,
    others: BTreeMap::new(),
    taught: 0,
});

fn lock() -> MutexGuard<'static, Client> {
    CLIENT.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn clear() {
    let mut client = lock();
    (client.own, client.me, client.aim) = (Own::Home, None, None);
    client.others.clear();
}

/// What the server says of a rope.
pub fn told(player: i32, state: i32, at: V3, hook: Hook) {
    let Ok(player) = u32::try_from(player) else {
        return;
    };
    let mut client = lock();
    let heard = client.ticks;
    if client.me == Some(player) {
        if state == FREE {
            client.own = Own::Home;
        }
    } else if state == HELD {
        client.others.insert(
            player,
            Seen {
                anchor: at,
                hook,
                heard,
            },
        );
    } else {
        client.others.remove(&player);
    }
}

fn send(host: &mut dyn ClientHost, state: i32, [x, y, z]: V3, entity: u32) {
    let entity = VarInt(i32::try_from(entity).unwrap_or(0));
    let throw = Throw {
        state: VarInt(state),
        x,
        y,
        z,
        entity,
    };
    let _ = THROW.get().map(|token| token.send(host, &throw));
}

fn play(host: &dyn ClientHost, name: &str, at: V3, volume: f32, pitch: f32) {
    if host.setting_bool("sound").unwrap_or(true) {
        let sound = SoundPlay::at(name, SoundSource::Players, at)
            .with_volume(volume)
            .with_pitch(pitch);
        let _ = host.play_local_sound(&sound, 0);
    }
}

fn eye(host: &dyn ClientHost, me: EntityRef) -> Option<(V3, V3)> {
    let [x, y, z] = me.position(host)?;
    let [yaw, pitch] = me.rotation(host)?;
    Some((
        [x, y + me.eye_height(host).unwrap_or(1.62), z],
        rules::look(yaw, pitch),
    ))
}

/// What is ahead within `reach`, where, and how far.
fn ahead(host: &dyn ClientHost, player: PlayerRef, reach: f64) -> Option<(Meets, V3, f64)> {
    let me = player.entity();
    let level = player.level(host)?;
    let (eye, look) = eye(host, me)?;
    let end = rules::along(eye, look, reach);
    let hit = level.clip(host, eye, end, ClipBlock::Collider, ClipFluid::None)?;
    let (mut meets, mut far) = if hit.miss {
        (Meets::Nothing, reach)
    } else {
        (Meets::Block, rules::len(rules::sub(hit.location, eye)))
    };
    let min = std::array::from_fn(|i| eye[i].min(end[i]) - 1.0);
    let max = std::array::from_fn(|i| eye[i].max(end[i]) + 1.0);
    for entity in level.entities_in(host, min, max).unwrap_or_default() {
        if entity == me {
            continue;
        }
        let Some([low, high]) = entity.bounding_box(host) else {
            continue;
        };
        // A little wider than it is: an item is small at thirty blocks.
        let wide = [low.map(|v| v - 0.2), high.map(|v| v + 0.2)];
        if let Some(at) = rules::meets(eye, look, wide, far) {
            (meets, far) = (Meets::Entity(entity.id()), at);
        }
    }
    Some((meets, rules::along(eye, look, far), far))
}

/// The use key with a hook in hand throws it, or lets it go.
pub fn click(host: &mut dyn ClientHost, event: &ClientClickInputEvent) -> Option<ClickInput> {
    let mut input = event.vanilla;
    if event.held_repeat || input.use_clicks == 0 {
        // Held down, the key does nothing more with a hook in hand.
        let held = event.held_repeat && input.use_down;
        let player = host.local_player().filter(|_| held)?;
        in_hand(&*host, player)?;
        if near_answers(&*host, player) {
            return None;
        }
        input.use_down = false;
        return Some(input);
    }
    let player = host.local_player()?;
    let (hook, _) = in_hand(&*host, player)?;
    let own = lock().own;
    let me = player.entity();
    let at = me.position(&*host)?;
    match own {
        Own::Holds { .. } => {
            lock().own = Own::Home;
            send(host, FREE, at, 0);
            play(
                &*host,
                "minecraft:entity.fishing_bobber.retrieve",
                at,
                0.6,
                1.1,
            );
        }
        Own::Flies { .. } => {}
        Own::Home => {
            if near_answers(&*host, player) {
                return None;
            }
            let (meets, to, _) = ahead(&*host, player, hook.spec().reach)?;
            let (from, _) = eye(&*host, me)?;
            let mut client = lock();
            client.hook = hook;
            client.own = Own::Flies {
                from,
                to,
                gone: 0.0,
                meets,
                back: false,
            };
            drop(client);
            play(
                &*host,
                "minecraft:entity.fishing_bobber.throw",
                at,
                0.8,
                0.7,
            );
        }
    }
    input.use_clicks = 0;
    input.use_down = false;
    Some(input)
}

/// Is there a chest, a door or a mob to click right there?
fn near_answers(host: &dyn ClientHost, player: PlayerRef) -> bool {
    match ahead(host, player, AT_HAND) {
        Some((Meets::Entity(_), ..)) => true,
        Some((Meets::Block, at, _)) => {
            let look = eye(host, player.entity()).map_or([0.0; 3], |(_, look)| look);
            let block = rules::along(at, look, 0.01).map(|at| at.floor() as i32);
            let state = player
                .level(host)
                .and_then(|level| level.block_state(host, block));
            state.is_some_and(|state| rules::answers_a_click(&state.block().id(host)))
        }
        _ => false,
    }
}

/// On the rope, jump reels in and sneak lets out.
pub fn keys(event: &mut MovementInputEvent) {
    let mut client = lock();
    if let Own::Holds { .. } = client.own {
        client.keys = Keys {
            reel: event.jump,
            loosen: event.sneak && !event.jump,
        };
        (event.jump, event.sneak) = (false, false);
    } else {
        client.keys = Keys::default();
        client.jumped = event.jump;
    }
}

/// Where the rope is held: the middle of the body.
fn chest(at: V3) -> V3 {
    [at[0], at[1] + 1.1, at[2]]
}

pub fn tick(host: &mut dyn ClientHost, player: PlayerRef) {
    let me = player.entity();
    let held = in_hand(&*host, player);
    let (Some(at), Some(speed)) = (me.position(&*host), me.velocity(&*host)) else {
        return;
    };
    let aims = held.filter(|_| host.setting_bool("aim").unwrap_or(true));
    let aim = aims.and_then(|(hook, _)| {
        let (meets, _, far) = ahead(&*host, player, hook.spec().reach)?;
        Some((far, meets != Meets::Nothing))
    });
    let (own, hook, keys, jumped) = {
        let mut client = lock();
        client.ticks += 1;
        client.me = Some(me.id());
        client.aim = aim;
        let ticks = client.ticks;
        client.others.retain(|_, seen| ticks - seen.heard < SILENCE);
        (client.own, client.hook, client.keys, client.jumped)
    };
    let gone = held.is_none_or(|(now, _)| now != hook) || me.is_alive(&*host) != Some(true);
    match own {
        Own::Home => {}
        _ if gone => {
            lock().own = Own::Home;
            send(host, FREE, at, 0);
        }
        Own::Flies {
            from,
            to,
            gone,
            meets,
            back,
        } => {
            let far = rules::len(rules::sub(to, from));
            let gone = if back {
                gone - hook.spec().flies * 1.5
            } else {
                gone + hook.spec().flies
            };
            let next = if back && gone <= 0.0 {
                Own::Home
            } else if back || gone < far {
                Own::Flies {
                    from,
                    to,
                    gone,
                    meets,
                    back,
                }
            } else {
                match meets {
                    Meets::Block => {
                        send(host, HELD, to, 0);
                        play(&*host, "minecraft:item.trident.hit_ground", to, 1.0, 1.3);
                        if host.setting_bool("tug").unwrap_or(true) {
                            host.set_local_player_velocity(rules::tug(at, speed, to));
                        }
                        let mut client = lock();
                        client.taught += 1;
                        let since = client.ticks;
                        Own::Holds {
                            anchor: to,
                            rope: rules::len(rules::sub(chest(at), to)).max(rules::SHORTEST),
                            since,
                        }
                    }
                    Meets::Entity(id) => {
                        send(host, CAUGHT, to, id);
                        play(&*host, "minecraft:item.trident.hit", to, 0.8, 1.2);
                        Own::Flies {
                            from,
                            to,
                            gone: far,
                            meets: Meets::Nothing,
                            back: true,
                        }
                    }
                    Meets::Nothing => Own::Flies {
                        from,
                        to,
                        gone: far,
                        meets,
                        back: true,
                    },
                }
            };
            lock().own = next;
        }
        Own::Holds {
            anchor,
            rope,
            since,
        } => {
            let grounded = me.on_ground(&*host) == Some(true);
            let body = chest(at);
            let hanging = rules::len(rules::sub(body, anchor)) < rules::SHORTEST + 0.9;
            // Under the hook with nothing left to reel, a new press of jump goes over the ledge.
            if hanging && keys.reel && !jumped {
                let look = eye(&*host, me).map_or([0.0; 3], |(_, look)| look);
                host.set_local_player_velocity(rules::leap(speed, look, true));
                lock().own = Own::Home;
                send(host, FREE, at, 0);
                play(
                    &*host,
                    "minecraft:entity.fishing_bobber.retrieve",
                    at,
                    0.6,
                    1.3,
                );
                return;
            }
            let (next, rope) =
                rules::swing(body, speed, anchor, rope, keys, hook.spec(), !grounded);
            if !grounded || keys.reel || next != speed {
                host.set_local_player_velocity(next);
            }
            let mut client = lock();
            client.own = Own::Holds {
                anchor,
                rope,
                since,
            };
            client.jumped = keys.reel;
            if keys.reel && client.ticks.is_multiple_of(4) && !hanging {
                drop(client);
                play(&*host, "minecraft:block.chain.step", at, 0.35, 1.5);
            }
        }
    }
}

/// The yaw and the pitch, in degrees, from the shoulder of `player` to their hook.
pub fn rope_angles(host: &dyn ClientHost, player: u32) -> Option<[f32; 2]> {
    let client = lock();
    let anchor = match (client.others.get(&player), client.own) {
        (Some(seen), _) => seen.anchor,
        (None, Own::Holds { anchor, .. }) if client.me == Some(player) => anchor,
        _ => return None,
    };
    let [x, y, z] = host.entity(player)?.position(host)?;
    let [dx, dy, dz] = rules::sub(anchor, [x, y + 1.4, z]);
    let yaw = (-dx).atan2(dz).to_degrees();
    let pitch = -dy.atan2(dx.hypot(dz)).to_degrees();
    Some([yaw as f32, pitch as f32])
}

fn shade(rgb: u32, light: f64) -> u32 {
    let part = |shift: u32| ((f64::from(rgb >> shift & 0xFF) * light) as u32).min(255) << shift;
    0xFF00_0000 | part(16) | part(8) | part(0)
}

fn metal(hook: Hook) -> u32 {
    match hook {
        Hook::Iron => 0xD8D8D8,
        Hook::Golden => 0xFDD54A,
        Hook::Diamond => 0x5BE3DA,
        Hook::Netherite => 0x5A5358,
    }
}

/// A bar from `from` to `to`, `thick` blocks wide: its sides that face the eye.
fn bar(quads: &mut Vec<WorldQuad>, eye: V3, from: V3, to: V3, thick: f64, rgb: u32, light: f64) {
    let [side, up] = rules::across(rules::sub(to, from));
    let half = thick / 2.0;
    let edge =
        |at: V3, a: f64, b: f64| std::array::from_fn(|i| at[i] + (side[i] * a + up[i] * b) * half);
    for (out, corners) in [
        (side, [(1.0, -1.0), (1.0, 1.0)]),
        (side.map(|v| -v), [(-1.0, 1.0), (-1.0, -1.0)]),
        (up, [(1.0, 1.0), (-1.0, 1.0)]),
        (up.map(|v| -v), [(-1.0, -1.0), (1.0, -1.0)]),
    ] {
        let to_eye = rules::sub(eye, rules::along(from, out, half));
        if (0..3).map(|i| to_eye[i] * out[i]).sum::<f64>() <= 0.0 {
            continue;
        }
        let [(a, b), (c, d)] = corners;
        let corners = [
            edge(from, a, b),
            edge(from, c, d),
            edge(to, c, d),
            edge(to, a, b),
        ];
        // Lit from above, as blocks are.
        let shine = 0.72 + 0.28 * out[1];
        quads.push(WorldQuad::new(
            corners,
            shade(rgb, light * shine),
            WorldDepth::Tested,
        ));
    }
}

/// A rope from `from` to `to`, and the hook at its end. The far things come first: nothing here
/// hides what is behind it by itself.
fn rope(quads: &mut Vec<WorldQuad>, eye: V3, from: V3, to: V3, slack: f64, hook: Hook, light: f64) {
    let away = rules::sub(from, to);
    let far = rules::len(away).max(0.01);
    let back = away.map(|v| v / far);
    let color = metal(hook);
    let [side, up] = rules::across(back);
    // Three prongs, back along the rope, and the stem they grow from.
    let mut metal = vec![(
        rules::along(to, back, -0.05),
        rules::along(to, back, 0.5),
        0.09,
    )];
    for turn in 0..3 {
        let (sin, cos) = (f64::from(turn) * std::f64::consts::TAU / 3.0).sin_cos();
        let out: V3 = std::array::from_fn(|i| side[i] * cos + up[i] * sin);
        let bend = rules::along(to, out, 0.24);
        metal.push((to, bend, 0.08));
        metal.push((
            bend,
            rules::along(rules::along(to, out, 0.33), back, 0.27),
            0.065,
        ));
    }
    let depth = |(a, b, _): &(V3, V3, f64)| {
        rules::len(rules::sub(*a, eye)) + rules::len(rules::sub(*b, eye))
    };
    metal.sort_by(|a, b| depth(b).total_cmp(&depth(a)));
    for (a, b, thick) in metal {
        bar(quads, eye, a, b, thick, color, light);
    }
    let mut last = to;
    for piece in (0..PIECES).rev() {
        let at = rules::hangs(from, to, slack, piece as f64 / PIECES as f64);
        let brown = if piece % 2 == 0 { 0x9A7748 } else { 0x7A5C38 };
        // Thinner by the eye, or the piece in hand would cover the screen.
        let thick = (rules::len(rules::sub(at, eye)) * 0.03).clamp(0.012, 0.055);
        bar(quads, eye, last, at, thick, brown, light);
        last = at;
    }
}

/// The hand of an arm raised to `hook`, for a player who stands at `at` and looks to `yaw`.
fn raised(at: V3, yaw: f32, hook: V3) -> V3 {
    let shoulder = rules::along(
        [at[0], at[1] + 1.4, at[2]],
        rules::look(yaw + 90.0, 0.0),
        0.34,
    );
    let way = rules::sub(hook, shoulder);
    let far = rules::len(way).max(0.01);
    rules::along(shoulder, way.map(|v| v / far), 0.65)
}

pub fn draw(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    let client = lock();
    let partial = f64::from(event.view.partial_tick);
    let eye = event.view.camera;
    let mut quads = Vec::new();
    let light = |at: V3| {
        let level = host.client_session().client_level();
        let block = at.map(|at| at.floor() as i32);
        let of = |layer| {
            level
                .and_then(|level| level.brightness(host, layer, block))
                .unwrap_or(15)
        };
        0.35 + 0.65 * f64::from(of(LightLayer::Block).max(of(LightLayer::Sky))) / 15.0
    };
    for (id, seen) in &client.others {
        let other = host.entity(*id);
        let at = other.and_then(|other| {
            Some((
                other.position_at(host, event.view.partial_tick)?,
                other.rotation(host)?,
            ))
        });
        if let Some((at, [yaw, _])) = at {
            let from = raised(at, yaw, seen.anchor);
            rope(
                &mut quads,
                eye,
                from,
                seen.anchor,
                0.0,
                seen.hook,
                light(from),
            );
        }
    }
    let me = host.local_player().map(PlayerRef::entity);
    let hand = me.and_then(|me| {
        let at = me.position_at(host, event.view.partial_tick)?;
        let [yaw, pitch] = me.rotation(host)?;
        if !host.camera_type().is_first_person() {
            let hook = match client.own {
                Own::Holds { anchor, .. } => anchor,
                Own::Flies { to, .. } => to,
                Own::Home => at,
            };
            return Some(raised(at, yaw, hook));
        }
        // From the hand at the lower right of the view.
        let look = rules::look(yaw, pitch);
        let right = rules::look(yaw + 90.0, 0.0);
        let from = rules::along(rules::along(event.view.camera, look, 0.5), right, 0.36);
        Some([from[0], from[1] - 0.3, from[2]])
    });
    if let Some(hand) = hand {
        match client.own {
            Own::Home => {}
            Own::Flies {
                from,
                to,
                gone,
                back,
                ..
            } => {
                let far = rules::len(rules::sub(to, from)).max(0.01);
                let flies = client.hook.spec().flies;
                let gone = if back {
                    gone - partial * flies * 1.5
                } else {
                    gone + partial * flies
                };
                let at = rules::hangs(hand, to, 0.0, (gone / far).clamp(0.02, 1.0));
                rope(&mut quads, eye, hand, at, 0.6, client.hook, light(hand));
            }
            Own::Holds {
                anchor,
                rope: length,
                ..
            } => {
                let slack = length - rules::len(rules::sub(hand, anchor));
                rope(
                    &mut quads,
                    eye,
                    hand,
                    anchor,
                    slack - 0.6,
                    client.hook,
                    light(hand),
                );
            }
        }
    }
    drop(client);
    if !quads.is_empty() {
        // What a full view refuses goes without for that frame.
        let _ = event.draw.quads(&quads);
    }
}

/// What is in reach, beside the crosshair, and the keys the first times.
pub fn hud(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    let client = lock();
    let [width, tall] = draw.size();
    let (x, y) = ((width / 2.0).floor(), (tall / 2.0).floor());
    if let Own::Holds { since, .. } = client.own {
        if client.taught <= 3 && client.ticks - since < 160 {
            let key = |name: &str| Text::new(text::TextContent::Keybind(name.into()));
            let keys = vec![key("key.jump"), key("key.sneak"), key("key.use")];
            let line = Text::translate(format!("{ID}.hud.keys"), keys);
            let line = host.text_string(&line).unwrap_or_default();
            let at = [
                ((width - draw.text_width(&line)) / 2.0).floor(),
                tall - 72.0,
            ];
            draw.text(&line, at, 0xFFFF_FFFF, true);
        }
        return;
    }
    let (Some((far, meets)), Own::Home) = (client.aim, client.own) else {
        return;
    };
    let color = if meets { 0xD060_E070 } else { 0x60FF_FFFF };
    // Four corners around the crosshair.
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let (cx, cy) = (x + sx * 9.0, y + sy * 9.0);
        draw.fill([if sx < 0.0 { cx } else { cx - 3.0 }, cy, 4.0, 1.0], color);
        draw.fill([cx, if sy < 0.0 { cy } else { cy - 3.0 }, 1.0, 4.0], color);
    }
    if meets {
        let far = format!("{far:.0} m");
        draw.text_scaled(&far, [x + 13.0, y - 3.0], 0xD0FF_FFFF, true, 0.75);
    }
}
