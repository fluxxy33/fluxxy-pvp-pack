//! What NPCs, quests and offers are, without the game: read, count, choose.

/// What a quest asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// Give the NPC items.
    Bring,
    /// Defeat mobs.
    Hunt,
    /// Break blocks.
    Mine,
    /// Go somewhere: the target is `x y z`.
    Visit,
    /// Speak to the NPC of that name.
    Talk,
}

impl Goal {
    pub const ALL: [Self; 5] = [Self::Bring, Self::Hunt, Self::Mine, Self::Visit, Self::Talk];

    pub fn name(self) -> &'static str {
        match self {
            Self::Bring => "bring",
            Self::Hunt => "hunt",
            Self::Mine => "mine",
            Self::Visit => "visit",
            Self::Talk => "talk",
        }
    }
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|goal| goal.name() == name)
    }
}

/// The most a quest may ask of one thing.
pub const MOST: u32 = 2304;
/// How near a visited place counts, sideways.
const NEAR: f64 = 12.0;

/// `target` as a full id: `Zombie` is `minecraft:zombie`. None when it can't be one.
pub fn id(target: &str) -> Option<String> {
    let target = target.trim().to_lowercase().replace(' ', "_");
    let (space, path) = target.split_once(':').unwrap_or(("minecraft", &target));
    let fits = |text: &str, more: &str| {
        !text.is_empty()
            && text
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || more.contains(c))
    };
    (fits(space, "_-.") && fits(path, "_-./")).then(|| format!("{space}:{path}"))
}

/// The place `x y z` or `x, z` (at any height).
pub fn place(target: &str) -> Option<[Option<f64>; 3]> {
    let numbers: Vec<f64> = target
        .split([' ', ','])
        .filter(|part| !part.is_empty())
        .map(|part| part.parse().ok().filter(|n: &f64| n.abs() <= 3.0e7))
        .collect::<Option<_>>()?;
    match numbers[..] {
        [x, y, z] => Some([Some(x), Some(y), Some(z)]),
        [x, z] => Some([Some(x), None, Some(z)]),
        _ => None,
    }
}

/// Is one who stands `at` there?
pub fn reached(target: &str, at: [f64; 3]) -> bool {
    place(target).is_some_and(|place| {
        let away = |i: usize| place[i].map_or(0.0, |to| to - at[i]);
        away(0).hypot(away(2)) <= NEAR && away(1).abs() <= NEAR
    })
}

/// Does breaking `broken` count for `target`? An ore counts from deepslate too.
pub fn mines(target: &str, broken: &str) -> bool {
    target == broken
        || target
            .split_once(':')
            .is_some_and(|(space, path)| broken == format!("{space}:deepslate_{path}"))
}

/// Which stacks to take from, and how many, to pay `price` out of `has`. None when it falls short.
pub fn pay(has: &[u32], price: u32) -> Option<Vec<u32>> {
    let mut left = price;
    let taken = has.iter().map(|has| {
        let take = left.min(*has);
        left -= take;
        take
    });
    let taken = taken.collect();
    (left == 0).then_some(taken)
}

/// The `question = answer` lines an owner typed. Others are left out.
pub fn topics(text: &str) -> Vec<(String, String)> {
    let topic = |line: &str| {
        let (ask, answer) = line.split_once('=')?;
        let (ask, answer) = (ask.trim(), answer.trim());
        (!ask.is_empty() && !answer.is_empty()).then(|| (ask.into(), answer.into()))
    };
    text.lines().filter_map(topic).take(8).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skin<'a> {
    /// One every client has, by its name.
    Known(&'a str),
    /// The skin of the player of that name.
    Player(&'a str),
}

const KNOWN: [&str; 9] = [
    "alex", "ari", "efe", "kai", "makena", "noor", "steve", "sunny", "zuri",
];

/// The skin an owner typed; Steve's when it can't be one.
pub fn skin(text: &str) -> Skin<'_> {
    let text = text.trim();
    if let Some(known) = KNOWN
        .into_iter()
        .find(|known| known.eq_ignore_ascii_case(text))
    {
        return Skin::Known(known);
    }
    let fits = (3..=16).contains(&text.len())
        && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if fits {
        Skin::Player(text)
    } else {
        Skin::Known("steve")
    }
}

/// How far two points are.
pub fn reach(from: [f64; 3], to: [f64; 3]) -> f64 {
    let [dx, dy, dz] = std::array::from_fn(|i| to[i] - from[i]);
    dx.hypot(dy).hypot(dz)
}

/// The yaw and the pitch, in degrees, from an eye to another.
pub fn look(from: [f64; 3], to: [f64; 3]) -> [f32; 2] {
    let [dx, dy, dz] = std::array::from_fn(|i| to[i] - from[i]);
    let yaw = (-dx).atan2(dz).to_degrees();
    [
        yaw as f32,
        (-dy.atan2(dx.hypot(dz)).to_degrees() as f32).clamp(-40.0, 40.0),
    ]
}

/// A quest of a ready-made NPC.
#[derive(Debug, PartialEq)]
pub struct ReadyQuest {
    pub key: String,
    pub goal: Goal,
    pub target: String,
    pub amount: u32,
    pub reward: (String, u32),
    pub xp: u32,
}

/// Someone ready to place: the file `ready.txt` says the form.
#[derive(Debug, PartialEq)]
pub struct Ready {
    pub id: String,
    pub skin: String,
    pub held: String,
    /// What is sold, then its price.
    pub offers: Vec<[(String, u32); 2]>,
    pub quests: Vec<ReadyQuest>,
}

fn counted(text: &str) -> Option<(String, u32)> {
    let (count, item) = text.trim().split_once(' ')?;
    Some((
        id(item)?,
        count.parse().ok().filter(|n| (1..=MOST).contains(n))?,
    ))
}

/// The ready-made ones of `text`, or what is wrong with it.
pub fn ready(text: &str) -> Result<Vec<Ready>, String> {
    let mut all: Vec<Ready> = Vec::new();
    for line in text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let wrong = || format!("not understood: {line}");
        if let Some(head) = line
            .strip_prefix('[')
            .and_then(|line| line.strip_suffix(']'))
        {
            let [name, skin, held] = head.split_whitespace().collect::<Vec<_>>()[..] else {
                return Err(wrong());
            };
            all.push(Ready {
                id: name.into(),
                skin: skin.into(),
                held: id(held).ok_or_else(wrong)?,
                offers: Vec::new(),
                quests: Vec::new(),
            });
            continue;
        }
        let who = all.last_mut().ok_or_else(wrong)?;
        let (what, rest) = line.split_once(' ').ok_or_else(wrong)?;
        if what == "sell" {
            let (sold, price) = rest.split_once(" for ").ok_or_else(wrong)?;
            who.offers.push([
                counted(sold).ok_or_else(wrong)?,
                counted(price).ok_or_else(wrong)?,
            ]);
            continue;
        }
        // quest KEY GOAL AMOUNT TARGET -> COUNT ITEM, XP xp
        let (ask, reward) = rest.split_once("->").ok_or_else(wrong)?;
        let [key, goal, amount, target] = ask.split_whitespace().collect::<Vec<_>>()[..] else {
            return Err(wrong());
        };
        let (item, xp) = reward.split_once(',').ok_or_else(wrong)?;
        who.quests.push(ReadyQuest {
            key: key.into(),
            goal: Goal::named(goal).ok_or_else(wrong)?,
            target: id(target).ok_or_else(wrong)?,
            amount: amount.parse().map_err(|_| wrong())?,
            reward: counted(item).ok_or_else(wrong)?,
            xp: xp
                .trim()
                .trim_end_matches(" xp")
                .parse()
                .map_err(|_| wrong())?,
        });
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_an_owner_types_becomes_an_id_or_nothing() {
        assert_eq!(id("Zombie").as_deref(), Some("minecraft:zombie"));
        assert_eq!(id(" Iron Ingot ").as_deref(), Some("minecraft:iron_ingot"));
        assert_eq!(
            id("lucky_blocks:lucky_block").as_deref(),
            Some("lucky_blocks:lucky_block")
        );
        for bad in ["", "a:b:c", "é", "say {}", ":x"] {
            assert_eq!(id(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_place_is_reached_from_near_it() {
        assert!(reached("100 64 -200", [105.0, 70.0, -195.0]));
        assert!(!reached("100 64 -200", [105.0, 90.0, -195.0]));
        assert!(!reached("100 64 -200", [120.0, 64.0, -200.0]));
        assert!(reached("100, -200", [100.0, 250.0, -200.0]));
        for bad in ["", "1", "a b c", "1 2 3 4", "nan 0", "9e99 0"] {
            assert!(!reached(bad, [0.0; 3]), "{bad}");
        }
    }

    #[test]
    fn a_price_is_taken_whole_or_not_at_all() {
        assert_eq!(pay(&[3, 0, 64], 5), Some(vec![3, 0, 2]));
        assert_eq!(pay(&[5], 5), Some(vec![5]));
        assert_eq!(pay(&[3, 1], 5), None);
        assert_eq!(pay(&[], 1), None);
    }

    #[test]
    fn an_ore_counts_from_deepslate_too() {
        assert!(mines("minecraft:iron_ore", "minecraft:iron_ore"));
        assert!(mines("minecraft:iron_ore", "minecraft:deepslate_iron_ore"));
        assert!(!mines("minecraft:deepslate_iron_ore", "minecraft:iron_ore"));
        assert!(!mines("minecraft:iron_ore", "minecraft:gold_ore"));
    }

    #[test]
    fn topics_are_lines_with_both_sides() {
        let read = topics("Who are you? = A baker = still\nnothing here\n = x\nWhere? = ");
        assert_eq!(read, [("Who are you?".into(), "A baker = still".into())]);
    }

    #[test]
    fn a_skin_is_known_or_a_players() {
        assert_eq!(skin("Alex"), Skin::Known("alex"));
        assert_eq!(skin("Notch"), Skin::Player("Notch"));
        assert_eq!(skin("not a name"), Skin::Known("steve"));
        assert_eq!(skin(""), Skin::Known("steve"));
    }

    #[test]
    fn heads_turn_as_the_game_measures() {
        let near = |a: [f32; 2], b: [f32; 2]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.01);
        // South is 0, west 90; down is positive.
        assert!(near(look([0.0; 3], [0.0, 0.0, 5.0]), [0.0, 0.0]));
        assert!(near(look([0.0; 3], [-5.0, 0.0, 0.0]), [90.0, 0.0]));
        assert!(near(look([0.0, 1.0, 0.0], [0.0, 0.0, 2.0]), [0.0, 26.565]));
    }

    #[test]
    fn the_ready_made_ones_are_whole() {
        let all = ready(include_str!("../data/npcs_and_quests/ready.txt")).unwrap();
        let texts = include_str!("../data/npcs_and_quests/texts.txt");
        let known = |key: &str| {
            texts
                .lines()
                .any(|line| line.split_once(" = ").is_some_and(|(k, _)| k == key))
        };
        assert!(all.len() >= 8);
        for who in &all {
            assert!(
                !who.offers.is_empty() && !who.quests.is_empty(),
                "{}",
                who.id
            );
            for key in ["role", "hello"] {
                assert!(
                    known(&format!("ready.{}.{key}", who.id)),
                    "{} {key}",
                    who.id
                );
            }
            for quest in &who.quests {
                assert!((1..=MOST).contains(&quest.amount));
                for key in ["title", "story"] {
                    assert!(
                        known(&format!("quest.{}.{key}", quest.key)),
                        "{} {key}",
                        quest.key
                    );
                }
            }
        }
        assert!(ready("sell 1 stone for 1 dirt").is_err());
        assert!(ready("[a steve stone]\nsell 0 stone for 1 dirt").is_err());
    }
}
