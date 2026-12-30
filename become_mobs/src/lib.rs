//! Morph: kill a mob and take its form, with its size, its health and what it can do. Kill a player
//! and take their skin and name.
//!
//! The server keeps the forms and shows a player to the others as the game's own mob. A player's
//! own client brings the menu and draws their body from behind.
mod client;
mod rules;
mod screen;
mod server;

use mod_api::*;
use server::Wish;
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock, PoisonError};

pub const ID: &str = "become_mobs";
pub const MENU: &str = "menu";
pub const POWER: &str = "power";
pub const POWERS: &str = "become_mobs:mob_powers";
pub const FLYING: &str = "become_mobs:flying_forms_fly";
pub const IGNORED: &str = "become_mobs:mobs_ignore_forms";
pub const PLAYERS: &str = "become_mobs:players_are_forms";
pub const START: &str = "become_mobs:every_form_at_once";

/// Client to server: 0 the menu is asked for, 1 be this kind, 2 the power key.
#[derive(PayloadCodec)]
pub struct Ask {
    what: VarInt,
    kind: String,
}
/// Server to client: what the player may be and is, and whether to open the menu.
#[derive(PayloadCodec)]
pub struct Forms {
    may: Vec<String>,
    now: String,
    open: bool,
}

pub static ASK: OnceLock<ToServer<Ask>> = OnceLock::new();
pub static FORMS: OnceLock<ToClient<Forms>> = OnceLock::new();
pub static POOF: OnceLock<ParticleKey> = OnceLock::new();

/// A player's form as both sides ask for it: by entity, their kind and size.
#[derive(Default)]
struct Shape {
    kind: String,
    size: Option<[f32; 3]>,
}

static SHAPES: Mutex<BTreeMap<u32, Shape>> = Mutex::new(BTreeMap::new());

fn shape<T>(act: impl FnOnce(&mut BTreeMap<u32, Shape>) -> T) -> T {
    act(&mut SHAPES.lock().unwrap_or_else(PoisonError::into_inner))
}

/// The size of an entity in a form, or none for its own.
pub fn sizes(entity: u32, size: Option<[f32; 3]>) {
    shape(|all| match size {
        Some(size) => all.entry(entity).or_default().size = Some(size),
        None => {
            all.remove(&entity);
        }
    });
}

pub fn size(entity: u32) -> Option<[f32; 3]> {
    shape(|all| all.get(&entity)?.size)
}

pub fn is(entity: u32, kind: &str) {
    shape(|all| {
        if let Some(shape) = all.get_mut(&entity) {
            kind.clone_into(&mut shape.kind);
        }
    });
}

pub fn form(entity: u32) -> Option<String> {
    shape(|all| all.get(&entity).map(|shape| shape.kind.clone())).filter(|kind| !kind.is_empty())
}

#[derive(Default)]
struct Morph;

#[mod_api::horizon_mod]
impl Hooks for Morph {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for (key, at) in [(MENU, "key.keyboard.g"), (POWER, "key.keyboard.h")] {
            r.register_key_mapping(
                KeyRegistration::new(key, at)
                    .label(&format!("{ID}.key.{key}"))
                    .context(KeyConflictContext::InGame),
            );
        }
        let _ = POOF.set(r.particle_key("minecraft:poof"));
        let category = "become_mobs:morph";
        let _ = r.game_rule_category(category);
        for (rule, is) in [
            (POWERS, true),
            (FLYING, true),
            (IGNORED, true),
            (PLAYERS, true),
            (START, false),
        ] {
            let _ = r.game_rule_bool(rule, category, is);
        }
        let mut payloads = r.payload_handlers();
        // Optional: servers and clients without the mod are played as ever.
        let mut view = payloads.registrar("1").optional();
        let id = |name: &str| PayloadId(format!("{ID}:{name}"));
        let _ = ASK.set(view.play_to_server_typed::<Ask>(id("ask"), |ask, cx| {
            let player = cx.player().map_err(|e| format!("{e:?}"))?.uuid();
            match ask.what.0 {
                0 => server::wish(player, Wish::Forms),
                1 => server::wish(player, Wish::Become(ask.kind)),
                2 => server::wish(player, Wish::Power),
                _ => {}
            }
            Ok(())
        }));
        let _ = FORMS.set(view.play_to_client_typed::<Forms>(id("forms"), |forms, _| {
            client::told(forms);
            Ok(())
        }));
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        client::tick(host);
    }

    fn movement_input(&self, _: &dyn ClientHost, event: &mut MovementInputEvent) {
        client::keys(event);
    }

    fn player_tick_pre(&self, host: HostSide, event: &mut PlayerTickPreEvent) {
        if let HostSide::Client(host) = host
            && host.local_player() == Some(event.player)
        {
            client::climb(host, event.player);
        }
    }

    fn render_player_pre(&self, _: &dyn ClientHost, event: &mut RenderPlayerPreEvent<'_>) -> Flow {
        if event.who.local && client::draw(event.player, &mut *event.draw) {
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn camera_distance(&self, _: &dyn ClientHost, event: &mut CameraDistanceEvent<'_>) {
        event.distance += client::wide();
    }

    fn entity_size(&self, _: &dyn Host, event: &mut EntitySizeEvent<'_>) {
        if let Some(size) = size(event.entity.id()) {
            *event.size = size;
        }
    }

    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        client::clear();
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        client::show(host, &mut *event.draw, event.screen.mouse);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        let (at, button, modifiers) = (event.screen.mouse, event.button, event.modifiers);
        client::input(host, |screen| screen.pressed(host, at, button, modifiers))
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        let button = event.button;
        client::input(host, |screen| (None, screen.released(button)))
    }

    fn screen_mouse_dragged_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        let (at, button) = (event.screen.mouse, event.button);
        client::input(host, |screen| (None, screen.dragged(host, at, button)))
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        let notches = event.scroll[1];
        client::input(host, |screen| {
            screen.scrolled(notches);
            (None, true)
        })
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        let (key, modifiers) = (event.key, event.modifiers);
        client::input(host, |screen| screen.key(host, key, modifiers))
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        let c = event.c;
        client::input(host, |screen| screen.typed(host, c))
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(
            event.phase,
            ServerTickPhase::ServerTickEnd {
                world_running: true
            }
        ) {
            server::tick(host);
        }
    }

    fn living_death(&self, host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow {
        server::killed(host, event.source.causing, event.entity, event.kind);
        Flow::Continue
    }

    fn living_incoming_damage(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        if event.kind != "minecraft:player" {
            server::hit(event.source.causing);
        } else if event.source.causing == event.entity
            && event.source.damage_type.ends_with("explosion")
            && u32::try_from(event.entity).is_ok_and(server::explodes)
        {
            // A creeper by nature lives through its own blast.
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn living_fall(&self, _: &dyn LoopContext, event: &mut LivingFallEvent<'_>) -> Flow {
        if server::is_light(event.entity) {
            event.distance = 0.0;
        }
        Flow::Continue
    }

    fn living_change_target(
        &self,
        _: &dyn Host,
        event: &mut LivingChangeTargetEvent<'_>,
    ) -> Flow {
        if let Some(target) = *event.new_target
            && server::unseen(target.entity().id())
        {
            *event.new_target = None;
        }
        Flow::Continue
    }

    fn player_logged_in(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        server::back(event.player);
    }

    fn player_respawned(&self, host: &mut dyn ServerHost, event: &mut PlayerRespawnedEvent<'_>) {
        server::died(host, event.player);
    }

    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        server::left(event.player);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        server::clear();
        shape(BTreeMap::clear);
    }
}
