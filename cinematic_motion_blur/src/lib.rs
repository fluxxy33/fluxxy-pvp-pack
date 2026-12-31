//! Motion Blur: the picture is smeared along the way the view turns, as a film camera would.
//!
//! Two blurs, each with its strength, and both as strong at 60 frames a second as at 500: the
//! camera's, worked out from the turn itself, and a trail behind all that moves. It only draws.
mod rules;

use mod_api::*;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

const ID: &str = "cinematic_motion_blur";
const TOGGLE: &str = "toggle";

struct State {
    on: bool,
    camera: f32,
    trail: f32,
    sharp_hand: bool,
    /// The frame before: its time in milliseconds and its yaw and pitch.
    before: Option<(u64, [f32; 2])>,
    /// Seconds a frame takes, evened out: the clock only counts whole milliseconds.
    frame: f32,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| {
    Mutex::new(State {
        on: true,
        camera: 0.5,
        trail: 0.0,
        sharp_hand: true,
        before: None,
        frame: 1.0 / 60.0,
    })
});

fn lock() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn settings(host: &dyn ClientHost) {
    let part = |key, default| {
        host.setting_f64(key)
            .map_or(default, |v| v as f32 / 100.0)
            .clamp(0.0, 1.0)
    };
    let mut state = lock();
    state.on = host.setting_bool("enabled").unwrap_or(true);
    state.camera = part("camera", 0.5);
    state.trail = part("trail", 0.0);
    state.sharp_hand = host.setting_bool("sharp_hand").unwrap_or(true);
    state.before = None;
}

fn chain(path: &str, params: [f32; 4]) -> Option<ModPostEffect> {
    let id = Identifier::parse(&format!("{ID}:{path}")).ok()?;
    Some(ModPostEffect::new(id, params))
}

#[derive(Default)]
struct MotionBlur;

#[mod_api::horizon_mod]
impl Hooks for MotionBlur {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let label = |key: &str| format!("{ID}.setting.{key}");
        for setting in [
            SettingSpec::toggle("enabled", label("enabled"), true),
            SettingSpec::range("camera", label("camera"), 0.0, 100.0, 5.0, 50.0),
            SettingSpec::range("trail", label("trail"), 0.0, 100.0, 5.0, 0.0),
            SettingSpec::toggle("sharp_hand", label("sharp_hand"), true),
        ] {
            let about = format!("{}.tooltip", setting.label);
            // A refused setting keeps its default.
            let _ = r.register_setting(setting.tooltip(about));
        }
        r.register_key_mapping(
            KeyRegistration::new(TOGGLE, "key.keyboard.unknown")
                .label(&format!("{ID}.key.{TOGGLE}"))
                .context(KeyConflictContext::InGame),
        );
    }

    fn client_player_logging_in(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingInEvent,
    ) {
        settings(&*host);
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, _: &mut SettingChangedEvent<'_>) {
        settings(&*host);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        if host.consume_click(ID, TOGGLE) {
            let mut state = lock();
            state.on = !state.on;
            state.before = None;
        }
    }

    fn mod_post_effects(&self, host: &dyn ClientHost, event: &mut ModPostEffectsEvent<'_>) {
        let mut state = lock();
        if !state.on || state.camera <= 0.0 && state.trail <= 0.0 {
            return;
        }
        let Some([yaw, pitch]) = host.local_rotation() else {
            state.before = None;
            return;
        };
        // From the front, the camera nods the other way.
        let front = host.camera_type() == CameraType::ThirdPersonFront;
        let view = [yaw, if front { -pitch } else { pitch }];
        let now = host.millis();
        let Some((then, last)) = state.before.replace((now, view)) else {
            return;
        };
        let passed = now.saturating_sub(then) as f32 / 1000.0;
        if passed > 0.25 {
            return; // The game stood still: what was before is another picture.
        }
        state.frame += (passed - state.frame) * 0.2;
        let frame = state.frame.max(0.001);
        // The player's own Distortion Effects setting has its say.
        let scale = event.distortion_scale.clamp(0.0, 1.0);
        if let Some([x, y, z]) = rules::turn(last, view, frame, state.camera * scale) {
            let fov = host.camera().map_or(70.0, |c| c.fov_degrees);
            let lens = (fov.clamp(1.0, 170.0).to_radians() / 2.0).tan();
            let sharp = state.sharp_hand && host.camera_type().is_first_person();
            let lens = if sharp { lens } else { -lens };
            event.effects.extend(chain("camera", [x, y, z, lens]));
        }
        if state.trail > 0.0 {
            let stays = rules::trail(frame, state.trail * scale);
            event.effects.extend(chain("trail", [stays, 0.0, 0.0, 0.0]));
        }
    }
}
