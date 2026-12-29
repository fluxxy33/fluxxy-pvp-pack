//! What a player with the mod sees and hears: the funnel, the fireballs, the sky and the shaking.
use crate::rules::{self, Dice, Kind, Meteor, V3};
use mod_api::client::fog::FogType;
use mod_api::*;
use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Ticks between two news of a disaster, which are drawn from one to the next.
pub const NEWS: u64 = 5;
/// Ticks without news after which it is over.
const SILENCE: u64 = 40;
/// Sides of a funnel's ring, and rings.
const SIDES: usize = 20;
const RINGS: usize = 18;

pub struct Seen {
    pub kind: Kind,
    from: V3,
    at: V3,
    was: f64,
    power: f64,
    heard: u64,
    sound: Option<SoundRef>,
}

/// A meteor in the sky, then its blast.
struct Fire {
    meteor: Meteor,
    /// Only a light: it is gone before it reaches the ground.
    burns_up: bool,
    since: u64,
    whistled: bool,
}

pub struct Client {
    pub ticks: u64,
    me: Option<u32>,
    seen: BTreeMap<i32, Seen>,
    fires: Vec<Fire>,
    /// Shaking a blast left, which fades.
    jolt: f64,
    pipeline: Option<RenderPipelineRef>,
    shake: f64,
    eye: V3,
}

static CLIENT: Mutex<Client> = Mutex::new(Client {
    ticks: 0,
    me: None,
    seen: BTreeMap::new(),
    fires: Vec::new(),
    jolt: 0.0,
    pipeline: None,
    shake: 1.0,
    eye: [0.0; 3],
});

pub fn lock() -> MutexGuard<'static, Client> {
    CLIENT.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn pipeline_id() -> Identifier {
    Identifier::parse("natural_disasters:storm").expect("a valid id")
}

fn far(a: V3, b: V3) -> f64 {
    let square: f64 = a.iter().zip(&b).map(|(a, b)| (a - b) * (a - b)).sum();
    square.sqrt()
}

fn mix(a: V3, b: V3, t: f64) -> V3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn argb(alpha: f64, rgb: u32) -> u32 {
    ((alpha.clamp(0.0, 1.0) * 255.0) as u32) << 24 | rgb
}

impl Client {
    pub fn news(&mut self, id: i32, kind: Kind, at: V3, power: f64) {
        let ticks = self.ticks;
        let seen = self.seen.entry(id).or_insert(Seen {
            kind,
            from: at,
            at,
            was: 0.0,
            power: 0.0,
            heard: ticks,
            sound: None,
        });
        (seen.from, seen.was) = seen.now(ticks, 0.0);
        (seen.at, seen.power, seen.heard) = (at, power.clamp(0.0, 1.0), ticks);
    }

    pub fn meteor(&mut self, from: V3, to: V3, size: f64) {
        let meteor = Meteor {
            from,
            to,
            lands: 0,
            size: size.clamp(0.0, 8.0),
        };
        if self.fires.len() < 64 {
            self.fires.push(Fire {
                meteor,
                burns_up: false,
                since: self.ticks,
                whistled: false,
            });
        }
    }

    /// The strongest one of `kind` going on.
    pub fn power(&self, kind: Kind, partial: f64) -> f64 {
        self.seen
            .values()
            .filter(|seen| seen.kind == kind)
            .map(|seen| seen.now(self.ticks, partial).1)
            .fold(0.0, f64::max)
    }

    fn shaking(&self, partial: f64) -> f64 {
        let of = |seen: &Seen| {
            let (at, power) = seen.now(self.ticks, partial);
            rules::shaking(seen.kind, far(at, self.eye), power)
        };
        let steady = self.seen.values().map(of).fold(0.0, f64::max);
        (steady + self.jolt) * self.shake
    }
}

impl Seen {
    fn now(&self, ticks: u64, partial: f64) -> (V3, f64) {
        let since = ticks.saturating_sub(self.heard) as f64 + partial;
        let t = (since / NEWS as f64).min(1.0);
        let mut power = self.was + (self.power - self.was) * t;
        // Silent, it fades rather than stops.
        if since > SILENCE as f64 / 2.0 {
            power *= (2.0 - 2.0 * since / SILENCE as f64).max(0.0);
        }
        (mix(self.from, self.at, t), power)
    }
}

pub fn settings(host: &dyn ClientHost, client: &mut Client) {
    client.shake = host.setting_f64("shake").unwrap_or(100.0) / 100.0;
}

pub fn resolve(host: &dyn ClientHost) {
    // Without it the particles the server sends still show the storm.
    lock().pipeline = host.render_assets().render_pipeline(&pipeline_id()).ok();
}

pub fn tick(host: &mut dyn ClientHost) {
    let me = host.local_player();
    let mut client = lock();
    let client = &mut *client;
    client.ticks += 1;
    let id = me.map(|me| me.entity().id());
    if client.me != id {
        client.me = id;
        for seen in std::mem::take(&mut client.seen).into_values() {
            if let Some(sound) = seen.sound {
                sound.fade(host, 0.0, 5);
            }
        }
        client.fires.clear();
        client.jolt = 0.0;
        settings(&*host, client);
    }
    let Some(eye) = me.and_then(|me| me.entity().position(&*host)) else {
        return;
    };
    client.eye = eye;
    client.jolt *= 0.9;
    let ticks = client.ticks;
    let loud = host.setting_bool("sound").unwrap_or(true);
    client.seen.retain(|_, seen| {
        let over = ticks - seen.heard > SILENCE;
        let (at, power) = seen.now(ticks, 0.0);
        let (name, pitch, reach) = match seen.kind {
            Kind::Tornado => ("minecraft:item.elytra.flying", 0.55, 110.0),
            Kind::Superstorm => ("minecraft:item.elytra.flying", 0.7, f64::MAX),
            Kind::Blizzard => ("minecraft:item.elytra.flying", 0.95, f64::MAX),
            Kind::Volcano => ("minecraft:block.lava.ambient", 0.5, 90.0),
            _ => return !over,
        };
        let near = if reach == f64::MAX {
            0.35
        } else {
            (1.0 - far(at, eye) / reach).max(0.0)
        };
        let volume = if over || !loud {
            0.0
        } else {
            (near * power) as f32
        };
        match seen.sound {
            Some(sound) => {
                sound.fade(host, volume, NEWS as u32);
            }
            None if volume > 0.0 => {
                let mut sound = SoundPlay::at(name, SoundSource::Weather, eye)
                    .with_volume(volume)
                    .with_pitch(pitch)
                    .looping(0);
                sound.relative = true;
                seen.sound = host.play_local_sound(&sound, 0);
            }
            None => {}
        }
        !over
    });
    let mut jolt = 0.0_f64;
    // Between those that land, others burn up high above.
    let mut dice = Dice(ticks);
    if client.power(Kind::Meteors, 0.0) > 0.3 && client.fires.len() < 40 && dice.one_in(3) {
        let mut to = dice.around(eye, 50.0, 170.0);
        to[1] = eye[1] + dice.between(20.0, 60.0);
        // All from about one side of the sky, as in a true shower.
        let from = [
            to[0] + dice.between(35.0, 65.0),
            to[1] + 90.0,
            to[2] + dice.between(15.0, 45.0),
        ];
        let meteor = Meteor {
            from,
            to,
            lands: 0,
            size: dice.between(0.6, 1.3),
        };
        client.fires.push(Fire {
            meteor,
            burns_up: true,
            since: ticks,
            whistled: false,
        });
    }
    client.fires.retain_mut(|fire| {
        let age = ticks - fire.since;
        if fire.burns_up {
            return age < rules::FLIGHT as u64;
        }
        let away = far(fire.meteor.to, eye);
        if age == rules::FLIGHT as u64 {
            jolt = jolt.max(fire.meteor.size * 0.35 * (1.0 - away / 90.0).max(0.0));
        }
        if !fire.whistled && loud && age > 12 && away < 80.0 {
            fire.whistled = true;
            let whistle = SoundPlay::at(
                "minecraft:entity.firework_rocket.launch",
                SoundSource::Weather,
                fire.meteor.to,
            )
            .with_volume(4.0)
            .with_pitch(0.5);
            let _ = host.play_local_sound(&whistle, 0);
        }
        age < rules::FLIGHT as u64 + 30
    });
    client.jolt = client.jolt.max(jolt);
}

pub fn shake(partial: f32, shake: &mut Shake) {
    let client = lock();
    let power = client.shaking(f64::from(partial)) as f32;
    if power < 0.005 {
        return;
    }
    let time = client.ticks as f32 + partial;
    let wave = |speed: f32, from: f32| {
        (time * speed + from).sin() * 0.6 + (time * speed * 2.3 + from).sin() * 0.4
    };
    shake.pitch += wave(1.7, 0.0) * 1.6 * power;
    shake.yaw += wave(1.3, 2.0) * 1.2 * power;
    shake.roll += wave(1.1, 4.0) * 1.8 * power;
    shake.offset[1] += wave(2.1, 1.0) * 0.08 * power;
}

/// The sky: thunderclouds over a tornado or a superstorm, snow in a blizzard.
pub fn sky(event: &mut SkyEnvironmentEvent) {
    let client = lock();
    let partial = f64::from(event.partial);
    let dark = client
        .power(Kind::Tornado, partial)
        .max(client.power(Kind::Superstorm, partial));
    let cloudy = dark.max(client.power(Kind::Blizzard, partial));
    event.rain = event.rain.max(cloudy as f32);
    event.thunder = event.thunder.max(dark as f32);
}

pub fn fog_color(partial: f32, fog: FogType, rgb: &mut [f32; 3]) {
    if fog != FogType::Atmospheric {
        return;
    }
    let client = lock();
    let mut blend = |kind: Kind, to: [f32; 3], most: f64| {
        let t = (client.power(kind, f64::from(partial)) * most) as f32;
        for (c, to) in rgb.iter_mut().zip(to) {
            *c += (to - *c) * t;
        }
    };
    blend(Kind::BloodMoon, [0.36, 0.02, 0.03], 0.9);
    blend(Kind::Blizzard, [0.86, 0.9, 0.95], 0.85);
    blend(Kind::Volcano, [0.3, 0.2, 0.17], 0.55);
    blend(Kind::Meteors, [0.4, 0.2, 0.12], 0.3);
}

pub fn fog(partial: f32, kind: FogType, fog: &mut mod_api::client::fog::FogData) {
    if kind != FogType::Atmospheric {
        return;
    }
    let client = lock();
    let mut close = |kind: Kind, start: f32, end: f32| {
        let t = client.power(kind, f64::from(partial)) as f32;
        if t > 0.0 {
            // From the usual distance, or from far when there is none.
            let far = fog.environmental_end.min(fog.render_distance_end);
            fog.environmental_start = fog.environmental_start.min(far) * (1.0 - t) + start * t;
            fog.environmental_end = (far + (end - far) * t).max(fog.environmental_start + 1.0);
        }
    };
    close(Kind::Blizzard, 2.0, 34.0);
    close(Kind::BloodMoon, 24.0, 150.0);
}

/// A quad of the storm shader: `u` tells which part of a disaster it is.
type Quads = Vec<PipelineQuad>;

/// A surface that turns about `foot`'s axis, given its radius and its axis' offset up its height.
struct Shell {
    part: f32,
    color: u32,
    high: f64,
    rings: usize,
}

fn shell(
    quads: &mut Quads,
    foot: V3,
    eye: V3,
    shell: &Shell,
    place: impl Fn(f64) -> (f64, [f64; 2]),
) {
    let ring = |r: usize| {
        let up = shell.high * r as f64 / shell.rings as f64;
        let (radius, [dx, dz]) = place(up);
        (up, radius, [foot[0] + dx, foot[2] + dz])
    };
    let mut made: Vec<(f64, PipelineQuad)> = Vec::with_capacity(shell.rings * SIDES);
    for r in 0..shell.rings {
        let (low, high) = (ring(r), ring(r + 1));
        for side in 0..SIDES {
            let corner = |(up, radius, [x, z]): (f64, f64, [f64; 2]), side: usize| {
                let turn = side as f64 / SIDES as f64 * TAU;
                [
                    x + turn.cos() * radius,
                    foot[1] + up,
                    z + turn.sin() * radius,
                ]
            };
            let corners = [
                corner(high, side),
                corner(low, side),
                corner(low, side + 1),
                corner(high, side + 1),
            ];
            let u = |side: usize| shell.part + side as f32 / SIDES as f32;
            let v = |r: usize| r as f32 / shell.rings as f32;
            let uv = [
                [u(side), v(r + 1)],
                [u(side), v(r)],
                [u(side + 1), v(r)],
                [u(side + 1), v(r + 1)],
            ];
            // `u` of the last side ends a hair before the next part's.
            let uv = uv.map(|[u, v]| [u.min(shell.part + 0.9999), v]);
            made.push((
                far(mix(corners[0], corners[2], 0.5), eye),
                PipelineQuad::new(corners, uv, shell.color),
            ));
        }
    }
    // Light over light: the farthest first.
    made.sort_by(|a, b| b.0.total_cmp(&a.0));
    quads.extend(made.into_iter().map(|(_, quad)| quad));
}

/// A square that faces the eye.
fn facing(quads: &mut Quads, at: V3, eye: V3, half: f64, part: f32, color: u32) {
    let to = far(at, eye).max(0.01);
    let d: V3 = std::array::from_fn(|i| (at[i] - eye[i]) / to);
    let flat = d[0].hypot(d[2]).max(0.01);
    let right = [-d[2] / flat, 0.0, d[0] / flat];
    let up = [-d[0] * d[1] / flat, flat, -d[2] * d[1] / flat];
    let corner =
        |r: f64, u: f64| std::array::from_fn(|i| at[i] + (right[i] * r + up[i] * u) * half);
    let corners = [
        corner(-1.0, 1.0),
        corner(-1.0, -1.0),
        corner(1.0, -1.0),
        corner(1.0, 1.0),
    ];
    let uv = [
        [part, 1.0],
        [part, 0.0],
        [part + 0.9999, 0.0],
        [part + 0.9999, 1.0],
    ];
    quads.push(PipelineQuad::new(corners, uv, color));
}

/// The parts of the shader, by the whole part of `u`.
const FUNNEL: f32 = 0.0;
const DUST: f32 = 2.0;
const FIREBALL: f32 = 4.0;
const TAIL: f32 = 6.0;
const RING: f32 = 8.0;
const PLUME: f32 = 10.0;
const MOON: f32 = 12.0;
const CLOUD: f32 = 14.0;

fn tornado(quads: &mut Quads, foot: V3, eye: V3, power: f64, time: f64) {
    let solid = power * (1.0 - far(foot, eye) / 260.0).clamp(0.0, 1.0).sqrt();
    let bend = move |up: f64| {
        let lean = up * 0.05;
        [
            (up * 0.07 - time * 0.045).sin() * lean,
            (up * 0.06 - time * 0.038).cos() * lean,
        ]
    };
    // It comes down from the cloud as it wakes.
    let hangs = rules::TALL * (1.0 - power).powi(2) * 0.8;
    let cloud = Shell {
        part: CLOUD,
        color: argb(solid, 0x4A4D52),
        high: 6.0,
        rings: 3,
    };
    let above = [foot[0], foot[1] + rules::TALL - 5.0, foot[2]];
    shell(quads, above, eye, &cloud, |up| {
        (
            rules::funnel(rules::TALL, power) * (1.0 + up * 0.45),
            bend(rules::TALL - 5.0 + up),
        )
    });
    let base = [foot[0], foot[1] + hangs, foot[2]];
    for (wide, color, alpha) in [(1.0, 0x5B5750, 0.95), (1.35, 0x7B756B, 0.45)] {
        let wall = Shell {
            part: FUNNEL,
            color: argb(solid * alpha, color),
            high: rules::TALL - hangs,
            rings: RINGS,
        };
        shell(quads, base, eye, &wall, |up| {
            (rules::funnel(up + hangs, power) * wide, bend(up + hangs))
        });
    }
    if power > 0.4 {
        let dust = Shell {
            part: DUST,
            color: argb(solid * (power - 0.4) * 1.5, 0x8A7A62),
            high: 9.0,
            rings: 4,
        };
        shell(quads, foot, eye, &dust, |up| (4.0 + up * 1.1, bend(up)));
    }
}

fn volcano(quads: &mut Quads, foot: V3, eye: V3, power: f64) {
    let solid = power * (1.0 - far(foot, eye) / 280.0).clamp(0.0, 1.0).sqrt();
    let plume = Shell {
        part: PLUME,
        color: argb(solid * 0.9, 0x3A3431),
        high: 70.0,
        rings: 14,
    };
    let mouth = [foot[0], foot[1] + 12.0, foot[2]];
    shell(quads, mouth, eye, &plume, |up| {
        (2.5 + up * 0.2 + (up * 0.03).powi(3), [up * 0.18, up * 0.07])
    });
}

fn meteors(quads: &mut Quads, fires: &[Fire], ticks: u64, partial: f64, eye: V3) {
    for fire in fires {
        let Meteor { from, to, size, .. } = fire.meteor;
        let age = (ticks - fire.since) as f64 + partial;
        let t = age / rules::FLIGHT as f64;
        if t < 1.0 {
            let lit = if fire.burns_up { 1.0 - t.powi(3) } else { 1.0 };
            let at = mix(from, to, t);
            let back = mix(from, to, t - 0.22 - 0.05 * size);
            // The tail lies along its way and faces the eye.
            let along: V3 = std::array::from_fn(|i| at[i] - back[i]);
            let look: V3 = std::array::from_fn(|i| at[i] - eye[i]);
            let side = [
                along[1] * look[2] - along[2] * look[1],
                along[2] * look[0] - along[0] * look[2],
                along[0] * look[1] - along[1] * look[0],
            ];
            let wide = size * 1.1 / far(side, [0.0; 3]).max(0.01);
            let edge = |at: V3, s: f64| std::array::from_fn(|i| at[i] + side[i] * s * wide);
            let corners = [
                edge(back, -1.0),
                edge(at, -1.0),
                edge(at, 1.0),
                edge(back, 1.0),
            ];
            let uv = [
                [TAIL, 1.0],
                [TAIL, 0.0],
                [TAIL + 0.9999, 0.0],
                [TAIL + 0.9999, 1.0],
            ];
            quads.push(PipelineQuad::new(corners, uv, argb(lit, 0xFF7A1E)));
            facing(quads, at, eye, size * 1.9, FIREBALL, argb(lit, 0xFFB347));
        } else if !fire.burns_up {
            let after = (age - rules::FLIGHT as f64) / 30.0;
            let half = size * (2.0 + 9.0 * after.sqrt());
            let [x, y, z] = [to[0], to[1] + 0.6, to[2]];
            let corners = [
                [x - half, y, z - half],
                [x - half, y, z + half],
                [x + half, y, z + half],
                [x + half, y, z - half],
            ];
            let uv = [
                [RING, 0.0],
                [RING, 1.0],
                [RING + 0.9999, 1.0],
                [RING + 0.9999, 0.0],
            ];
            quads.push(PipelineQuad::new(corners, uv, argb(1.0 - after, 0xFFC27A)));
            if after < 0.35 {
                let glow = argb(1.0 - after / 0.35, 0xFFD9A0);
                facing(
                    quads,
                    [x, y + 1.0, z],
                    eye,
                    size * (2.5 + 8.0 * after),
                    FIREBALL,
                    glow,
                );
            }
        }
    }
}

/// Where a moon at `angle` degrees is from the eye: overhead at 0, west at 90.
fn moon(angle: f64) -> V3 {
    let (sin, cos) = angle.to_radians().sin_cos();
    [-sin, cos, 0.0]
}

/// Rain has no place in a blizzard over warm land: only its own flakes fly there.
pub fn dry_snow(host: &dyn ClientHost) -> bool {
    let (eye, power) = {
        let client = lock();
        (client.eye, client.power(Kind::Blizzard, 0.0))
    };
    let falls = |level: LevelRef| level.precipitation_at(host, eye.map(|at| at.floor() as i32));
    power > 0.0
        && host.client_session().client_level().and_then(falls) != Some(BiomePrecipitation::Snow)
}

pub fn draw(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    let client = lock();
    let Some(pipeline) = client.pipeline else {
        return;
    };
    if client.seen.is_empty() && client.fires.is_empty() {
        return;
    }
    let (eye, partial) = (event.view.camera, f64::from(event.view.partial_tick));
    let mut quads = Quads::new();
    for seen in client.seen.values() {
        let (at, power) = seen.now(client.ticks, partial);
        match seen.kind {
            _ if power <= 0.0 => {}
            Kind::Tornado => tornado(&mut quads, at, eye, power, client.ticks as f64 + partial),
            Kind::Volcano => volcano(&mut quads, at, eye, power),
            Kind::BloodMoon => {
                let level = host.client_session().client_level();
                let angle = match level.and_then(|level| {
                    level.environment_value(host, "minecraft:visual/moon_angle", eye)
                }) {
                    Some(EnvironmentValue::Float(angle)) => angle.into(),
                    _ => continue,
                };
                let to = moon(angle);
                if to[1] > -0.1 {
                    let at = std::array::from_fn(|i| eye[i] + to[i] * 240.0);
                    facing(&mut quads, at, eye, 74.0, MOON, argb(power, 0xC4161C));
                }
            }
            _ => {}
        }
    }
    meteors(&mut quads, &client.fires, client.ticks, partial, eye);
    // What a full view refuses goes without for that frame.
    let _ = event.draw.pipeline_quads(pipeline, &quads);
}

/// Snow blown past the eye, more than any weather has.
pub fn snowflakes(host: &mut dyn ClientHost, particle: Option<ParticleKey>) {
    let (power, eye, ticks) = {
        let client = lock();
        (client.power(Kind::Blizzard, 0.0), client.eye, client.ticks)
    };
    let (Some(particle), true) = (particle, power > 0.2) else {
        return;
    };
    let mut dice = Dice(ticks);
    for _ in 0..(power * 45.0) as u32 {
        let at = [
            eye[0] + dice.between(-14.0, 6.0),
            eye[1] + dice.between(-1.0, 8.0),
            eye[2] + dice.between(-10.0, 10.0),
        ];
        let blown = [
            dice.between(0.5, 0.9),
            dice.between(-0.12, 0.02),
            dice.between(-0.1, 0.2),
        ];
        let _ = host.add_particle(&ParticleOptions::simple(particle), at, blown);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn client() -> Client {
        Client {
            ticks: 100,
            me: None,
            seen: BTreeMap::new(),
            fires: Vec::new(),
            jolt: 0.0,
            pipeline: None,
            shake: 1.0,
            eye: [0.0; 3],
        }
    }

    #[test]
    fn it_moves_smoothly_from_news_to_news_then_fades() {
        let mut client = client();
        client.news(1, Kind::Tornado, [0.0; 3], 1.0);
        client.ticks += NEWS;
        client.news(1, Kind::Tornado, [10.0, 0.0, 0.0], 1.0);
        client.ticks += 2;
        let (at, power) = client.seen[&1].now(client.ticks, 0.5);
        assert_eq!((at[0], power), (5.0, 1.0));
        client.ticks += SILENCE;
        assert_eq!(client.power(Kind::Tornado, 0.0), 0.0);
    }

    #[test]
    fn a_full_sky_stays_within_a_frames_quads() {
        let mut quads = Quads::new();
        for at in [[0.0; 3], [90.0, 0.0, 0.0]] {
            tornado(&mut quads, at, [0.0, 65.0, 0.0], 1.0, 50.0);
        }
        volcano(&mut quads, [50.0, 0.0, 0.0], [0.0; 3], 1.0);
        // Every mod shares 4,096 a frame.
        assert!(quads.len() < 2600, "{}", quads.len());
        assert!(
            quads
                .iter()
                .flat_map(|q| q.corners)
                .flatten()
                .all(f64::is_finite)
        );
    }

    #[test]
    fn the_moon_sets_in_the_west() {
        assert!(moon(0.0)[1] > 0.999);
        assert!(moon(90.0)[0] < -0.999);
        assert!(moon(270.0)[0] > 0.999);
    }
}
