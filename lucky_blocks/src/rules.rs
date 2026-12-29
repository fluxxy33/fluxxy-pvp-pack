//! Which surprise a Lucky Block holds, and what it does: plain rules, without the game.
use std::collections::VecDeque;

/// The six Lucky Blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Lucky,
    Fortune,
    Cursed,
    Infernal,
    Void,
    Rainbow,
}

impl Kind {
    pub const ALL: [Self; 6] = [
        Self::Lucky,
        Self::Fortune,
        Self::Cursed,
        Self::Infernal,
        Self::Void,
        Self::Rainbow,
    ];

    pub fn block(self) -> &'static str {
        match self {
            Self::Lucky => "lucky_block",
            Self::Fortune => "fortune_block",
            Self::Cursed => "cursed_block",
            Self::Infernal => "infernal_block",
            Self::Void => "void_block",
            Self::Rainbow => "rainbow_block",
        }
    }

    /// How much it leans to good surprises, from -100 to 100.
    pub fn luck(self) -> f64 {
        match self {
            Self::Lucky => 10.0,
            Self::Fortune => 90.0,
            Self::Cursed => -100.0,
            Self::Infernal | Self::Void => 0.0,
            Self::Rainbow => 25.0,
        }
    }

    /// The dust of its burst, as `particle` writes it.
    pub fn color(self) -> &'static str {
        match self {
            Self::Lucky => "[1.0,0.8,0.1]",
            Self::Fortune => "[0.2,1.0,0.4]",
            Self::Cursed => "[0.5,0.1,0.7]",
            Self::Infernal => "[1.0,0.35,0.1]",
            Self::Void => "[0.8,0.5,1.0]",
            Self::Rainbow => "[1.0,1.0,1.0]",
        }
    }

    /// The surprises one of them opens at once.
    pub fn count(self) -> usize {
        if self == Self::Rainbow { 3 } else { 1 }
    }
}

#[derive(Debug, PartialEq)]
pub enum Step {
    Drop {
        item: String,
        count: u32,
    },
    Fountain {
        item: String,
        count: u32,
    },
    Mob {
        kind: String,
        count: u32,
        nbt: String,
    },
    Command(String),
}

#[derive(Debug)]
pub struct Outcome {
    pub id: String,
    pub luck: f64,
    pub terrain: bool,
    pub rare: bool,
    /// Only this block holds it.
    pub only: Option<Kind>,
    /// In ticks after the break.
    pub steps: Vec<(u64, Step)>,
}

/// Reads `outcomes.txt`, whose head says how it is written.
pub fn parse(text: &str) -> Result<Vec<Outcome>, String> {
    let mut all: Vec<Outcome> = Vec::new();
    for (at, line) in text.lines().enumerate() {
        let line = line.trim();
        let bad = |why: &str| format!("line {}: {why}: {line}", at + 1);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(head) = line.strip_prefix('[') {
            let mut words = head
                .strip_suffix(']')
                .ok_or_else(|| bad("no ]"))?
                .split(' ');
            let id = words.next().filter(|id| !id.is_empty());
            let luck = words.next().and_then(|luck| luck.parse().ok());
            let mut made = Outcome {
                id: id.ok_or_else(|| bad("no id"))?.into(),
                luck: luck.ok_or_else(|| bad("no luck"))?,
                terrain: false,
                rare: false,
                only: None,
                steps: Vec::new(),
            };
            for flag in words {
                match flag {
                    "terrain" => made.terrain = true,
                    "rare" => made.rare = true,
                    "infernal" => made.only = Some(Kind::Infernal),
                    "void" => made.only = Some(Kind::Void),
                    _ => return Err(bad("unknown flag")),
                }
            }
            all.push(made);
            continue;
        }
        let (tick, step) = line.split_once(' ').ok_or_else(|| bad("no step"))?;
        let tick = tick.parse().map_err(|_| bad("no tick"))?;
        let (verb, rest) = step.split_once(' ').ok_or_else(|| bad("no step"))?;
        let step = match verb {
            "drop" | "fountain" => {
                // An item's components may hold spaces: its count is the last word.
                let (item, count) = rest.rsplit_once(' ').ok_or_else(|| bad("no count"))?;
                let count = count.parse().map_err(|_| bad("no count"))?;
                let item = item.into();
                if verb == "drop" {
                    Step::Drop { item, count }
                } else {
                    Step::Fountain { item, count }
                }
            }
            "mob" => {
                let mut words = rest.splitn(3, ' ');
                let kind = words.next().unwrap_or_default().into();
                let count = words.next().and_then(|count| count.parse().ok());
                Step::Mob {
                    kind,
                    count: count.ok_or_else(|| bad("no count"))?,
                    nbt: words.next().unwrap_or("{}").into(),
                }
            }
            _ => Step::Command(step.into()),
        };
        all.last_mut()
            .ok_or_else(|| bad("a step before any id"))?
            .steps
            .push((tick, step));
    }
    Ok(all)
}

/// The world's rules on surprises.
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    /// May they change blocks?
    pub terrain: bool,
    /// How likely bad ones are, in percent of normal.
    pub bad: u32,
}

/// How likely `outcome` is from a block of `kind`, against the others.
pub fn weight(outcome: &Outcome, kind: Kind, rules: Rules) -> f64 {
    let here = match outcome.only {
        Some(only) if only == kind => 7.0,
        Some(_) if kind != Kind::Rainbow => 0.0,
        _ => 1.0,
    };
    if outcome.terrain && !rules.terrain {
        return 0.0;
    }
    let bad = if outcome.luck < 0.0 {
        f64::from(rules.bad) / 100.0
    } else {
        1.0
    };
    let rare = if outcome.rare { 0.3 } else { 1.0 };
    here * bad * rare * (kind.luck() * outcome.luck / 10_000.0 * 3.0).exp()
}

/// How many surprises are remembered so they don't come again at once.
const REMEMBERED: usize = 20;

/// The next surprise, for `roll` from 0 to 1; it is not one of the last ones.
pub fn pick(
    all: &[Outcome],
    kind: Kind,
    rules: Rules,
    last: &mut VecDeque<usize>,
    roll: f64,
) -> Option<usize> {
    let weights: Vec<f64> = (0..all.len())
        .map(|i| {
            if last.contains(&i) {
                0.0
            } else {
                weight(&all[i], kind, rules)
            }
        })
        .collect();
    let mut left = roll.clamp(0.0, 1.0) * weights.iter().sum::<f64>();
    let mut found = None;
    for (i, weight) in weights
        .iter()
        .enumerate()
        .filter(|(_, weight)| **weight > 0.0)
    {
        found = Some(i);
        left -= weight;
        if left < 0.0 {
            break;
        }
    }
    last.extend(found);
    while last.len() > REMEMBERED {
        last.pop_front();
    }
    found
}

/// One command of a surprise, `tick` after the break.
#[derive(Debug, PartialEq)]
pub struct Line {
    pub tick: u64,
    pub command: String,
}

/// Whose surprise it is: the player's UUID, and the world's time.
#[derive(Clone, Copy)]
pub struct Owner {
    pub uuid: u128,
    pub time: i64,
}

/// A number after `key` in an entity's data that is this file's own (`fall`, `fuse:30s`...).
fn take(nbt: &mut String, key: &str) -> Option<f64> {
    let at = nbt.find(&format!("{key}:"))?;
    let end = nbt[at..].find([',', '}']).map_or(nbt.len(), |end| at + end);
    let value = nbt[at + key.len() + 1..end].parse().ok()?;
    let end = if nbt[end..].starts_with(',') {
        end + 1
    } else {
        end
    };
    nbt.replace_range(at..end, "");
    Some(value)
}

fn with(nbt: &str, more: &str) -> String {
    match nbt.strip_prefix('{') {
        Some("}") => format!("{{{more}}}"),
        Some(rest) => format!("{{{more},{rest}"),
        None => format!("{{{more}}}"),
    }
}

/// The commands `outcome` runs. `roll` gives numbers from 0 to 1.
pub fn lines(outcome: &Outcome, owner: Owner, mut roll: impl FnMut() -> f64) -> Vec<Line> {
    let mut lines = Vec::new();
    for (tick, step) in &outcome.steps {
        let tick = *tick;
        match step {
            Step::Drop { item, count } => {
                lines.push(Line {
                    tick,
                    command: spill(item, *count, [0.0, 0.3, 0.0]),
                });
            }
            Step::Fountain { item, count } => {
                for i in 0..u64::from(*count) {
                    let turn = roll() * std::f64::consts::TAU;
                    let far = 0.08 + roll() * 0.14;
                    let motion = [turn.cos() * far, 0.38 + roll() * 0.12, turn.sin() * far];
                    lines.push(Line {
                        tick: tick + i * 2,
                        command: spill(item, 1, motion),
                    });
                    if i % 3 == 0 {
                        let pitch = 0.9 + 0.9 * i as f64 / f64::from(*count);
                        lines.push(Line {
                            tick: tick + i * 2,
                            command: format!(
                                "playsound minecraft:entity.item.pickup block @a ~ ~ ~ 0.7 {pitch:.2}"
                            ),
                        });
                    }
                }
            }
            Step::Mob { kind, count, nbt } => {
                let mut nbt = nbt.clone();
                let fall = take(&mut nbt, "fall").unwrap_or(0.0);
                for i in 0..*count {
                    // Spread round the block, near enough to be inside a small room.
                    let turn =
                        (f64::from(i) + roll() * 0.7) / f64::from(*count) * std::f64::consts::TAU;
                    let far = if *count == 1 {
                        0.0
                    } else {
                        1.2 + roll() * if fall > 0.0 { 3.0 } else { 0.8 }
                    };
                    let at = format!("~{:.2} ~{fall} ~{:.2}", turn.cos() * far, turn.sin() * far);
                    let data = match kind.as_str() {
                        "falling_block" => with(&nbt, "CancelDrop:0b"),
                        _ => nbt.clone(),
                    };
                    lines.push(Line {
                        tick,
                        command: format!("summon {kind} {at} {data}"),
                    });
                }
            }
            Step::Command(command) => lines.push(Line {
                tick,
                command: command.clone(),
            }),
        }
    }
    let ints = (0..4)
        .rev()
        .map(|i| ((owner.uuid >> (32 * i)) as u32 as i32).to_string());
    let ints = format!("[I;{}]", ints.collect::<Vec<_>>().join(","));
    for line in &mut lines {
        if line.command.contains('{') {
            line.command = line
                .command
                .replace("{owner}", &ints)
                .replace("{soon}", &(owner.time + 1200).to_string());
        }
    }
    lines.sort_by_key(|line| line.tick);
    lines
}

/// An item out of the block, moving.
fn spill(item: &str, count: u32, [x, y, z]: [f64; 3]) -> String {
    let item = item_data(item, count);
    format!("summon item ~ ~0.5 ~ {{Item:{item},Motion:[{x:.3}d,{y:.3}d,{z:.3}d],PickupDelay:10}}")
}

/// `id[component=value,...]`, as `give` takes an item, as an item's saved data.
fn item_data(item: &str, count: u32) -> String {
    let full = |id: &str| {
        let space = if id.contains(':') { "" } else { "minecraft:" };
        format!("\"{space}{id}\"")
    };
    let (id, components) = match item.split_once('[') {
        Some((id, rest)) => (id, rest.strip_suffix(']').unwrap_or(rest)),
        None => (item, ""),
    };
    let mut parts = Vec::new();
    let (mut deep, mut quoted, mut start) = (0, false, 0);
    for (at, c) in components.char_indices().chain([(components.len(), ',')]) {
        match c {
            '"' => quoted = !quoted,
            '{' | '[' if !quoted => deep += 1,
            '}' | ']' if !quoted => deep -= 1,
            ',' if !quoted && deep == 0 => {
                if let Some((key, value)) = components[start..at].split_once('=') {
                    parts.push(format!("{}:{value}", full(key)));
                }
                start = at + 1;
            }
            _ => {}
        }
    }
    let id = full(id);
    format!(
        "{{id:{id},count:{count},components:{{{}}}}}",
        parts.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAIR: Rules = Rules {
        terrain: true,
        bad: 100,
    };

    fn all() -> Vec<Outcome> {
        parse(include_str!("../data/lucky_blocks/outcomes.txt")).unwrap()
    }

    /// The share of good surprises among those a block of `kind` can hold.
    fn good(kind: Kind) -> f64 {
        let all = all();
        let of = |f: fn(&Outcome) -> bool| {
            all.iter()
                .filter(|o| f(o))
                .map(|o| weight(o, kind, FAIR))
                .sum::<f64>()
        };
        of(|o| o.luck > 0.0) / of(|_| true)
    }

    #[test]
    fn the_file_reads_and_its_ids_are_unique() {
        let all = all();
        assert_eq!(all.len(), 129);
        let mut ids: Vec<_> = all.iter().map(|o| &o.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 129);
        for o in &all {
            assert!(!o.steps.is_empty() && o.luck.abs() <= 100.0, "{}", o.id);
        }
        assert!(parse("0 drop dirt 1").is_err());
        assert!(parse("[a 0 what]").is_err());
        assert!(parse("[a 0]\n0 drop dirt lots").is_err());
    }

    #[test]
    fn a_blocks_luck_shows() {
        assert!(good(Kind::Fortune) > 0.93, "{}", good(Kind::Fortune));
        assert!(good(Kind::Cursed) < 0.12, "{}", good(Kind::Cursed));
        assert!(
            (0.5..0.75).contains(&good(Kind::Lucky)),
            "{}",
            good(Kind::Lucky)
        );
    }

    #[test]
    fn some_belong_to_one_block_and_rules_hold() {
        let all = all();
        let find = |id: &str| all.iter().find(|o| o.id == id).unwrap();
        assert_eq!(weight(find("blaze_trio"), Kind::Lucky, FAIR), 0.0);
        assert_eq!(weight(find("blaze_trio"), Kind::Void, FAIR), 0.0);
        assert!(weight(find("blaze_trio"), Kind::Infernal, FAIR) > 0.0);
        assert!(weight(find("blaze_trio"), Kind::Rainbow, FAIR) > 0.0);
        let safe = Rules {
            terrain: false,
            bad: 0,
        };
        assert_eq!(
            weight(
                find("tnt_rain"),
                Kind::Lucky,
                Rules {
                    terrain: false,
                    ..FAIR
                }
            ),
            0.0
        );
        assert_eq!(weight(find("warden"), Kind::Cursed, safe), 0.0);
        assert!(weight(find("diamond_shower"), Kind::Cursed, safe) > 0.0);
    }

    #[test]
    fn the_last_ones_do_not_come_back_at_once() {
        let all = all();
        let mut last = VecDeque::new();
        // The same roll every time would give the same one.
        let picks: Vec<_> = (0..20)
            .map(|_| pick(&all, Kind::Lucky, FAIR, &mut last, 0.5).unwrap())
            .collect();
        let mut once = picks.clone();
        once.sort_unstable();
        once.dedup();
        assert_eq!(once.len(), 20);
        assert_eq!(
            pick(&all, Kind::Lucky, FAIR, &mut VecDeque::new(), 0.0),
            Some(0)
        );
        assert!(pick(&all, Kind::Lucky, FAIR, &mut VecDeque::new(), 1.0).is_some());
        assert_eq!(
            pick(&[], Kind::Lucky, FAIR, &mut VecDeque::new(), 0.5),
            None
        );
    }

    #[test]
    fn steps_become_commands() {
        let text =
            "[a 1]\n5 mob wolf 2 {fall:9,Owner:{owner}}\n0 fountain apple[x={a: 1}] 2\n0 say hi";
        let o = &parse(text).unwrap()[0];
        let owner = Owner {
            uuid: 0x00000001_00000002_00000003_ffffffff,
            time: 0,
        };
        let lines = lines(o, owner, || 0.5);
        let ticks: Vec<_> = lines.iter().map(|l| l.tick).collect();
        assert_eq!(ticks, [0, 0, 0, 2, 5, 5]);
        assert!(lines[0].command.starts_with(
            r#"summon item ~ ~0.5 ~ {Item:{id:"minecraft:apple",count:1,components:{"minecraft:x":{a: 1}}},"#
        ));
        assert!(lines[4].command.starts_with("summon wolf ~"));
        assert!(lines[4].command.contains(" ~9 ~"));
        assert!(lines[4].command.ends_with("{Owner:[I;1,2,3,-1]}"));
    }

    #[test]
    fn items_become_data() {
        assert_eq!(
            item_data(r#"bow[a={b:[1,2],c:"x,y"},my:d=epic]"#, 2),
            r#"{id:"minecraft:bow",count:2,components:{"minecraft:a":{b:[1,2],c:"x,y"},"my:d":epic}}"#
        );
        assert_eq!(
            item_data("lucky:x", 1),
            r#"{id:"lucky:x",count:1,components:{}}"#
        );
    }
}
