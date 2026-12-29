//! Something in the Dark: a thing that lives in caves, and knows when you are alone there.
//!
//! The server holds its mind (`server`, by the numbers of `rules`); the client draws it
//! (`creature`) and makes the dark come closer (`client`).
mod client;
mod creature;
mod rules;
mod server;

use mod_api::*;
use rules::Act;
use std::sync::OnceLock;

pub const ID: &str = "something_in_the_dark";
const COMMAND: &str = "dark";

/// Server to client, each second: the player's dread, and where it is.
#[derive(PayloadCodec)]
pub struct State {
    /// 0 to 1.
    dread: f32,
    hunted: bool,
    /// Its entity id, -1 when it isn't there.
    it: VarInt,
}

pub static STATE: OnceLock<ToClient<State>> = OnceLock::new();

#[derive(Default)]
struct Dark;

#[mod_api::horizon_mod]
impl Hooks for Dark {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        server::register(r);
        let label = |key: &str| format!("{ID}.setting.{key}");
        for setting in [
            SettingSpec::toggle("fog", label("fog"), true),
            SettingSpec::toggle("sounds", label("sounds"), true),
            SettingSpec::range("shake", label("shake"), 0.0, 150.0, 10.0, 100.0),
        ] {
            let about = format!("{}.tooltip", label(&setting.key));
            // A refused setting keeps its default.
            let _ = r.register_setting(setting.tooltip(about));
        }
        let mut payloads = r.payload_handlers();
        let mut view = payloads.registrar("1");
        let _ = STATE.set(view.play_to_client_typed::<State>(
            PayloadId(format!("{ID}:state")),
            |state, _| {
                if state.dread.is_finite() {
                    client::told(&state);
                }
                Ok(())
            },
        ));
    }

    fn register_entity_renderers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        creature::register(event.renderers);
    }

    fn player_tick_pre(&self, host: HostSide, event: &mut PlayerTickPreEvent) {
        if let HostSide::Client(host) = host
            && host.local_player() == Some(event.player)
        {
            client::tick(host);
        }
    }

    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        client::clear();
    }

    fn camera_shake(&self, host: &dyn ClientHost, event: &mut CameraShakeEvent<'_>) {
        client::shake(host, event.partial, event.shake);
    }

    fn compute_fog_color(&self, host: &dyn ClientHost, event: &mut ComputeFogColorEvent<'_>) {
        client::fog_color(host, event.fog_type, event.rgb);
    }

    fn render_fog(&self, host: &dyn ClientHost, event: &mut RenderFogEvent<'_>) {
        client::fog(host, event.fog_type, event.fog);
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
        let by = u32::try_from(event.source.causing)
            .ok()
            .and_then(|id| host.entity(id));
        let by = by.and_then(|by| host.living(by)?.player(host));
        server::died(host, event.entity, by);
        Flow::Continue
    }

    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        server::left(event.player);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        server::clear();
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for act in Act::ALL {
            event
                .commands
                .push(Command::op(&format!("{COMMAND} {}", act.name()), 2));
        }
        event
            .commands
            .push(Command::op(&format!("{COMMAND} calm"), 2));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let words: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        match words[..] {
            [COMMAND, "calm"] => server::calm(host),
            [COMMAND, name] => {
                let act = Act::ALL.into_iter().find(|act| act.name() == name);
                let player = host.players().acting_player();
                if let (Some(act), Some(player)) = (act, player)
                    && !server::act(host, player, act)
                {
                    let line = Text::translate(format!("{ID}.command.no_place"), vec![]);
                    let _ = host.commands().failure(line);
                }
            }
            _ => return Flow::Continue,
        }
        Flow::Cancel
    }
}
