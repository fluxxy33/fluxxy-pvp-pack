//! Parkour: one more jump in the air, runs along walls, jumps off them, ledges climbed, slides,
//! dashes, and falls rolled out of.
//!
//! The moves are the player's own game's, so they answer at once and its collisions hold. They wait
//! for the server's word: without the mod there, or where its owner turned a move off, nothing
//! happens. The server spares the falls, makes the sounds and tells the players around.
mod client;
mod rules;
mod server;

use mod_api::*;
use std::sync::OnceLock;

pub const ID: &str = "parkour_moves";
pub const DASH: &str = "dash";
/// The game rules, in the order of [`server::allowed`].
pub const RULES: [&str; 4] = ["wall_moves", "ledge_climbing", "sliding", "dashing"];
pub const JUMPS: &str = "parkour_moves:extra_jumps";
pub const ROLLS: &str = "parkour_moves:rolling";

/// Client to server: I do this move.
#[derive(PayloadCodec)]
pub struct Does {
    what: VarInt,
}
/// Server to client: `player` does this move.
#[derive(PayloadCodec)]
pub struct Seen {
    player: VarInt,
    what: VarInt,
}
/// Server to client: the moves allowed here, one bit each as in [`RULES`], and the extra jumps.
#[derive(PayloadCodec)]
pub struct May {
    jumps: VarInt,
    moves: VarInt,
}

pub static DOES: OnceLock<ToServer<Does>> = OnceLock::new();
pub static SEEN: OnceLock<ToClient<Seen>> = OnceLock::new();
pub static MAY: OnceLock<ToClient<May>> = OnceLock::new();

#[derive(Default)]
struct Parkour;

#[mod_api::horizon_mod]
impl Hooks for Parkour {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for key in ["tilt", "sound"] {
            let name = format!("{ID}.setting.{key}");
            let setting = SettingSpec::toggle(key, &name, true).tooltip(format!("{name}.tooltip"));
            // A refused setting keeps its default.
            let _ = r.register_setting(setting);
        }
        r.register_key_mapping(
            KeyRegistration::new(DASH, "key.keyboard.r")
                .label(&format!("{ID}.key.{DASH}"))
                .context(KeyConflictContext::InGame),
        );
        let _ = server::CLOUD.set(r.particle_key("minecraft:cloud"));
        let category = "parkour_moves:parkour";
        let _ = r.game_rule_category(category);
        let _ = r.game_rule_int(JUMPS, category, 1, 0, 5);
        for rule in RULES {
            let _ = r.game_rule_bool(&format!("{ID}:{rule}"), category, true);
        }
        let _ = r.game_rule_bool(ROLLS, category, true);
        let mut payloads = r.payload_handlers();
        // Optional: servers and clients without the mod are played as ever.
        let mut view = payloads.registrar("1").optional();
        let id = |name: &str| PayloadId(format!("{ID}:{name}"));
        let _ = DOES.set(view.play_to_server_typed::<Does>(id("does"), |does, cx| {
            let player = cx.player().map_err(|e| format!("{e:?}"))?.uuid();
            server::told(player, does.what.0);
            Ok(())
        }));
        let _ = SEEN.set(view.play_to_client_typed::<Seen>(id("seen"), |seen, _| {
            client::seen(seen.player.0, seen.what.0);
            Ok(())
        }));
        let _ = MAY.set(view.play_to_client_typed::<May>(id("may"), |may, _| {
            client::allowed(may.jumps.0, may.moves.0);
            Ok(())
        }));
    }

    fn movement_input(&self, _: &dyn ClientHost, event: &mut MovementInputEvent) {
        client::keys(event);
    }

    fn key_mapping_pre(&self, _: &mut dyn ClientHost, event: &mut KeyMappingPreEvent<'_>) -> Flow {
        if event.pressed && event.mapping == "key.jump" {
            client::jumps();
        }
        Flow::Continue
    }

    fn player_tick_pre(&self, host: HostSide, event: &mut PlayerTickPreEvent) {
        if let HostSide::Client(host) = host
            && host.local_player() == Some(event.player)
        {
            client::tick(host, event.player);
        }
    }

    fn camera_roll(&self, host: &dyn ClientHost, event: &mut CameraRollEvent) {
        event.roll += if host.setting_bool("tilt").unwrap_or(true) { client::tilt(event.partial) } else { 0.0 };
    }

    fn set_player_pose(&self, _: &dyn ClientHost, event: &mut SetPlayerPoseEvent<'_>) {
        client::pose(event);
    }

    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        client::clear();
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

    fn living_fall(&self, _: &dyn LoopContext, event: &mut LivingFallEvent<'_>) -> Flow {
        if server::rolls(event.entity) {
            event.distance = rules::rolled(event.distance);
        }
        Flow::Continue
    }

    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        server::left(event.player);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        server::clear();
    }
}
