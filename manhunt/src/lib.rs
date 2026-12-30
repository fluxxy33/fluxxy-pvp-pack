//! Manhunt: one runs, the others hunt, with friends or alone against hunters the game plays.
//!
//! All on the server, so players without the mod can join. Nothing changes until a hunt starts.
mod rules;
mod server;

use mod_api::text::{Text, TextClick};
use mod_api::*;

pub const ID: &str = "manhunt";
pub const WAIT: &str = "manhunt:seconds_hunters_wait";
pub const LIVES: &str = "manhunt:runner_lives";
pub const BOTS: &str = "manhunt:game_hunters";
pub const SURVIVE: &str = "manhunt:minutes_to_survive";
pub const DISTANCE: &str = "manhunt:compass_shows_distance";
pub const HEARTBEAT: &str = "manhunt:runner_hears_heartbeat";
pub const DIG: &str = "manhunt:game_hunters_dig";
const COMMAND: &str = "manhunt";

/// The text `key` of the mod, in English for who hasn't got it.
pub fn tr(key: &str, args: Vec<Text>, color: &str) -> Text {
    let mut text = Text::translate_with_fallback(format!("{ID}.{key}"), english(key), args);
    text.style.color = Some(color.into());
    text
}

fn english(key: &str) -> &str {
    static TEXTS: &str = include_str!("../data/manhunt/texts.txt");
    let find = |line: &'static str| {
        line.split_once(" = ")
            .filter(|(k, _)| *k == key)
            .map(|(_, text)| text)
    };
    TEXTS.lines().find_map(find).unwrap_or(key)
}

/// A text that runs `command` when clicked.
fn button(key: &str, command: &str) -> Text {
    let mut text = tr(key, vec![], "green");
    text.style.bold = Some(true);
    text.style.click = Some(TextClick::RunCommand(format!("/{COMMAND} {command}")));
    text
}

fn menu() -> Text {
    let mut line = tr("menu", vec![], "gray");
    for (key, command) in [
        ("menu.solo", "solo"),
        ("menu.start", "start"),
        ("menu.stop", "stop"),
    ] {
        line.children.push(Text::literal(" "));
        line.children.push(button(key, command));
    }
    line
}

fn may_run(host: &dyn Host, player: PlayerRef) -> bool {
    player.is_singleplayer_owner(host) || player.permission_level(host).is_some_and(|l| l >= 2)
}

#[derive(Default)]
struct Manhunt;

#[mod_api::horizon_mod]
impl Hooks for Manhunt {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let category = "manhunt:game";
        // A refused rule keeps its default.
        let _ = r.game_rule_category(category);
        let _ = r.game_rule_int(WAIT, category, 30, 0, 600);
        let _ = r.game_rule_int(LIVES, category, 1, 1, 100);
        let _ = r.game_rule_int(SURVIVE, category, 0, 0, 600);
        let _ = r.game_rule_int(BOTS, category, 0, 0, 10);
        let _ = r.game_rule_bool(DIG, category, true);
        let _ = r.game_rule_bool(DISTANCE, category, true);
        let _ = r.game_rule_bool(HEARTBEAT, category, true);
    }

    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host
            && event.level.dimension().id(&*host).as_deref() == Some("minecraft:overworld")
        {
            server::tick(host);
        }
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        server::close(host);
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        let Some(player) = host.player(event.player) else {
            return;
        };
        server::arrived(host, player);
        if may_run(&*host, player) {
            let _ = player.tell(host, menu());
        }
    }

    fn player_respawned(&self, host: &mut dyn ServerHost, event: &mut PlayerRespawnedEvent<'_>) {
        if let Some(player) = host.player(event.player) {
            server::arrived(host, player);
        }
    }

    fn living_death(&self, host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow {
        server::died(host, event.entity, event.kind);
        Flow::Continue
    }

    fn living_damage_post(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut LivingDamagePostEvent<'_>,
    ) {
        if let Ok(entity) = u32::try_from(event.entity) {
            server::hurt(entity);
        }
    }

    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        if event.player.is_some() {
            // A new life brings a new compass.
            event
                .drops
                .retain(|drop| !server::is_compass(&drop.stack));
        } else if server::is_bot(event.entity) {
            // What a player on their way would have on them.
            let at = host.entity(event.entity).and_then(|e| e.position(&*host));
            event.drops.clear();
            for (name, count) in [("cooked_beef", 2), ("iron_ingot", 2)] {
                let item = Identifier::parse(&format!("minecraft:{name}"))
                    .ok()
                    .and_then(|id| host.item_key(&id));
                if let (Some(at), Some(stack)) =
                    (at, item.and_then(|item| item::item_stack::ItemStack::new(item, count)))
                {
                    event.drops.push(ItemDrop::new(stack, at, [0.0, 0.2, 0.0], 10));
                }
            }
        }
        Flow::Continue
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in [
            "",
            " start",
            " stop",
            " solo [hunters:integer]",
            " runner <player:player>",
            " hunter <player:player>",
        ] {
            event
                .commands
                .push(Command::new(&format!("{COMMAND}{usage}")));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let words: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        let what = match words[..] {
            [COMMAND] => "",
            [COMMAND, what] => what,
            _ => return Flow::Continue,
        };
        let player = host.players().acting_player();
        let tell = |host: &mut dyn ServerHost, text: Text| {
            if let Some(player) = player {
                let _ = player.tell(host, text);
            }
        };
        if !what.is_empty() && player.is_some_and(|player| !may_run(&*host, player)) {
            tell(host, tr("not_allowed", vec![], "red"));
            return Flow::Cancel;
        }
        let value = event.command.arguments.first().map(|one| &one.value);
        let done = match (what, value) {
            ("start", _) => server::start(host, None),
            ("solo", value) => {
                let count = match value {
                    Some(CommandArgumentValue::Integer(n)) => u32::try_from(*n).ok(),
                    _ => None,
                };
                let runner = player.or_else(|| host.players().server_players().first().copied());
                runner.map_or(Ok(()), |runner| server::start(host, Some((runner, count))))
            }
            ("stop", _) => {
                server::stop(host);
                server::say(host, &tr("stopped", vec![], "gold"));
                Ok(())
            }
            ("runner" | "hunter", Some(CommandArgumentValue::Player(who))) => {
                server::set_runner(host, *who, what == "runner");
                Ok(())
            }
            _ => {
                for line in server::status(host) {
                    tell(host, line);
                }
                tell(host, menu());
                Ok(())
            }
        };
        if let Err(why) = done {
            tell(host, tr(why, vec![], "red"));
        }
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    /// Players without the mod read the same English as those with it.
    #[test]
    fn the_fallbacks_are_the_english_texts() {
        let lang = include_str!("../assets/manhunt/lang/en_us.json");
        for line in include_str!("../data/manhunt/texts.txt").lines() {
            let (key, text) = line.split_once(" = ").unwrap();
            assert!(
                lang.contains(&format!("\"manhunt.{key}\": \"{text}\"")),
                "{key}"
            );
        }
    }
}
