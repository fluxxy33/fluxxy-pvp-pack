//! Letter Drop: every minute a letter is drawn, and who isn't on a block that starts with it falls
//! into the void. Then the ground comes back.
//!
//! The server runs it all (`game`, by the `rules`), so players without the mod can join. Nothing
//! moves until the world's owner starts it.
mod game;
mod rules;

use mod_api::text::TextClick;
use mod_api::*;

pub const ID: &str = "letter_drop";
pub const PLAYING: &str = "letter_drop:playing";
pub const BETWEEN: &str = "letter_drop:seconds_between_letters";
pub const TO_FIND: &str = "letter_drop:seconds_to_find";
// Not `hole_radius` any more: worlds saved with it would keep the small hole.
pub const RADIUS: &str = "letter_drop:hole_size";
pub const ANY_WORD: &str = "letter_drop:any_word_counts";
pub const DIE: &str = "letter_drop:fallers_die";
const COMMAND: &str = "letters";

/// The text `key` of the mod, in English for who hasn't got it.
pub fn tr(key: &str, args: Vec<Text>, color: &str) -> Text {
    let mut text = Text::translate_with_fallback(format!("{ID}.{key}"), english(key), args);
    text.style.color = Some(color.into());
    text
}

fn english(key: &str) -> &str {
    static TEXTS: &str = include_str!("../data/letter_drop/texts.txt");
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

fn may_run(host: &dyn Host, player: PlayerRef) -> bool {
    player.is_singleplayer_owner(host) || player.permission_level(host).is_some_and(|l| l >= 2)
}

#[derive(Default)]
struct LetterDrop;

#[mod_api::horizon_mod]
impl Hooks for LetterDrop {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let category = "letter_drop:game";
        // A refused rule keeps its default.
        let _ = r.game_rule_category(category);
        let _ = r.game_rule_bool(PLAYING, category, false);
        let _ = r.game_rule_int(BETWEEN, category, 60, 5, 3600);
        let _ = r.game_rule_int(TO_FIND, category, 15, 3, 300);
        let _ = r.game_rule_int(RADIUS, category, 28, 3, 32);
        let _ = r.game_rule_bool(ANY_WORD, category, false);
        let _ = r.game_rule_bool(DIE, category, true);
    }

    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            game::tick(host, event.level);
        }
    }

    fn chunk_load(&self, _: &mut dyn ServerHost, event: &mut ChunkLoadEvent<'_>) {
        if !event.new {
            game::loaded(event.dimension, event.chunk);
        }
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        game::close(host);
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        let Some(player) = host.player(event.player).filter(|p| may_run(&*host, *p)) else {
            return;
        };
        let mut line = if matches!(host.game_rule(PLAYING), Ok(GameRuleValue::Bool(true))) {
            let mut line = tr("on", vec![], "gold");
            line.children = vec![Text::literal(" "), button("stop", "stop")];
            line
        } else {
            let mut line = tr("welcome", vec![], "gold");
            line.children = vec![Text::literal(" "), button("start", "start")];
            line
        };
        line.style.bold = Some(false);
        let _ = player.tell(host, line);
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for what in ["start", "stop", "now"] {
            event
                .commands
                .push(Command::new(&format!("{COMMAND} {what}")));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let words: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        let what = match words[..] {
            [COMMAND, what @ ("start" | "stop" | "now")] => what,
            _ => return Flow::Continue,
        };
        let player = host.players().acting_player();
        let tell = |host: &mut dyn ServerHost, key, color| {
            if let Some(player) = player {
                let _ = player.tell(host, tr(key, vec![], color));
            }
        };
        if player.is_some_and(|player| !may_run(&*host, player)) {
            tell(host, "not_allowed", "red");
            return Flow::Cancel;
        }
        let level = event
            .command
            .dimension
            .id(&*host)
            .and_then(|id| host.level(&id));
        if let Some(level) = level {
            level.set_game_rule(host, PLAYING, GameRuleValue::Bool(what != "stop"));
        }
        match what {
            "stop" => tell(host, "stopped", "gold"),
            "now" => game::hurry(),
            _ => tell(host, "started", "gold"),
        }
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    /// Players without the mod read the same English as those with it.
    #[test]
    fn the_fallbacks_are_the_english_texts() {
        let lang = include_str!("../assets/letter_drop/lang/en_us.json");
        for line in include_str!("../data/letter_drop/texts.txt").lines() {
            let (key, text) = line.split_once(" = ").unwrap();
            assert!(
                lang.contains(&format!("\"letter_drop.{key}\": \"{text}\"")),
                "{key}"
            );
        }
    }
}
