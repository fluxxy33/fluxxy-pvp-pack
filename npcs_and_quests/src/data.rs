//! NPCs, their quests and what players did of them, as saved with the world.
use crate::ID;
use crate::rules::Goal;
use mod_api::*;

/// An NPC's own things, on its entity.
pub static NPC: AttachmentType<Compound> = attachment("npc");
/// The quests a player has and had.
pub static PLAYER: AttachmentType<Compound> = attachment("player");

const fn attachment(name: &'static str) -> AttachmentType<Compound> {
    AttachmentType {
        namespace: ID,
        name,
        default: Compound::new,
        codec: Some(AttachmentCodec {
            encode: |data| Ok(data.clone()),
            decode: |data| Ok(data.clone()),
        }),
        copy_on_death: true,
        sync: false,
    }
}

pub fn string(text: &str) -> Tag {
    Tag::String(text.into())
}
pub fn int(number: u32) -> Tag {
    Tag::Int(i32::try_from(number).unwrap_or(i32::MAX))
}
pub fn compound(entries: impl IntoIterator<Item = (&'static str, Tag)>) -> Compound {
    entries
        .into_iter()
        .map(|(key, tag)| (key.into(), tag))
        .collect()
}
fn compound_field<'a>(data: &'a Compound, key: &str) -> Option<&'a Tag> {
    data.get(&key.into())
}
pub fn text_of(data: &Compound, key: &str) -> String {
    match compound_field(data, key) {
        Some(Tag::String(text)) => text.to_string().unwrap_or_default(),
        _ => String::new(),
    }
}
/// A number, whatever its kind; what a dialog's slider sends is a float.
pub fn number(data: &Compound, key: &str) -> u32 {
    let real = match compound_field(data, key) {
        Some(Tag::Int(n)) => f64::from(*n),
        Some(Tag::Byte(n)) => f64::from(*n),
        Some(Tag::Short(n)) => f64::from(*n),
        Some(Tag::Long(n)) => *n as f64,
        Some(Tag::Float(bits)) => f64::from(f32::from_bits(*bits)),
        Some(Tag::Double(bits)) => f64::from_bits(*bits),
        _ => 0.0,
    };
    real.clamp(0.0, 1.0e9) as u32
}
pub fn list<'a>(data: &'a Compound, key: &str) -> impl Iterator<Item = &'a Compound> {
    let list = match compound_field(data, key) {
        Some(Tag::List(list)) => list.as_slice(),
        _ => &[],
    };
    list.iter().filter_map(|tag| match tag {
        Tag::Compound(data) => Some(data),
        _ => None,
    })
}
pub fn inner(data: &Compound, key: &str) -> Compound {
    match compound_field(data, key) {
        Some(Tag::Compound(data)) => data.clone(),
        _ => Compound::new(),
    }
}
fn stack(host: &dyn Host, data: &Compound, key: &str) -> Option<ItemStack> {
    ItemStack::from_saved_nbt(host, &inner(data, key))
}
fn saved(host: &dyn Host, stack: &ItemStack) -> Tag {
    Tag::Compound(stack.to_saved_nbt(host).unwrap_or_default())
}

#[derive(Clone)]
pub struct Offer {
    pub sold: ItemStack,
    pub price: ItemStack,
}

#[derive(Clone)]
pub struct Quest {
    pub id: String,
    pub title: String,
    pub story: String,
    pub goal: Goal,
    pub target: String,
    pub amount: u32,
    pub reward: Option<ItemStack>,
    pub xp: u32,
    pub daily: bool,
}

impl Quest {
    pub fn save(&self, host: &dyn Host) -> Compound {
        let mut data = compound([
            ("id", string(&self.id)),
            ("title", string(&self.title)),
            ("story", string(&self.story)),
            ("goal", string(self.goal.name())),
            ("target", string(&self.target)),
            ("amount", int(self.amount)),
            ("xp", int(self.xp)),
            ("daily", int(self.daily.into())),
        ]);
        if let Some(reward) = &self.reward {
            data.insert("reward".into(), saved(host, reward));
        }
        data
    }
    pub fn load(host: &dyn Host, data: &Compound) -> Option<Self> {
        Some(Self {
            id: text_of(data, "id"),
            title: text_of(data, "title"),
            story: text_of(data, "story"),
            goal: Goal::named(&text_of(data, "goal"))?,
            target: text_of(data, "target"),
            amount: number(data, "amount").max(1),
            reward: stack(host, data, "reward"),
            xp: number(data, "xp"),
            daily: number(data, "daily") > 0,
        })
    }
}

/// A text of an NPC is what its owner typed, or `@key`: one of the mod's own, in the reader's language.
#[derive(Clone)]
pub struct Npc {
    pub name: String,
    pub role: String,
    pub skin: String,
    pub pose: String,
    pub hello: String,
    pub topics: String,
    pub size: u32,
    pub follows: bool,
    /// Where it looks when no one is near.
    pub yaw: i32,
    pub offers: Vec<Offer>,
    pub quests: Vec<Quest>,
}

impl Npc {
    pub fn save(&self, host: &mut dyn ServerHost, entity: EntityRef) {
        let offers = self.offers.iter().map(|offer| {
            let sides = [
                ("sold", saved(&*host, &offer.sold)),
                ("price", saved(&*host, &offer.price)),
            ];
            Tag::Compound(compound(sides))
        });
        let offers = offers.collect();
        let quests = self
            .quests
            .iter()
            .map(|quest| Tag::Compound(quest.save(&*host)))
            .collect();
        let data = compound([
            ("name", string(&self.name)),
            ("role", string(&self.role)),
            ("skin", string(&self.skin)),
            ("pose", string(&self.pose)),
            ("hello", string(&self.hello)),
            ("topics", string(&self.topics)),
            ("size", int(self.size)),
            ("follows", int(self.follows.into())),
            ("yaw", Tag::Int(self.yaw)),
            ("offers", Tag::List(offers)),
            ("quests", Tag::List(quests)),
        ]);
        entity.add_tag(host, ID);
        let _ = NPC.set(host, Holder::Entity(entity.id()), data);
    }

    /// The NPC `entity` is; None for anyone else.
    pub fn of(host: &mut dyn ServerHost, entity: EntityRef) -> Option<Self> {
        let data = NPC.get_existing(host, Holder::Entity(entity.id())).ok()??;
        let host = &*host;
        let offers = list(&data, "offers").filter_map(|offer| {
            Some(Offer {
                sold: stack(host, offer, "sold")?,
                price: stack(host, offer, "price")?,
            })
        });
        let yaw = match compound_field(&data, "yaw") {
            Some(Tag::Int(yaw)) => *yaw,
            _ => 0,
        };
        Some(Self {
            name: text_of(&data, "name"),
            role: text_of(&data, "role"),
            skin: text_of(&data, "skin"),
            pose: text_of(&data, "pose"),
            hello: text_of(&data, "hello"),
            topics: text_of(&data, "topics"),
            size: number(&data, "size"),
            follows: number(&data, "follows") > 0,
            yaw,
            offers: offers.collect(),
            quests: list(&data, "quests")
                .filter_map(|quest| Quest::load(host, quest))
                .collect(),
        })
    }
}

/// A quest a player is on.
pub struct Active {
    pub quest: Quest,
    pub from: String,
    pub near: [i32; 3],
    pub count: u32,
}

/// What a player did.
#[derive(Default)]
pub struct Log {
    pub active: Vec<Active>,
    /// Quests done, with the day of the last time.
    pub done: Compound,
    pub total: u32,
}

/// Quests one player may be on together.
pub const CARRIED: usize = 12;

impl Log {
    pub fn of(host: &mut dyn ServerHost, player: PlayerRef) -> Self {
        let holder = player.entity().known_uuid(&*host).map(Holder::Player);
        let data = holder.and_then(|holder| PLAYER.get_existing(host, holder).ok()?);
        let (data, host) = (data.unwrap_or_default(), &*host);
        let active = list(&data, "active").filter_map(|on| {
            let near = match compound_field(on, "near") {
                Some(Tag::IntArray(at)) => <[i32; 3]>::try_from(at.as_slice()).unwrap_or_default(),
                _ => [0; 3],
            };
            Some(Active {
                quest: Quest::load(host, on)?,
                from: text_of(on, "from"),
                near,
                count: number(on, "count"),
            })
        });
        Self {
            active: active.collect(),
            done: inner(&data, "done"),
            total: number(&data, "total"),
        }
    }

    pub fn save(&self, host: &mut dyn ServerHost, player: PlayerRef) {
        let active = self.active.iter().map(|on| {
            let mut data = on.quest.save(&*host);
            data.extend(compound([
                ("from", string(&on.from)),
                ("near", Tag::IntArray(on.near.to_vec())),
                ("count", int(on.count)),
            ]));
            Tag::Compound(data)
        });
        let data = compound([
            ("active", Tag::List(active.collect())),
            ("done", Tag::Compound(self.done.clone())),
            ("total", int(self.total)),
        ]);
        if let Some(uuid) = player.entity().known_uuid(&*host) {
            let _ = PLAYER.set(host, Holder::Player(uuid), data);
        }
    }

    /// May the quest be taken on that day?
    pub fn open(&self, quest: &Quest, day: u32) -> bool {
        match compound_field(&self.done, &quest.id) {
            Some(Tag::Int(last)) => {
                quest.daily && u32::try_from(*last).is_ok_and(|last| last != day)
            }
            _ => true,
        }
    }

    /// The first of an NPC's quests this player still has to do.
    pub fn next<'a>(&self, npc: &'a Npc, day: u32) -> Option<&'a Quest> {
        npc.quests.iter().find(|quest| self.open(quest, day))
    }

    pub fn on(&self, id: &str) -> Option<&Active> {
        self.active.iter().find(|on| on.quest.id == id)
    }
}
