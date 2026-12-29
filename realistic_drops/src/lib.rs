//! Realistic Item Drops: dropped items tumble as they fall and lie on the ground, instead of
//! hovering and spinning.
//!
//! It only changes how this window draws them: picking them up, merging and despawning stay the
//! game's.
mod rules;

use mod_api::*;
use rules::Tilt;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

const ID: &str = "realistic_drops";
const DISCORD: &str = "https://discord.com/invite/K5HhUzF38W";
/// Ticks after which an item no longer drawn is forgotten.
const FORGET: u32 = 40;
/// A dropped block's middle and a dropped picture's, in blocks above the item, as the game's
/// models place them for `ground`.
const CUBE_MIDDLE: f32 = 3.0 / 16.0;
const SHEET_MIDDLE: f32 = 2.0 / 16.0;

struct Fall {
    height: Option<f64>,
    tilt: Tilt,
    unseen: u32,
}

struct State {
    falls: HashMap<u32, Fall>,
    /// Whether an item is a flat picture; none until a tick has read its model.
    flat: HashMap<ItemKey, Option<bool>>,
    scale: f32,
    tumbles: bool,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| {
    Mutex::new(State {
        falls: HashMap::new(),
        flat: HashMap::new(),
        scale: 1.0,
        tumbles: true,
    })
});

fn lock() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn is_flat(host: &dyn ClientHost, item: ItemKey) -> bool {
    rules::is_flat(&item.id(host), |space, path| {
        let id = Identifier::parse(&format!("{space}:{path}")).ok()?;
        let bytes = host.resource(PackType::ClientResources, &id)?;
        String::from_utf8(bytes).ok()
    })
}

/// The copies of `stack`, lying about the pose's origin and turned by `tilt`.
fn draw(
    draw: &mut dyn BlockEntityDrawContext,
    stack: &ItemStack,
    id: u32,
    flat: bool,
    tilt: f32,
    scale: f32,
) {
    draw.push();
    draw.scale([scale; 3]);
    for copy in 0..rules::copies(stack.count()) {
        let (place, turn) = if flat {
            rules::sheet(id, copy)
        } else {
            rules::cube(id, copy)
        };
        draw.push();
        draw.translate(place);
        draw.rotate_about([0.0, 1.0, 0.0], turn, [0.0; 3]);
        if flat {
            // Its middle on the ground, then laid on its back.
            draw.rotate_about([1.0, 0.0, 0.0], tilt - 90.0, [0.0; 3]);
            draw.translate([0.0, -SHEET_MIDDLE, 0.0]);
        } else {
            draw.rotate_about([1.0, 0.0, 0.0], tilt, [0.0, 0.125, 0.0]);
            draw.translate([0.0, 0.125 - CUBE_MIDDLE, 0.0]);
        }
        draw.item(stack, ItemDisplayContext::Ground, None, id as i32);
        draw.pop();
    }
    draw.pop();
}

#[derive(Default)]
struct RealisticDrops;

impl RealisticDrops {
    fn settings(host: &dyn ClientHost) {
        let mut state = lock();
        state.scale = host.setting_f64("size").unwrap_or(100.0) as f32 / 100.0;
        state.tumbles = host.setting_bool("tumble").unwrap_or(true);
    }
}

#[mod_api::horizon_mod]
impl Hooks for RealisticDrops {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let label = |key: &str| format!("{ID}.setting.{key}");
        let open = [label("discord.open"), label("discord.open")];
        for setting in [
            SettingSpec::range("size", label("size"), 50.0, 200.0, 10.0, 100.0),
            SettingSpec::toggle("tumble", label("tumble"), true),
            // Either choice opens it: settings have no buttons.
            SettingSpec::choice("discord", label("discord"), open, 0),
        ] {
            let about = format!("{}.tooltip", setting.label);
            // A refused setting keeps its default.
            let _ = r.register_setting(setting.tooltip(about));
        }
    }

    fn client_player_logging_in(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingInEvent,
    ) {
        Self::settings(&*host);
        lock().falls.clear();
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut SettingChangedEvent<'_>) {
        if event.key == "discord" {
            host.open_url(DISCORD);
        }
        Self::settings(&*host);
    }

    fn client_resources_reloaded(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
        // Another pack may give an item another model.
        lock().flat.clear();
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        if host.is_paused() {
            return;
        }
        let mut state = lock();
        let tumbles = state.tumbles;
        for (item, flat) in &mut state.flat {
            flat.get_or_insert_with(|| is_flat(&*host, *item));
        }
        state.falls.retain(|id, fall| {
            fall.unseen += 1;
            let at = host.entity(*id).and_then(|item| item.position(&*host));
            let height = at.map(|at| at[1]);
            let went = height
                .zip(fall.height)
                .map_or(0.0, |(now, before)| now - before);
            fall.height = height;
            fall.tilt.tick(if tumbles { went } else { 0.0 });
            fall.unseen < FORGET
        });
    }

    fn render_non_living_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderNonLivingPreEvent<'_>,
    ) -> Flow {
        if event.kind != "minecraft:item" || !host.on(ID) {
            return Flow::Continue;
        }
        let Some(stack) = event
            .entity
            .item
            .as_ref()
            .and_then(|item| item.stack.as_ref())
        else {
            return Flow::Continue;
        };
        let mut state = lock();
        let state = &mut *state;
        let fall = state.falls.entry(event.entity.id).or_insert(Fall {
            height: None,
            tilt: Tilt::default(),
            unseen: 0,
        });
        fall.unseen = 0;
        let tilt = fall.tilt.at(event.entity.partial);
        // The game's own way until the next tick has read the model.
        let Some(flat) = *state.flat.entry(stack.item()).or_default() else {
            return Flow::Continue;
        };
        draw(event.draw, stack, event.entity.id, flat, tilt, state.scale);
        Flow::Cancel
    }
}
