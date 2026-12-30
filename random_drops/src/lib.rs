//! Random Drops: every block and every mob drops a random item, always the same one in a world.
//!
//! All on the server, so players without the mod can join.
mod rules;
mod server;

use mod_api::text::Text;
use mod_api::*;

pub const ID: &str = "random_drops";
pub const BLOCKS: &str = "random_drops:blocks";
pub const MOBS: &str = "random_drops:mobs";
pub const CHANGING: &str = "random_drops:changes_every_time";
pub const MOST: &str = "random_drops:most_items";
pub const SHUFFLE: &str = "random_drops:shuffle";
const COMMAND: &str = "randomdrops";

/// The text `key` of the mod, in English for who hasn't got it.
pub fn tr(key: &str, args: Vec<Text>, color: &str) -> Text {
    let mut text = Text::translate_with_fallback(format!("{ID}.{key}"), english(key), args);
    text.style.color = Some(color.into());
    text
}

fn english(key: &str) -> &str {
    static TEXTS: &str = include_str!("../data/random_drops/texts.txt");
    let find = |line: &'static str| {
        line.split_once(" = ")
            .filter(|(k, _)| *k == key)
            .map(|(_, text)| text)
    };
    TEXTS.lines().find_map(find).unwrap_or(key)
}

fn may_run(host: &dyn Host, player: PlayerRef) -> bool {
    player.is_singleplayer_owner(host) || player.permission_level(host).is_some_and(|l| l >= 2)
}

#[derive(Default)]
struct RandomDrops;

#[mod_api::horizon_mod]
impl Hooks for RandomDrops {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let category = "random_drops:drops";
        // A refused rule keeps its default.
        let _ = r.game_rule_category(category);
        let _ = r.game_rule_bool(BLOCKS, category, true);
        let _ = r.game_rule_bool(MOBS, category, true);
        let _ = r.game_rule_bool(CHANGING, category, false);
        let _ = r.game_rule_int(MOST, category, 3, 1, 64);
        let _ = r.game_rule_int(SHUFFLE, category, 0, 0, i32::MAX);
    }

    fn level_tick_post(&self, host: HostSide<'_>, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host
            && event.level.dimension().id(&*host).as_deref() == Some("minecraft:overworld")
        {
            server::tick(host, event.level);
        }
    }

    fn block_drops(&self, host: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        let part = |key| host.state_property(event.state, key);
        // A door, a tall plant or a bed is two blocks and one drop.
        let half = part("half") == Some("upper") || part("part") == Some("head");
        // What breaks by itself and gives nothing (leaves, mostly) still gives nothing.
        if !server::blocks_on()
            || (event.drops.is_empty() && (half || event.breaker.is_none()))
            || event.drops.iter().any(|drop| server::stays(&drop.stack))
        {
            return Flow::Continue;
        }
        let source = host
            .state_block(event.state)
            .map(|block| format!("block {block}"));
        if let Some(stack) = source.and_then(|source| server::drop_of(source, event.breaker)) {
            let middle = |at: i32| f64::from(at) + 0.5;
            let at = [middle(event.pos.x), middle(event.pos.y), middle(event.pos.z)];
            event.drops.clear();
            event
                .drops
                .push(ItemDrop::new(stack, at, [0.0, 0.1, 0.0], 10));
        }
        Flow::Continue
    }

    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        if event.player.is_some()
            || event.kind == "minecraft:armor_stand"
            || !server::mobs_on()
            || !(event.recently_hit || !event.drops.is_empty())
        {
            return Flow::Continue;
        }
        let Some([x, y, z]) = host.entity(event.entity).and_then(|e| e.position(&*host)) else {
            return Flow::Continue;
        };
        let players = host.players().server_players();
        let killer = players
            .into_iter()
            .find(|player| i32::try_from(player.entity().id()) == Ok(event.source.causing))
            .map(PlayerRef::uuid);
        let Some(stack) = server::drop_of(format!("entity {}", event.kind), killer) else {
            return Flow::Continue;
        };
        event.drops.retain(|drop| server::stays(&drop.stack));
        event
            .drops
            .push(ItemDrop::new(stack, [x, y + 0.3, z], [0.0, 0.2, 0.0], 10));
        Flow::Continue
    }

    fn server_stopping(&self, _: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        server::close();
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event
            .commands
            .push(Command::new(&format!("{COMMAND} shuffle")));
        event
            .commands
            .push(Command::new(&format!("{COMMAND} list")));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let words: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        let [COMMAND, what @ ("shuffle" | "list")] = words[..] else {
            return Flow::Continue;
        };
        let player = host.players().acting_player();
        if what == "list" {
            if let Some(player) = player {
                server::list(host, player);
            }
            return Flow::Cancel;
        }
        if player.is_some_and(|player| !may_run(&*host, player)) {
            return Flow::Cancel;
        }
        let level = event.command.dimension.id(&*host);
        if let Some(level) = level.and_then(|id| host.level(&id)) {
            server::shuffle(host, level);
            for player in host.players().server_players() {
                let _ = player.tell(host, tr("shuffled", vec![], "gold"));
            }
        }
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    /// Players without the mod read the same English as those with it.
    #[test]
    fn the_fallbacks_are_the_english_texts() {
        let lang = include_str!("../assets/random_drops/lang/en_us.json");
        for line in include_str!("../data/random_drops/texts.txt").lines() {
            let (key, text) = line.split_once(" = ").unwrap();
            assert!(
                lang.contains(&format!("\"random_drops.{key}\": \"{text}\"")),
                "{key}"
            );
        }
    }
}
