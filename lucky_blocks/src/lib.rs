//! Lucky Blocks: break one and something happens, good or bad.
//!
//! The surprises are in `outcomes.txt`; `rules` reads and picks them. Here a break asks for one, and
//! its commands run over the next ticks as the player, from where the block stood.
mod rules;

use mod_api::*;
use rules::{Kind, Outcome, Owner, Rules};
use std::collections::VecDeque;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

const ID: &str = "lucky_blocks";
const TERRAIN: &str = "lucky_blocks:surprises_change_blocks";
const BAD: &str = "lucky_blocks:bad_surprises_percent";
const COMMAND: &str = "luckyblock";
/// What a surprise lent a player, which leaving the world would leave on them.
const LENT: [(&str, &str); 5] = [
    ("scale", "size"),
    ("step_height", "step"),
    ("gravity", "gravity"),
    ("safe_fall_distance", "fall"),
    ("block_interaction_range", "reach"),
];

static OUTCOMES: LazyLock<Vec<Outcome>> = LazyLock::new(|| {
    // A test reads the same file, so it can't be wrong here.
    rules::parse(include_str!("../data/lucky_blocks/outcomes.txt")).unwrap_or_default()
});

/// A command to run at `due`.
struct Due {
    due: u64,
    /// What comes before the command: where it runs, and as who.
    from: String,
    command: String,
}

struct State {
    ticks: u64,
    due: Vec<Due>,
    last: VecDeque<usize>,
}

static STATE: Mutex<State> = Mutex::new(State {
    ticks: 0,
    due: Vec::new(),
    last: VecDeque::new(),
});

fn lock() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn rules(host: &dyn ServerHost) -> Rules {
    let terrain = !matches!(host.game_rule(TERRAIN), Ok(GameRuleValue::Bool(false)));
    let bad = match host.game_rule(BAD) {
        Ok(GameRuleValue::Int(bad)) => bad.max(0).unsigned_abs(),
        _ => 100,
    };
    Rules { terrain, bad }
}

/// `line`, as the server's console would. A refusal (a modifier already gone) changes nothing.
fn run(host: &mut dyn ServerHost, line: &str) {
    host.commands().run_command(line);
}

fn name(outcome: &Outcome) -> Text {
    Text::translate(format!("{ID}.outcome.{}", outcome.id), vec![])
}

/// Opens a block of `kind` at `pos` for `player`: `wanted`, or what luck gives.
fn open(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    pos: [i32; 3],
    kind: Kind,
    wanted: Option<usize>,
) {
    let entity = player.entity();
    let (Some(uuid), Some(level)) = (entity.uuid(host), entity.level(host)) else {
        return;
    };
    let rules = rules(host);
    let time = level.game_time(host).unwrap_or(0);
    let count = if wanted.is_some() { 1 } else { kind.count() };
    let id = format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        (uuid >> 96) as u32,
        (uuid >> 80) as u16,
        (uuid >> 64) as u16,
        (uuid >> 48) as u16,
        uuid as u64 & 0xffff_ffff_ffff
    );
    let [x, y, z] = pos;
    let from = format!(
        "execute in {} positioned {x}.5 {y} {z}.5 as {id} run ",
        level.dimension_id()
    );
    let mut now = vec![
        format!(
            "particle minecraft:dust{{color:{},scale:1.6}} ~ ~0.5 ~ 0.45 0.45 0.45 0 50",
            kind.color()
        ),
        "particle minecraft:firework ~ ~0.5 ~ 0.1 0.1 0.1 0.12 25".into(),
        "playsound minecraft:block.amethyst_block.chime block @a ~ ~ ~ 1 1.4".into(),
        "advancement grant @s only lucky_blocks:root".into(),
    ];
    if kind == Kind::Rainbow {
        now.push("advancement grant @s only lucky_blocks:rainbow".into());
    }
    let mut title: Option<Text> = None;
    let mut roll = || level.with_random(host, |r| r.next_double()).unwrap_or(0.5);
    for _ in 0..count {
        let picked = wanted.or_else(|| {
            let chance = roll();
            rules::pick(&OUTCOMES, kind, rules, &mut lock().last, chance)
        });
        let Some(outcome) = picked.and_then(|at| OUTCOMES.get(at)) else {
            continue;
        };
        title = Some(match title {
            Some(title) => title.append(Text::literal(" + ")).append(name(outcome)),
            None => name(outcome),
        });
        if outcome.luck >= 90.0 {
            now.push("advancement grant @s only lucky_blocks:jackpot".into());
            now.push(
                "playsound minecraft:ui.toast.challenge_complete player @a ~ ~ ~ 0.7 1".into(),
            );
        } else if outcome.luck <= -90.0 {
            now.push("advancement grant @s only lucky_blocks:doom".into());
        }
        let lines = rules::lines(outcome, Owner { uuid, time }, &mut roll);
        let mut state = lock();
        let ticks = state.ticks;
        state.due.extend(lines.into_iter().map(|line| Due {
            // From the next tick: what the break drops and removes is done by then.
            due: ticks + 1 + line.tick,
            from: from.clone(),
            command: line.command,
        }));
    }
    if let Some(title) = title {
        let _ = player.action_bar(host, title);
    }
    for command in now {
        run(host, &format!("{from}{command}"));
    }
}

#[derive(Default)]
struct LuckyBlocks;

#[mod_api::horizon_mod]
impl Hooks for LuckyBlocks {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        // A refusal already stops the mod from loading, with its reason.
        let category = "lucky_blocks:lucky_blocks";
        let _ = r.game_rule_category(category);
        let _ = r.game_rule_bool(TERRAIN, category, true);
        let _ = r.game_rule_int(BAD, category, 100, 0, 1000);
    }

    fn player_destroyed_block(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerDestroyedBlockEvent,
    ) {
        let id = event.state.block().id(host);
        let Some(name) = id.strip_prefix("lucky_blocks:") else {
            return;
        };
        let kind = Kind::ALL.into_iter().find(|kind| kind.block() == name);
        if let (Some(kind), Some(player)) = (kind, host.players().acting_player()) {
            open(host, player, event.pos, kind, None);
        }
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(
            event.phase,
            ServerTickPhase::ServerTickEnd {
                world_running: true
            }
        ) {
            return;
        }
        let now = {
            let mut state = lock();
            state.ticks += 1;
            if state.due.is_empty() {
                return;
            }
            let ticks = state.ticks;
            let (now, later) = std::mem::take(&mut state.due)
                .into_iter()
                .partition::<Vec<_>, _>(|line| line.due <= ticks);
            state.due = later;
            now
        };
        for line in now {
            run(host, &format!("{}{}", line.from, line.command));
        }
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        // Out in the middle of one, its end never came.
        for (attribute, id) in LENT {
            let name = event.name;
            run(
                host,
                &format!(
                    "attribute {name} minecraft:{attribute} modifier remove lucky_blocks:{id}"
                ),
            );
        }
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        let mut state = lock();
        state.due.clear();
        state.last.clear();
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event
            .commands
            .push(Command::op(&format!("{COMMAND} list"), 2));
        event
            .commands
            .push(Command::op(&format!("{COMMAND} open <surprise:word>"), 2));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let words: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        match words[..] {
            [COMMAND, "list"] => {
                let ids: Vec<_> = OUTCOMES.iter().map(|outcome| outcome.id.as_str()).collect();
                let _ = host.commands().feedback(Text::literal(ids.join(", ")));
            }
            [COMMAND, "open"] => {
                let wanted = event.command.arguments.first().and_then(|argument| {
                    let CommandArgumentValue::String(id) = &argument.value else {
                        return None;
                    };
                    OUTCOMES.iter().position(|outcome| outcome.id == *id)
                });
                match (wanted, host.players().acting_player()) {
                    (Some(at), Some(player)) => {
                        let pos = event.command.position.map(|at| at.floor() as i32);
                        // Beside the player, as a block they broke is.
                        open(
                            host,
                            player,
                            [pos[0] + 2, pos[1], pos[2]],
                            Kind::Lucky,
                            Some(at),
                        );
                    }
                    _ => {
                        let line = Text::translate(format!("{ID}.command.unknown"), vec![]);
                        let _ = host.commands().failure(line);
                    }
                }
            }
            _ => return Flow::Continue,
        }
        Flow::Cancel
    }
}
