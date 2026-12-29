//! The dialogs: what players read and what owners fill in. They are the game's own, so players
//! without the mod see them too.
use crate::data::{Active, Log, Npc, Quest, compound, int, string};
use crate::rules::{Goal, topics};
use crate::{ID, READY};
use mod_api::*;

/// The text `key` of the mod, in English for who hasn't got it.
pub fn tr(key: &str, args: Vec<Text>) -> Text {
    Text::translate_with_fallback(format!("{ID}.{key}"), english(key), args)
}

fn english(key: &str) -> &str {
    static TEXTS: &str = include_str!("../data/npcs_and_quests/texts.txt");
    let find = |line: &'static str| {
        line.split_once(" = ")
            .filter(|(k, _)| *k == key)
            .map(|(_, text)| text)
    };
    TEXTS.lines().find_map(find).unwrap_or(key)
}

/// The words of `text` as a field shows them to their owner.
pub fn plain(text: &str) -> &str {
    text.strip_prefix('@').map_or(text, english)
}

/// What an NPC says: its owner's words, or one of the mod's (`@key`).
pub fn said(text: &str) -> Text {
    match text.strip_prefix('@') {
        Some(key) => tr(key, vec![]),
        None => Text::literal(text),
    }
}

/// The name of an item, a mob or a block, by its id.
pub fn called(goal: Goal, target: &str) -> Text {
    let kind = match goal {
        Goal::Hunt => "entity",
        Goal::Mine => "block",
        Goal::Bring => "item",
        Goal::Visit | Goal::Talk => return Text::literal(target),
    };
    let key = target.replace([':', '/'], ".");
    let plain = target
        .split_once(':')
        .map_or(target, |(_, path)| path)
        .replace('_', " ");
    // A block's item goes by the block's name.
    if goal == Goal::Bring && !item_named(target) {
        return Text::translate_with_fallback(format!("block.{key}"), plain, vec![]);
    }
    Text::translate_with_fallback(format!("{kind}.{key}"), plain, vec![])
}

/// Is that item no block, as far as names go? The ones the mod's own quests ask for.
fn item_named(target: &str) -> bool {
    ![
        "sapling", "poppy", "cactus", "mushroom", "stem", "log", "planks", "stone", "dirt", "wool",
        "_ore", "_block",
    ]
    .iter()
    .any(|end| target.ends_with(end))
}

pub fn stack_name(host: &dyn Host, stack: &ItemStack) -> Text {
    host.hover_name_text(stack)
        .unwrap_or_else(|_| Text::literal("?"))
}

pub fn n(number: u32) -> Text {
    Text::literal(number.to_string())
}

pub fn goal(quest: &Quest) -> Text {
    let args = vec![n(quest.amount), called(quest.goal, &quest.target)];
    tr(&format!("goal.{}", quest.goal.name()), args)
}

pub fn reward(host: &dyn Host, quest: &Quest) -> Text {
    match &quest.reward {
        Some(reward) => tr(
            "reward",
            vec![n(reward.count()), stack_name(host, reward), n(quest.xp)],
        ),
        None => tr("reward.xp", vec![n(quest.xp)]),
    }
}

/// One page, being filled.
pub struct Page<'a> {
    host: &'a dyn Host,
    npc: u32,
    title: Text,
    body: Vec<Tag>,
    inputs: Vec<Tag>,
    buttons: Vec<Tag>,
}

impl<'a> Page<'a> {
    pub fn new(host: &'a dyn Host, npc: u32, title: Text) -> Self {
        Self {
            host,
            npc,
            title,
            body: Vec::new(),
            inputs: Vec::new(),
            buttons: Vec::new(),
        }
    }
    fn tag(&self, text: &Text) -> Tag {
        self.host.text_to_nbt(text).unwrap_or_else(|_| string("?"))
    }
    pub fn line(mut self, text: Text) -> Self {
        let line = [
            ("type", string("minecraft:plain_message")),
            ("contents", self.tag(&text)),
            ("width", int(280)),
        ];
        self.body.push(Tag::Compound(compound(line)));
        self
    }
    /// A picture of `stack` with `text` beside it.
    pub fn item(mut self, stack: &ItemStack, text: Text) -> Self {
        let Some(item) = stack.to_saved_nbt(self.host) else {
            return self.line(text);
        };
        let about = compound([("contents", self.tag(&text)), ("width", int(240))]);
        let line = [
            ("type", string("minecraft:item")),
            ("item", Tag::Compound(item)),
            ("description", Tag::Compound(about)),
        ];
        self.body.push(Tag::Compound(compound(line)));
        self
    }
    fn input(
        mut self,
        key: &str,
        label: &str,
        more: impl IntoIterator<Item = (&'static str, Tag)>,
    ) -> Self {
        let mut input = compound([
            ("key", string(key)),
            ("label", self.tag(&tr(label, vec![]))),
        ]);
        input.extend(compound(more));
        self.inputs.push(Tag::Compound(input));
        self
    }
    pub fn ask(self, key: &str, label: &str, now: &str, most: u32) -> Self {
        let more = [
            ("type", string("minecraft:text")),
            ("initial", string(now)),
            ("max_length", int(most)),
            ("width", int(280)),
        ];
        self.input(key, label, more)
    }
    pub fn ask_lines(self, key: &str, label: &str, now: &str) -> Self {
        let lines = compound([("max_lines", int(12)), ("height", int(76))]);
        let more = [
            ("type", string("minecraft:text")),
            ("initial", string(now)),
            ("max_length", int(1200)),
            ("width", int(280)),
            ("multiline", Tag::Compound(lines)),
        ];
        self.input(key, label, more)
    }
    pub fn tick(self, key: &str, label: &str, now: bool) -> Self {
        // What the box sends reads as a number.
        let more = [
            ("type", string("minecraft:boolean")),
            ("initial", Tag::Byte(now.into())),
        ];
        self.input(key, label, more)
    }
    pub fn slide(self, key: &str, label: &str, [from, to, step, now]: [u32; 4]) -> Self {
        let float = |n: u32| Tag::Float((n as f32).to_bits());
        let more = [
            ("type", string("minecraft:number_range")),
            ("start", float(from)),
            ("end", float(to)),
            ("step", float(step)),
            ("initial", float(now)),
            ("width", int(280)),
        ];
        self.input(key, label, more)
    }
    pub fn choose(self, key: &str, label: &str, options: &[(String, Text)], now: &str) -> Self {
        let options = options.iter().map(|(id, text)| {
            let option = [
                ("id", string(id)),
                ("display", self.tag(text)),
                ("initial", Tag::Byte((id == now).into())),
            ];
            Tag::Compound(compound(option))
        });
        let more = [
            ("type", string("minecraft:single_option")),
            ("options", Tag::List(options.collect())),
            ("width", int(280)),
        ];
        self.input(key, label, more)
    }
    /// A button that tells the server `what`, of the thing number `index`, with what was filled in.
    pub fn button(mut self, label: Text, what: &str, index: usize) -> Self {
        let told = compound([
            ("npc", int(self.npc)),
            ("do", string(what)),
            ("index", int(u32::try_from(index).unwrap_or(0))),
        ]);
        let action = compound([
            ("type", string("minecraft:dynamic/custom")),
            ("id", string(&format!("{ID}:do"))),
            ("additions", Tag::Compound(told)),
        ]);
        let button = [
            ("label", self.tag(&label)),
            ("width", int(200)),
            ("action", Tag::Compound(action)),
        ];
        self.buttons.push(Tag::Compound(compound(button)));
        self
    }
    /// The page, with `last` as the button that closes it.
    pub fn dialog(self, last: &str) -> Compound {
        let exit = compound([("label", self.tag(&tr(last, vec![]))), ("width", int(200))]);
        let mut page = compound([
            ("title", self.tag(&self.title)),
            ("body", Tag::List(self.body)),
            ("inputs", Tag::List(self.inputs)),
            ("can_close_with_escape", Tag::Byte(1)),
            ("pause", Tag::Byte(0)),
            ("after_action", string("close")),
        ]);
        if self.buttons.is_empty() {
            page.extend(compound([
                ("type", string("minecraft:notice")),
                ("action", Tag::Compound(exit)),
            ]));
        } else {
            page.extend(compound([
                ("type", string("minecraft:multi_action")),
                ("actions", Tag::List(self.buttons)),
                ("columns", int(1)),
                ("exit_action", Tag::Compound(exit)),
            ]));
        }
        page
    }
}

pub fn colored(mut text: Text, color: &str) -> Text {
    text.style.color = Some(color.into());
    text
}

/// The NPC speaks: greeting, questions, its shop and its quest.
pub fn talk(host: &dyn Host, id: u32, npc: &Npc, log: &Log, day: u32) -> Compound {
    let mut page = Page::new(host, id, said(&npc.name)).line(said(&npc.hello));
    let next = log.next(npc, day);
    if let Some(quest) = next {
        let known = log.on(&quest.id).is_some();
        let label = tr(
            if known { "open_quest" } else { "new_quest" },
            vec![said(&quest.title)],
        );
        page = page.button(colored(label, "gold"), "quest", 0);
    }
    if !npc.offers.is_empty() {
        page = page.button(tr("shop", vec![]), "shop", 0);
    }
    for (index, (ask, _)) in topics(&npc.topics).iter().enumerate() {
        page = page.button(Text::literal(ask), "topic", index);
    }
    if next.is_none() && !npc.quests.is_empty() {
        page = page.line(colored(tr("no_more", vec![]), "gray"));
    }
    page.dialog("bye")
}

pub fn answer(host: &dyn Host, id: u32, npc: &Npc, index: usize) -> Option<Compound> {
    let (ask, answer) = topics(&npc.topics).into_iter().nth(index)?;
    let page = Page::new(host, id, said(&npc.name)).line(colored(Text::literal(ask), "gray"));
    Some(
        page.line(Text::literal(answer))
            .button(tr("back", vec![]), "talk", 0)
            .dialog("bye"),
    )
}

/// The quest as its NPC tells it. `have` is how far the player is, None before they take it.
pub fn quest(host: &dyn Host, id: u32, npc: &Npc, quest: &Quest, have: Option<u32>) -> Compound {
    let mut page = Page::new(host, id, said(&quest.title))
        .line(said(&quest.story))
        .line(colored(goal(quest), "gold"));
    let reward_line = colored(reward(host, quest), "green");
    page = match &quest.reward {
        Some(item) => page.item(item, reward_line),
        None => page.line(reward_line),
    };
    let last = match have {
        None => {
            page = page.button(tr("accept", vec![]), "accept", 0);
            "later"
        }
        Some(have) => {
            let args = vec![said(&npc.name), n(have.min(quest.amount)), n(quest.amount)];
            page = page.line(tr("progress", args));
            if have >= quest.amount {
                page = page.button(tr("give", vec![]), "finish", 0);
            }
            page = page.button(tr("abandon", vec![]), "abandon", 0);
            if have >= quest.amount {
                "later"
            } else {
                "not_yet"
            }
        }
    };
    page.dialog(last)
}

pub fn journal(host: &dyn Host, log: &Log, have: impl Fn(&Active) -> u32) -> Compound {
    let mut page = Page::new(host, 0, tr("journal", vec![]));
    if log.active.is_empty() {
        page = page.line(tr("journal.none", vec![]));
    }
    for on in &log.active {
        let [x, y, z] = on.near.map(|at| Text::literal(at.to_string()));
        let title = colored(said(&on.quest.title), "gold");
        let count = tr(
            "progress",
            vec![
                goal(&on.quest),
                n(have(on).min(on.quest.amount)),
                n(on.quest.amount),
            ],
        );
        let from = colored(tr("journal.from", vec![said(&on.from), x, y, z]), "gray");
        page = page.line(title).line(count).line(from);
    }
    page.line(tr("journal.count", vec![n(log.total)]))
        .dialog("bye")
}

// What owners see.

pub fn create(host: &dyn Host) -> Compound {
    let mut from = vec![("blank".into(), tr("edit.blank", vec![]))];
    from.extend(READY.iter().map(|who| {
        (
            who.id.clone(),
            tr(&format!("ready.{}.role", who.id), vec![]),
        )
    }));
    Page::new(host, 0, tr("edit.create", vec![]))
        .ask("name", "edit.name", "", 32)
        .choose("from", "edit.start", &from, "blank")
        .line(colored(tr("edit.hint", vec![]), "gray"))
        .button(tr("edit.create", vec![]), "create", 0)
        .dialog("close")
}

pub fn edit(host: &dyn Host, id: u32, npc: &Npc) -> Compound {
    let mut page = Page::new(host, id, tr("edit.title", vec![said(&npc.name)]));
    for what in ["looks", "words", "shop", "quests", "here", "delete"] {
        page = page.button(
            tr(&format!("edit.{what}"), vec![]),
            &format!("edit.{what}"),
            0,
        );
    }
    page.dialog("bye")
}

pub const POSES: [&str; 4] = ["standing", "crouching", "sleeping", "swimming"];

pub fn looks(host: &dyn Host, id: u32, npc: &Npc) -> Compound {
    let poses = POSES.map(|pose| (pose.to_owned(), tr(&format!("pose.{pose}"), vec![])));
    Page::new(host, id, tr("edit.looks", vec![]))
        .line(tr("edit.skin.help", vec![]))
        .ask("name", "edit.name", &npc.name, 64)
        .ask("role", "edit.role", plain(&npc.role), 64)
        .ask("skin", "edit.skin", &npc.skin, 16)
        .choose("pose", "edit.pose", &poses, &npc.pose)
        .slide("size", "edit.size", [20, 300, 5, npc.size])
        .tick("follows", "edit.follow", npc.follows)
        .button(tr("edit.save", vec![]), "save.looks", 0)
        .button(tr("edit.hands", vec![]), "save.hands", 0)
        .dialog("close")
}

pub fn words(host: &dyn Host, id: u32, npc: &Npc) -> Compound {
    Page::new(host, id, tr("edit.words", vec![]))
        .ask_lines("hello", "edit.hello", plain(&npc.hello))
        .ask_lines("topics", "edit.topics", &npc.topics)
        .button(tr("edit.save", vec![]), "save.words", 0)
        .dialog("close")
}

pub fn offers(host: &dyn Host, id: u32, npc: &Npc) -> Compound {
    let mut page = Page::new(host, id, tr("edit.shop", vec![]))
        .line(tr("edit.shop.help", vec![]))
        .button(
            colored(tr("edit.offer.add", vec![]), "green"),
            "offer.add",
            0,
        );
    for (index, offer) in npc.offers.iter().enumerate() {
        let price = tr(
            "price",
            vec![n(offer.price.count()), stack_name(host, &offer.price)],
        );
        page = page.item(&offer.sold, price);
        page = page.button(
            tr("edit.remove", vec![stack_name(host, &offer.sold)]),
            "offer.remove",
            index,
        );
    }
    page.dialog("close")
}

pub fn quests(host: &dyn Host, id: u32, npc: &Npc) -> Compound {
    let mut page = Page::new(host, id, tr("edit.quests", vec![]))
        .line(tr("edit.quest.help", vec![]))
        .button(
            colored(tr("edit.quest.add", vec![]), "green"),
            "quest.new",
            0,
        );
    for (index, quest) in npc.quests.iter().enumerate() {
        page = page
            .line(colored(said(&quest.title), "gold"))
            .line(goal(quest));
        page = page.button(
            tr("edit.remove", vec![said(&quest.title)]),
            "quest.remove",
            index,
        );
    }
    page.dialog("close")
}

pub fn new_quest(host: &dyn Host, id: u32) -> Compound {
    let goals = Goal::ALL.map(|goal| {
        (
            goal.name().to_owned(),
            tr(&format!("edit.goal.{}", goal.name()), vec![]),
        )
    });
    Page::new(host, id, tr("edit.quest.add", vec![]))
        .ask("title", "edit.quest.title", "", 64)
        .ask_lines("story", "edit.quest.story", "")
        .choose("goal", "edit.quest.goal", &goals, "bring")
        .ask("target", "edit.quest.target", "", 64)
        .slide("amount", "edit.quest.amount", [1, 64, 1, 8])
        .slide("xp", "edit.quest.xp", [0, 500, 5, 30])
        .tick("daily", "edit.quest.repeat", false)
        .button(tr("edit.save", vec![]), "quest.add", 0)
        .dialog("close")
}

pub fn delete(host: &dyn Host, id: u32, npc: &Npc) -> Compound {
    Page::new(host, id, tr("edit.title", vec![said(&npc.name)]))
        .line(tr("edit.delete.sure", vec![]))
        .button(colored(tr("edit.delete", vec![]), "red"), "delete", 0)
        .dialog("close")
}
