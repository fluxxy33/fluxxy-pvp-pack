//! Grappling Hooks: throw one at a wall and swing, climb or fly from it; throw it at a mob or an
//! item and pull it in.
//!
//! The rope moves its player in their own game, so it answers at once and the game's own collisions
//! hold. The server checks each throw, spares the falls of whoever hangs, pulls what is caught and
//! tells the players around, who see the rope. The item is a vanilla one with this mod's data: a
//! client that has the mod still joins servers that don't.
mod client;
mod rules;
mod server;

use mod_api::*;
use rules::Hook;
use std::sync::OnceLock;

pub const ID: &str = "grappling_hooks";
/// A right click does nothing with it, but for a strider's rider.
const ITEM: &str = "minecraft:warped_fungus_on_a_stick";
const CREATIVE_TAB: &str = "minecraft:tools_and_utilities";
const FALLS: &str = "grappling_hooks:falls_hurt_after_a_swing";

/// Client to server: my hook is thrown (`HELD` a block, `CAUGHT` an entity) or back (`FREE`).
#[derive(PayloadCodec)]
pub struct Throw {
    state: VarInt,
    x: f64,
    y: f64,
    z: f64,
    entity: VarInt,
}
/// Server to client: the rope of `player`, to there, or none.
#[derive(PayloadCodec)]
pub struct Rope {
    player: VarInt,
    state: VarInt,
    hook: VarInt,
    x: f64,
    y: f64,
    z: f64,
}

pub const FREE: i32 = 0;
pub const HELD: i32 = 1;
pub const CAUGHT: i32 = 2;

pub static THROW: OnceLock<ToServer<Throw>> = OnceLock::new();
pub static ROPE: OnceLock<ToClient<Rope>> = OnceLock::new();

/// A component as the game saves it.
struct Raw(&'static str);

impl Component for Raw {
    type Value = Tag;

    fn id(&self) -> &str {
        self.0
    }
    fn decode(&self, value: &Tag) -> Option<Tag> {
        Some(value.clone())
    }
    fn encode(&self, value: Tag) -> Tag {
        value
    }
}

const CUSTOM_DATA: Raw = Raw("minecraft:custom_data");

/// The hook `stack` is.
pub fn hook(stack: &ItemStack) -> Option<Hook> {
    let Some(Tag::Compound(data)) = stack.get(&CUSTOM_DATA) else {
        return None;
    };
    let Tag::Compound(own) = data.get(&ID.into())? else {
        return None;
    };
    match own.get(&"hook".into()) {
        Some(Tag::String(name)) => Hook::named(&name.to_string().ok()?),
        _ => None,
    }
}

/// The hook in one of the player's hands, and which hand.
pub fn in_hand(host: &dyn Host, player: PlayerRef) -> Option<(Hook, Hand)> {
    let living = host.living(player.entity())?;
    [Hand::Main, Hand::Off]
        .into_iter()
        .find_map(|hand| Some((hook(&living.hand_item(host, hand)?)?, hand)))
}

#[derive(Default)]
struct GrapplingHooks;

#[mod_api::horizon_mod]
impl Hooks for GrapplingHooks {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for key in ["tug", "aim", "sound"] {
            let name = format!("{ID}.setting.{key}");
            let setting = SettingSpec::toggle(key, &name, true).tooltip(format!("{name}.tooltip"));
            // A refused setting keeps its default.
            let _ = r.register_setting(setting);
        }
        let category = "grappling_hooks:grappling_hooks";
        let _ = r.game_rule_category(category);
        let _ = r.game_rule_bool(FALLS, category, false);
        let mut payloads = r.payload_handlers();
        // Optional: servers and clients without the mod are played as ever.
        let mut view = payloads.registrar("1").optional();
        let id = |name: &str| PayloadId(format!("{ID}:{name}"));
        let _ = THROW.set(
            view.play_to_server_typed::<Throw>(id("throw"), |throw, cx| {
                let player = cx.player().map_err(|e| format!("{e:?}"))?.uuid();
                let at = [throw.x, throw.y, throw.z];
                if at.iter().all(|at| at.is_finite()) {
                    server::thrown(player, throw.state.0, at, throw.entity.0);
                }
                Ok(())
            }),
        );
        let _ = ROPE.set(view.play_to_client_typed::<Rope>(id("rope"), |rope, _| {
            let at = [rope.x, rope.y, rope.z];
            if at.iter().all(|at| at.is_finite()) {
                let hook = usize::try_from(rope.hook.0)
                    .ok()
                    .and_then(|i| Hook::ALL.get(i));
                client::told(
                    rope.player.0,
                    rope.state.0,
                    at,
                    hook.copied().unwrap_or(Hook::Iron),
                );
            }
            Ok(())
        }));
    }

    fn client_click_input(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientClickInputEvent,
    ) -> Option<ClickInput> {
        client::click(host, event)
    }

    fn movement_input(&self, _: &dyn ClientHost, event: &mut MovementInputEvent) {
        client::keys(event);
    }

    fn player_tick_pre(&self, host: HostSide, event: &mut PlayerTickPreEvent) {
        if let HostSide::Client(host) = host
            && host.local_player() == Some(event.player)
        {
            client::tick(host, event.player);
        }
    }

    fn render_level_stage(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        if event.stage == RenderLevelStage::AfterOpaqueBlocks {
            client::draw(host, event);
        }
    }

    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        client::hud(host, &mut *event.draw);
    }

    /// The arm that holds the rope is up along it.
    fn set_player_pose(&self, host: &dyn ClientHost, event: &mut SetPlayerPoseEvent<'_>) {
        if let Some([yaw, pitch]) = client::rope_angles(host, event.player.id) {
            let mut arm = event
                .pose
                .get(HumanoidPart::RightArm)
                .unwrap_or(PartPose::ZERO);
            arm.x_rot = -std::f32::consts::FRAC_PI_2 + pitch.to_radians();
            arm.y_rot = (yaw - event.player.body_yaw).to_radians();
            let _ = event.pose.set(HumanoidPart::RightArm, arm);
        }
    }

    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        client::clear();
    }

    /// The warped fungus it is made of stays off striders and crops.
    fn right_click_item(&self, _: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        if hook(event.click.stack).is_some() {
            Flow::Cancel
        } else {
            Flow::Continue
        }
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

    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        server::left(event.player);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        server::clear();
    }

    fn build_creative_mode_tab_contents(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BuildCreativeModeTabContentsEvent<'_>,
    ) {
        if event.tab == CREATIVE_TAB {
            let all = Hook::ALL.into_iter().filter_map(|hook| item(&*host, hook));
            event.items.extend(all);
        }
    }
}

/// A new `hook`, as its recipe makes it.
fn item(host: &dyn Host, hook: Hook) -> Option<ItemStack> {
    let string = |text: &str| Tag::String(text.into());
    let name = hook.name();
    let key = format!("{ID}.item.{name}");
    let mut stack = ItemStack::of(host.item_key(&Identifier::parse(ITEM).ok()?)?);
    let own = Tag::compound([("hook", string(name))]);
    for (component, value) in [
        (CUSTOM_DATA, Tag::compound([(ID, own)])),
        (Raw("minecraft:item_model"), string(&format!("{ID}:{name}"))),
        (
            Raw("minecraft:item_name"),
            Tag::compound([("translate", string(&key))]),
        ),
        (Raw("minecraft:max_damage"), Tag::Int(hook.spec().uses)),
        (Raw("minecraft:lore"), lore(hook)),
    ] {
        stack.set(&component, value).ok()?;
    }
    Some(stack)
}

fn lore(hook: Hook) -> Tag {
    let line = |key: &str| {
        Tag::compound([
            (
                "translate",
                Tag::String(format!("{ID}.lore.{key}").as_str().into()),
            ),
            ("color", Tag::String("gray".into())),
            ("italic", Tag::Byte(0)),
        ])
    };
    Tag::List(vec![line(hook.name()), line("keys")])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_recipes_make_the_hooks_the_mod_knows() {
        for hook in Hook::ALL {
            let name = hook.name();
            let file = format!(
                "{}/data/{ID}/recipe/{name}.json",
                env!("CARGO_MANIFEST_DIR")
            );
            let recipe = std::fs::read_to_string(file).unwrap();
            let uses = format!("\"minecraft:max_damage\": {}", hook.spec().uses);
            for part in [ITEM, &format!("\"hook\": \"{name}\""), &uses] {
                assert!(recipe.contains(part), "{name}: {part}");
            }
        }
    }
}
