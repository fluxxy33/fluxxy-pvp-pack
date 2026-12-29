//! What dread does to the player's own screen and ears.
use crate::rules;
use crate::{ID, State};
use mod_api::*;
use std::sync::{Mutex, MutexGuard, PoisonError};

struct Client {
    ticks: u64,
    /// What the server last said, and the same eased.
    dread: f32,
    shown: f32,
    hunted: bool,
    chase: f32,
    it: Option<u32>,
    beat: u64,
    music: Option<SoundRef>,
}

static CLIENT: Mutex<Client> = Mutex::new(Client {
    ticks: 0,
    dread: 0.0,
    shown: 0.0,
    hunted: false,
    chase: 0.0,
    it: None,
    beat: 0,
    music: None,
});

fn lock() -> MutexGuard<'static, Client> {
    CLIENT.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn told(state: &State) {
    let mut client = lock();
    client.dread = state.dread.clamp(0.0, 1.0);
    client.hunted = state.hunted;
    client.it = u32::try_from(state.it.0).ok();
}

pub fn clear() {
    let mut client = lock();
    (
        client.dread,
        client.shown,
        client.chase,
        client.hunted,
        client.it,
    ) = (0.0, 0.0, 0.0, false, None);
    client.music = None;
}

pub fn tick(host: &mut dyn ClientHost) {
    let Some(me) = host.local_player().map(PlayerRef::entity) else {
        return;
    };
    let mut client = lock();
    client.ticks += 1;
    client.shown += (client.dread - client.shown) * 0.04;
    let chase = f32::from(u8::from(client.hunted));
    client.chase += (chase - client.chase).clamp(-0.02, 0.06);
    let sounds = host.setting_bool("sounds").unwrap_or(true);
    let Some(at) = me.position(&*host) else {
        return;
    };
    // The heart: by how near it is, or slow with dread alone.
    let far = client
        .it
        .and_then(|it| host.entity(it))
        .and_then(|it| it.position(&*host));
    let far = far.map(|it| rules::len(rules::sub(it, at)));
    let slow = (client.shown > 0.55).then_some((0.3 * client.shown, 26));
    if let Some((volume, wait)) = far.and_then(rules::heart).or(slow).filter(|_| sounds)
        && client.ticks >= client.beat
    {
        client.beat = client.ticks + wait;
        let beat =
            SoundPlay::at(&format!("{ID}:heart"), SoundSource::Ambient, at).with_volume(volume);
        let _ = host.play_local_sound(&beat, 0);
    }
    let volume = client.chase * 0.8;
    match client.music {
        Some(music) if client.chase <= 0.0 || !sounds => {
            music.stop(host);
            client.music = None;
        }
        Some(music) => {
            music.fade(host, volume, 4);
        }
        None if client.chase > 0.0 && sounds => {
            let mut music = SoundPlay::at(&format!("{ID}:chase"), SoundSource::Ambient, at)
                .with_volume(volume)
                .looping(0);
            music.relative = true;
            client.music = host.play_local_sound(&music, 0);
        }
        None => {}
    }
}

/// The dark comes closer with dread, and very close in a chase.
fn near(client: &Client) -> f32 {
    ((client.shown - 0.3).max(0.0) * 0.7).max(client.chase * 0.85)
}

pub fn fog_color(host: &dyn ClientHost, fog: FogType, rgb: &mut [f32; 3]) {
    if fog == FogType::Atmospheric && host.setting_bool("fog").unwrap_or(true) {
        let client = lock();
        let black = (near(&client) * 1.3).min(1.0);
        // A chase has blood in it.
        for (c, to) in rgb.iter_mut().zip([0.05 * client.chase, 0.0, 0.0]) {
            *c += (to - *c) * black;
        }
    }
}

pub fn fog(host: &dyn ClientHost, kind: FogType, fog: &mut mod_api::client::fog::FogData) {
    if kind == FogType::Atmospheric && host.setting_bool("fog").unwrap_or(true) {
        let t = near(&lock());
        if t > 0.0 {
            let far = fog.environmental_end.min(fog.render_distance_end).min(96.0);
            fog.environmental_start = fog.environmental_start.min(far) * (1.0 - t);
            fog.environmental_end = (far + (15.0 - far) * t).max(fog.environmental_start + 1.0);
        }
    }
}

pub fn shake(host: &dyn ClientHost, partial: f32, shake: &mut Shake) {
    let client = lock();
    let power = client.chase * host.setting_f64("shake").unwrap_or(100.0) as f32 / 100.0;
    if power > 0.01 {
        let time = client.ticks as f32 + partial;
        shake.pitch += (time * 0.9).sin() * 0.35 * power;
        shake.roll += (time * 0.63).sin() * 0.6 * power;
    }
}
