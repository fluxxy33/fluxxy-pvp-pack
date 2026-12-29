//! Natural Disasters: tornadoes, meteor showers, earthquakes, volcanoes, blood moons, superstorms
//! and blizzards, announced before they come.
//!
//! The server runs them (`server`, by the numbers of `rules`) with vanilla blocks, mobs and
//! particles, so players without the mod still join and see the storm; those who have it see the
//! funnel, the fireballs, the red moon and feel the ground shake (`client`).
mod client;
mod rules;
mod server;

use mod_api::*;
use rules::Kind;
use std::sync::OnceLock;

pub const ID: &str = "natural_disasters";
const COMMAND: &str = "disaster";

/// Server to client: how a disaster stands.
#[derive(PayloadCodec)]
pub struct News {
    id: VarInt,
    kind: VarInt,
    x: f64,
    y: f64,
    z: f64,
    power: f32,
}
/// Server to client: a meteor comes, from there to here.
#[derive(PayloadCodec)]
pub struct Falls {
    from_x: f64,
    from_y: f64,
    from_z: f64,
    x: f64,
    y: f64,
    z: f64,
    size: f32,
}

pub static NEWS: OnceLock<ToClient<News>> = OnceLock::new();
pub static FALLS: OnceLock<ToClient<Falls>> = OnceLock::new();
static SNOW: OnceLock<ParticleKey> = OnceLock::new();

#[derive(Default)]
struct NaturalDisasters;

#[mod_api::horizon_mod]
impl Hooks for NaturalDisasters {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        server::register(r);
        let _ = SNOW.set(r.particle_key("minecraft:snowflake"));
        let label = |key: &str| format!("{ID}.setting.{key}");
        for setting in [
            SettingSpec::range("shake", label("shake"), 0.0, 150.0, 10.0, 100.0),
            SettingSpec::toggle("sound", label("sound"), true),
        ] {
            let about = format!("{}.tooltip", label(&setting.key));
            // A refused setting keeps its default.
            let _ = r.register_setting(setting.tooltip(about));
        }
        let mut payloads = r.payload_handlers();
        // Optional: servers and clients without the mod are played as ever.
        let mut view = payloads.registrar("1").optional();
        let id = |name: &str| PayloadId(format!("{ID}:{name}"));
        let _ = NEWS.set(view.play_to_client_typed::<News>(id("news"), |news, _| {
            let kind = Kind::numbered(news.kind.0).ok_or("an unknown disaster")?;
            let at = [news.x, news.y, news.z];
            if at.iter().all(|at| at.is_finite()) && news.power.is_finite() {
                client::lock().news(news.id.0, kind, at, news.power.into());
            }
            Ok(())
        }));
        let _ = FALLS.set(view.play_to_client_typed::<Falls>(id("falls"), |falls, _| {
            let from = [falls.from_x, falls.from_y, falls.from_z];
            let to = [falls.x, falls.y, falls.z];
            if from.iter().chain(&to).all(|at| at.is_finite()) && falls.size.is_finite() {
                client::lock().meteor(from, to, falls.size.into());
            }
            Ok(())
        }));
    }

    fn register_render_pipelines(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterRenderPipelinesEvent<'_>,
    ) {
        let id = client::pipeline_id();
        let storm = RenderPipeline::new(
            id.clone(),
            id,
            PipelineBlend::Translucent,
            WorldDepth::Tested,
        );
        event.pipelines.push(storm.optional());
    }

    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        client::resolve(&*host);
    }

    fn client_resources_reloaded(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
        client::resolve(&*host);
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, _: &mut SettingChangedEvent<'_>) {
        client::settings(&*host, &mut client::lock());
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        client::tick(host);
        client::snowflakes(host, SNOW.get().copied());
    }

    fn render_level_stage(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        if event.stage == RenderLevelStage::AfterTranslucentBlocks {
            client::draw(host, event);
        }
    }

    fn camera_shake(&self, _: &dyn ClientHost, event: &mut CameraShakeEvent<'_>) {
        client::shake(event.partial, event.shake);
    }

    fn render_weather(&self, host: &mut dyn ClientHost, _: &mut RenderWeatherEvent<'_>) -> Flow {
        if client::dry_snow(host) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn tick_weather_effects(
        &self,
        host: &mut dyn ClientHost,
        _: &mut TickWeatherEffectsEvent<'_>,
    ) -> Flow {
        if client::dry_snow(host) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn sky_environment(&self, _: &dyn ClientHost, event: &mut SkyEnvironmentEvent) {
        client::sky(event);
    }

    fn compute_fog_color(&self, _: &dyn ClientHost, event: &mut ComputeFogColorEvent<'_>) {
        client::fog_color(event.partial, event.fog_type, event.rgb);
    }

    fn render_fog(&self, _: &dyn ClientHost, event: &mut RenderFogEvent<'_>) {
        client::fog(event.partial, event.fog_type, event.fog);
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
        server::died(host, event.entity);
        Flow::Continue
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        server::clear();
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for kind in Kind::ALL {
            let usage = format!("{COMMAND} start {}", kind.name());
            event.commands.push(Command::op(&usage, 2));
        }
        event
            .commands
            .push(Command::op(&format!("{COMMAND} stop"), 2));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let words: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        match words[..] {
            [COMMAND, "start", name] => {
                let kind = Kind::ALL.into_iter().find(|kind| kind.name() == name);
                let level = event
                    .command
                    .dimension
                    .id(&*host)
                    .and_then(|id| host.level(&id));
                if let (Some(kind), Some(level)) = (kind, level) {
                    server::start(host, level, kind, event.command.position, true);
                }
            }
            [COMMAND, "stop"] => server::stop(),
            _ => return Flow::Continue,
        }
        Flow::Cancel
    }
}
