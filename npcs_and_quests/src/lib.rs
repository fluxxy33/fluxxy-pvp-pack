//! NPCs, Quests & Shops: people who talk, sell and give quests.
//!
//! They are the game's own mannequins, their pages the game's own dialogs and their shops its own
//! chest screens: friends join without the mod. Ten ready-made characters settle in villages by
//! themselves; operators make their own with `/npc`, in the game.
mod data;
mod pages;
mod rules;

use data::{Active, CARRIED, Log, Npc, Offer, Quest, compound, number, string, text_of};
use mod_api::*;
use pages::{POSES, colored, n, said, stack_name, tr};
use rules::{Goal, Ready, Skin};
use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

const ID: &str = "npcs_and_quests";
const MANNEQUIN: &str = "minecraft:mannequin";
const SETTLE: &str = "npcs_and_quests:villages_get_characters";
/// How far an NPC may be spoken to, and a shop used.
const REACH: f64 = 8.0;
/// A shift-click buys up to this many times.
const AT_ONCE: u32 = 8;

static READY: LazyLock<Vec<Ready>> = LazyLock::new(|| {
    rules::ready(include_str!("../data/npcs_and_quests/ready.txt")).expect("checked by the tests")
});
const NAMES: [&str; 32] = [
    "Aldric", "Maren", "Tobin", "Isolde", "Corwin", "Brynn", "Osric", "Liora", "Fenn", "Saskia",
    "Garrick", "Wren", "Emeric", "Tamsin", "Hale", "Odette", "Rufus", "Yselle", "Bram", "Cosima",
    "Leif", "Nadia", "Piers", "Runa", "Silas", "Thea", "Ulric", "Vesna", "Wilmot", "Zora",
    "Anselm", "Junia",
];

struct State {
    ticks: u64,
    /// Open shops: player, window and NPC.
    shops: BTreeMap<u128, (i32, u32)>,
}

static STATE: Mutex<State> = Mutex::new(State {
    ticks: 0,
    shops: BTreeMap::new(),
});

fn lock() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Default)]
struct People;

#[mod_api::horizon_mod]
impl Hooks for People {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let category = "npcs_and_quests:npcs_and_quests";
        let _ = r.game_rule_category(category);
        let _ = r.game_rule_bool(SETTLE, category, true);
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new("quests"));
        for line in ["npc", "npc create", "npc edit", "npc remove"] {
            event.commands.push(Command::op(line, 2));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let words: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        let Some(player) = host.players().acting_player() else {
            return Flow::Continue;
        };
        match words[..] {
            ["quests"] => {
                let page = journal(host, player);
                player.show_dialog(host, &page);
            }
            ["npc" | "npc create"] | ["npc", "create"] => {
                let page = pages::create(&*host);
                player.show_dialog(host, &page);
            }
            ["npc", what @ ("edit" | "remove")] => match nearest(host, player) {
                Some((entity, npc)) => {
                    let page = match what {
                        "edit" => pages::edit(&*host, entity.id(), &npc),
                        _ => pages::delete(&*host, entity.id(), &npc),
                    };
                    player.show_dialog(host, &page);
                }
                None => tell(host, player, tr("nobody", vec![])),
            },
            _ => return Flow::Continue,
        }
        Flow::Cancel
    }

    fn entity_interact(
        &self,
        host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.kind != MANNEQUIN || event.hand != Hand::Main {
            return None;
        }
        let entity = host.entity(u32::try_from(event.entity).ok()?)?;
        let npc = Npc::of(host, entity)?;
        let player = host.players().acting_player()?;
        let edits = owner(&*host, player)
            && player.is_creative(&*host) == Some(true)
            && player.entity().is_crouching(&*host) == Some(true);
        if edits {
            let page = pages::edit(&*host, entity.id(), &npc);
            player.show_dialog(host, &page);
        } else {
            greet(host, player, entity, &npc);
        }
        Some(InteractionResult::Success)
    }

    fn custom_click_action(
        &self,
        host: &mut dyn ServerHost,
        event: &mut CustomClickActionEvent<'_>,
    ) -> Flow {
        if event.id != "npcs_and_quests:do" {
            return Flow::Continue;
        }
        if let (Some(player), Some(Tag::Compound(told))) =
            (host.player(event.player), event.payload)
        {
            pressed(host, player, told);
        }
        Flow::Cancel
    }

    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        let shop = lock().shops.get(&event.uuid).copied();
        let Some((_, npc)) = shop.filter(|(window, _)| *window == event.window) else {
            return;
        };
        // 0 is a click and 1 one with shift; the others (a drag, a drop) buy nothing.
        let times = match event.mode {
            0 => 1,
            1 => AT_ONCE,
            _ => return,
        };
        let offer = usize::try_from(event.slot).ok();
        if let (Some(player), Some(offer), Some(entity)) =
            (host.player(event.uuid), offer, host.entity(npc))
            && let Some(npc) = Npc::of(host, entity).filter(|_| near(&*host, player, entity))
            && let Some(offer) = npc.offers.get(offer)
        {
            buy(host, player, offer, times);
            let _ = host.menu_set_items(event.uuid, event.window, shelf(&*host, &npc));
        }
    }

    fn living_death(&self, host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow {
        let by = u32::try_from(event.source.causing)
            .ok()
            .filter(|id| *id != 0 && *id != event.entity);
        if let Some(player) = by
            .and_then(|id| host.entity(id))
            .and_then(|entity| host.living(entity)?.player(host))
        {
            advance(host, player, |on| {
                on.goal == Goal::Hunt && on.target == event.kind
            });
        }
        Flow::Continue
    }

    fn player_destroyed_block(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerDestroyedBlockEvent,
    ) {
        if let Some(player) = host.players().acting_player() {
            let broken = event.state.block().id(&*host);
            advance(host, player, |on| {
                on.goal == Goal::Mine && rules::mines(&on.target, &broken)
            });
        }
    }

    /// They can't be hurt, but for a creative player's hand: not that either.
    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        let id = u32::try_from(event.entity)
            .ok()
            .filter(|_| event.kind == MANNEQUIN);
        let npc = id
            .and_then(|id| host.entity(id))
            .is_some_and(|entity| ours(&*host, entity));
        if npc { Flow::Cancel } else { Flow::Continue }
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
        let ticks = {
            let mut state = lock();
            state.ticks += 1;
            state.ticks
        };
        if ticks % 4 != 0 {
            return;
        }
        for player in host.players().server_players() {
            if ticks % 4 == 0 {
                watch(host, player, ticks % 40 == 0);
            }
            if ticks % 20 == 0 {
                let at = player.entity().position(&*host).unwrap_or_default();
                advance(host, player, |on| {
                    on.goal == Goal::Visit && rules::reached(&on.target, at)
                });
            }
            if ticks % 600 == 0 {
                settle(host, player);
            }
        }
    }

    fn player_logged_out(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        lock().shops.remove(&event.player);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        lock().shops.clear();
    }
}

fn owner(host: &dyn Host, player: PlayerRef) -> bool {
    player
        .permission_level(host)
        .is_some_and(|level| level >= 2)
}

fn near(host: &dyn Host, player: PlayerRef, entity: EntityRef) -> bool {
    let at = player
        .entity()
        .position(host)
        .filter(|_| player.level(host) == entity.level(host));
    at.and_then(|at| entity.distance_to_sqr(host, at))
        .is_some_and(|far| far <= REACH * REACH)
}

fn tell(host: &mut dyn ServerHost, player: PlayerRef, line: Text) {
    let _ = player.action_bar(host, line);
}

fn sound(host: &mut dyn ServerHost, player: PlayerRef, name: &str, pitch: f32) {
    if let (Some(at), Some(level)) = (player.entity().position(&*host), player.level(&*host)) {
        level.play_sound(host, name, at, SoundSource::Neutral, 0.7, pitch);
    }
}

fn day(host: &dyn Host, player: PlayerRef) -> u32 {
    let time = player
        .level(host)
        .and_then(|level| level.game_time(host))
        .unwrap_or(0);
    u32::try_from(time / 24_000).unwrap_or(0)
}

/// Is it one of this mod's?
fn ours(host: &dyn Host, entity: EntityRef) -> bool {
    entity
        .tags(host)
        .is_some_and(|tags| tags.iter().any(|tag| tag == ID))
}

/// The NPCs within `reach` of `at`.
fn people(host: &dyn Host, level: LevelRef, at: [f64; 3], reach: f64) -> Vec<EntityRef> {
    let (min, max) = (at.map(|v| v - reach), at.map(|v| v + reach));
    let mut all = level.entities_in(host, min, max).unwrap_or_default();
    all.retain(|entity| ours(host, *entity));
    all
}

fn nearest(host: &mut dyn ServerHost, player: PlayerRef) -> Option<(EntityRef, Npc)> {
    let at = player.entity().position(&*host)?;
    let all = people(&*host, player.level(&*host)?, at, REACH);
    let far = |entity: &EntityRef| entity.distance_to_sqr(&*host, at).unwrap_or(f64::MAX);
    let one = all.into_iter().min_by(|a, b| far(a).total_cmp(&far(b)))?;
    Some((one, Npc::of(host, one)?))
}

/// How many items `id` the player has.
fn has(host: &dyn Host, player: PlayerRef, id: &str) -> u32 {
    let slots = player.inventory_slots(host).unwrap_or_default();
    slots
        .iter()
        .filter(|(_, stack)| stack.item().id(host) == id)
        .map(|(_, stack)| stack.count())
        .sum()
}

/// Takes `price` items that `fit` from the player. Nothing when there aren't enough.
fn take(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    price: u32,
    fit: impl Fn(&dyn Host, &ItemStack) -> bool,
) -> bool {
    let mut slots = player.inventory_slots(&*host).unwrap_or_default();
    slots.retain(|(_, stack)| fit(&*host, stack));
    let counts: Vec<u32> = slots.iter().map(|(_, stack)| stack.count()).collect();
    let Some(taken) = rules::pay(&counts, price) else {
        return false;
    };
    for ((slot, stack), taken) in slots.into_iter().zip(taken) {
        if taken > 0
            && player
                .set_inventory_slot(host, slot, stack.shrink(taken))
                .is_err()
        {
            return false;
        }
    }
    true
}

/// How far the player is in a quest: what they carry, or what they did.
fn have(host: &dyn Host, player: PlayerRef, on: &Active) -> u32 {
    if on.quest.goal == Goal::Bring {
        has(host, player, &on.quest.target)
    } else {
        on.count
    }
}

fn journal(host: &mut dyn ServerHost, player: PlayerRef) -> Compound {
    let log = Log::of(host, player);
    pages::journal(&*host, &log, |on| have(&*host, player, on))
}

/// One more for the quests that `fits`.
fn advance(host: &mut dyn ServerHost, player: PlayerRef, fits: impl Fn(&Quest) -> bool) {
    let mut log = Log::of(host, player);
    let mut line = None;
    for on in log
        .active
        .iter_mut()
        .filter(|on| fits(&on.quest) && on.count < on.quest.amount)
    {
        on.count += 1;
        let title = said(&on.quest.title);
        let done = on.count >= on.quest.amount;
        line = Some(if done {
            (tr("ready_line", vec![title, said(&on.from)]), true)
        } else {
            (
                tr("progress", vec![title, n(on.count), n(on.quest.amount)]),
                false,
            )
        });
    }
    if let Some((line, done)) = line {
        log.save(host, player);
        tell(host, player, line);
        if done {
            sound(host, player, "minecraft:entity.player.levelup", 1.4);
        }
    }
}

fn greet(host: &mut dyn ServerHost, player: PlayerRef, entity: EntityRef, npc: &Npc) {
    // Meeting them may be what another one asked for.
    advance(host, player, |on| {
        on.goal == Goal::Talk && on.target.eq_ignore_ascii_case(&npc.name)
    });
    sound(host, player, "minecraft:entity.villager.ambient", 1.1);
    let only_sells = npc.hello.is_empty() && npc.quests.is_empty() && !npc.offers.is_empty();
    if only_sells {
        open_shop(host, player, entity, npc);
    } else {
        let log = Log::of(host, player);
        let page = pages::talk(&*host, entity.id(), npc, &log, day(&*host, player));
        player.show_dialog(host, &page);
    }
}

/// The offers as the shop shows them, their price under their name.
fn shelf(host: &dyn Host, npc: &Npc) -> Vec<Option<ItemStack>> {
    let shown = |offer: &Offer| {
        let mut stack = offer.sold.clone();
        let mut lore = stack.lore(host);
        let price = tr(
            "price",
            vec![n(offer.price.count()), stack_name(host, &offer.price)],
        );
        lore.push(colored(price, "green"));
        lore.push(tr("click_buys", vec![]));
        let lore = lore
            .iter()
            .filter_map(|line| host.text_to_nbt(line).ok())
            .collect();
        let patch = compound([("minecraft:lore", Tag::List(lore))]);
        let _ = stack.apply_components(&patch);
        stack
    };
    npc.offers.iter().map(|offer| Some(shown(offer))).collect()
}

fn open_shop(host: &mut dyn ServerHost, player: PlayerRef, entity: EntityRef, npc: &Npc) {
    let Some(uuid) = player.entity().known_uuid(&*host) else {
        return;
    };
    if npc.offers.is_empty() {
        return tell(host, player, tr("sold_out", vec![]));
    }
    let rows = u8::try_from(npc.offers.len().div_ceil(9))
        .unwrap_or(6)
        .min(6);
    let items = shelf(&*host, npc);
    if let Ok(Some(window)) =
        host.open_menu(uuid, rows, said(&npc.name), items, MenuReplace::CloseFirst)
    {
        lock().shops.insert(uuid, (window, entity.id()));
    }
}

fn buy(host: &mut dyn ServerHost, player: PlayerRef, offer: &Offer, times: u32) {
    let mut bought = 0;
    while bought < times
        && take(host, player, offer.price.count(), |_, stack| {
            stack.is_stackable_with(&offer.price)
                || stack.same_item(&offer.price) && stack.same_components(&offer.price)
        })
    {
        if player.give_stack(host, offer.sold.clone()).is_err() {
            break;
        }
        bought += 1;
    }
    if bought > 0 {
        sound(host, player, "minecraft:entity.experience_orb.pickup", 1.2);
    } else {
        sound(host, player, "minecraft:entity.villager.no", 1.0);
        let line = tr(
            "too_poor",
            vec![n(offer.price.count()), stack_name(&*host, &offer.price)],
        );
        tell(host, player, line);
    }
}

/// A dialog's button. What it tells comes from the client: each thing is checked again here.
fn pressed(host: &mut dyn ServerHost, player: PlayerRef, told: &Compound) {
    let what = text_of(told, "do");
    if what == "create" {
        if owner(&*host, player) {
            create(host, player, told);
        }
        return;
    }
    let index = number(told, "index") as usize;
    let Some(entity) = host
        .entity(number(told, "npc"))
        .filter(|entity| near(&*host, player, *entity))
    else {
        return;
    };
    let Some(npc) = Npc::of(host, entity) else {
        return;
    };
    let id = entity.id();
    let page = match what.as_str() {
        "talk" => {
            let log = Log::of(host, player);
            Some(pages::talk(&*host, id, &npc, &log, day(&*host, player)))
        }
        "topic" => pages::answer(&*host, id, &npc, index),
        "shop" => {
            open_shop(host, player, entity, &npc);
            None
        }
        "quest" | "accept" | "abandon" | "finish" => about_quest(host, player, entity, &npc, &what),
        _ if owner(&*host, player) => change(host, player, entity, npc, &what, index, told),
        _ => None,
    };
    if let Some(page) = page {
        player.show_dialog(host, &page);
    }
}

fn about_quest(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    entity: EntityRef,
    npc: &Npc,
    what: &str,
) -> Option<Compound> {
    let mut log = Log::of(host, player);
    let today = day(&*host, player);
    let quest = log.next(npc, today)?.clone();
    match (what, log.on(&quest.id)) {
        ("quest", on) => {
            let far = on.map(|on| have(&*host, player, on));
            return Some(pages::quest(&*host, entity.id(), npc, &quest, far));
        }
        ("accept", None) => {
            if log.active.len() >= CARRIED {
                tell(host, player, tr("full", vec![]));
                return None;
            }
            let near = entity.position(&*host)?.map(|at| at.floor() as i32);
            let line = tr("taken", vec![said(&quest.title)]);
            log.active.push(Active {
                quest,
                from: npc.name.clone(),
                near,
                count: 0,
            });
            log.save(host, player);
            tell(host, player, line);
            sound(host, player, "minecraft:item.book.page_turn", 1.0);
        }
        ("abandon", Some(_)) => {
            log.active.retain(|on| on.quest.id != quest.id);
            log.save(host, player);
        }
        ("finish", Some(on)) if have(&*host, player, on) >= on.quest.amount => {
            // The quest as it was taken: its owner may have changed it since.
            let quest = on.quest.clone();
            let brings = quest.goal == Goal::Bring;
            if brings
                && !take(host, player, quest.amount, |host, stack| {
                    stack.item().id(host) == quest.target
                })
            {
                return None;
            }
            log.active.retain(|on| on.quest.id != quest.id);
            log.done.insert(
                quest.id.as_str().into(),
                Tag::Int(i32::try_from(today).unwrap_or(0)),
            );
            log.total += 1;
            log.save(host, player);
            if let Some(reward) = quest.reward.clone() {
                let _ = player.give_stack(host, reward);
            }
            player.give_experience_points(host, quest.xp);
            tell(host, player, tr("done", vec![said(&quest.title)]));
            sound(host, player, "minecraft:ui.toast.challenge_complete", 1.2);
        }
        _ => {}
    }
    None
}

/// Hands the player holds things in.
fn held(host: &dyn Host, player: PlayerRef, hand: Hand) -> Option<ItemStack> {
    host.living(player.entity())?.hand_item(host, hand)
}

/// An owner's change to `npc`, and the page to go on with.
fn change(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    entity: EntityRef,
    mut npc: Npc,
    what: &str,
    index: usize,
    told: &Compound,
) -> Option<Compound> {
    let id = entity.id();
    let short = |key: &str, most: usize| {
        text_of(told, key)
            .trim()
            .chars()
            .take(most)
            .collect::<String>()
    };
    match what {
        "edit.looks" => return Some(pages::looks(&*host, id, &npc)),
        "edit.words" => return Some(pages::words(&*host, id, &npc)),
        "edit.shop" => return Some(pages::offers(&*host, id, &npc)),
        "edit.quests" => return Some(pages::quests(&*host, id, &npc)),
        "edit.delete" => return Some(pages::delete(&*host, id, &npc)),
        "quest.new" => return Some(pages::new_quest(&*host, id)),
        "delete" => {
            entity.discard(host);
            return None;
        }
        "edit.here" => {
            let at = player.entity().position(&*host)?;
            let yaw = player.entity().rotation(&*host)?[0];
            npc.yaw = yaw as i32;
            entity.teleport_to(host, at, Some([yaw, 0.0]));
        }
        "save.looks" => {
            let name = short("name", 64);
            if !name.is_empty() {
                npc.name = name;
            }
            (npc.role, npc.skin) = (kept(npc.role, short("role", 64)), short("skin", 16));
            npc.pose = short("pose", 16);
            npc.size = number(told, "size").clamp(20, 300);
            npc.follows = ticked(told, "follows");
        }
        "save.hands" => {
            let hands = [Hand::Main, Hand::Off].map(|hand| held(&*host, player, hand));
            let living = host.living(entity)?;
            for (slot, stack) in [EquipmentSlot::MainHand, EquipmentSlot::OffHand]
                .into_iter()
                .zip(hands)
            {
                let _ = living.set_equipment(host, slot, stack);
            }
            return None;
        }
        "save.words" => {
            (npc.hello, npc.topics) = (kept(npc.hello, short("hello", 1200)), short("topics", 1200))
        }
        "offer.add" => {
            let Some(sold) = held(&*host, player, Hand::Main) else {
                tell(host, player, tr("edit.empty_hand", vec![]));
                return None;
            };
            let Some(price) = held(&*host, player, Hand::Off) else {
                tell(host, player, tr("edit.no_price", vec![]));
                return None;
            };
            if npc.offers.len() < 54 {
                npc.offers.push(Offer { sold, price });
            }
        }
        "offer.remove" if index < npc.offers.len() => drop(npc.offers.remove(index)),
        "quest.remove" if index < npc.quests.len() => drop(npc.quests.remove(index)),
        "quest.add" => {
            let goal = Goal::named(&short("goal", 16))?;
            let typed = short("target", 64);
            let target = match goal {
                Goal::Visit => rules::place(&typed).map(|_| typed.clone()),
                Goal::Talk => Some(typed.clone()).filter(|name| !name.is_empty()),
                Goal::Bring => rules::id(&typed).filter(|id| item(&*host, id, 1).is_some()),
                Goal::Hunt | Goal::Mine => rules::id(&typed),
            };
            let Some(target) = target else {
                tell(host, player, tr("edit.wrong", vec![Text::literal(typed)]));
                return Some(pages::new_quest(&*host, id));
            };
            let once = matches!(goal, Goal::Visit | Goal::Talk);
            let title = Some(short("title", 64)).filter(|title| !title.is_empty());
            npc.quests.push(Quest {
                id: fresh(host),
                title: title.unwrap_or_else(|| typed.clone()),
                story: short("story", 1200),
                goal,
                target,
                amount: if once {
                    1
                } else {
                    number(told, "amount").clamp(1, rules::MOST)
                },
                reward: held(&*host, player, Hand::Main),
                xp: number(told, "xp").min(5000),
                daily: ticked(told, "daily"),
            });
        }
        _ => return None,
    }
    npc.save(host, entity);
    dress(host, entity, &npc);
    tell(host, player, tr("edit.saved", vec![]));
    Some(match what {
        w if w.starts_with("offer") => pages::offers(&*host, id, &npc),
        w if w.starts_with("quest") => pages::quests(&*host, id, &npc),
        _ => pages::edit(&*host, id, &npc),
    })
}

/// What a field sent, or the mod's own text when it was left as it was: that one is translated.
fn kept(was: String, sent: String) -> String {
    if pages::plain(&was) == sent {
        was
    } else {
        sent
    }
}

/// A box of a dialog, ticked: it is sent as a word or a number.
fn ticked(told: &Compound, key: &str) -> bool {
    text_of(told, key) == "true" || number(told, key) > 0
}

fn item(host: &dyn Host, id: &str, count: u32) -> Option<ItemStack> {
    ItemStack::new(host.item_key(&Identifier::parse(id).ok()?)?, count)
}

/// A number below `most`, by the world's dice.
fn dice(host: &mut dyn ServerHost, most: usize) -> usize {
    let level = host.level("minecraft:overworld");
    let rolled = level.and_then(|level| {
        level.with_random(host, |random| (random.next_double() * most as f64) as usize)
    });
    rolled.unwrap_or(0).min(most.saturating_sub(1))
}

/// A new quest's own id.
fn fresh(host: &mut dyn ServerHost) -> String {
    format!("{:x}-{:x}", dice(host, 1 << 30), dice(host, 1 << 30))
}

/// Its look, as the game keeps it on a mannequin.
fn dress(host: &mut dyn ServerHost, entity: EntityRef, npc: &Npc) {
    let profile = match rules::skin(&npc.skin) {
        Skin::Known(skin) => {
            let slim = ["alex", "efe", "makena", "noor"].contains(&skin);
            let model = if slim { "slim" } else { "wide" };
            let texture = format!("minecraft:entity/player/{model}/{skin}");
            compound([("texture", string(&texture)), ("model", string(model))])
        }
        Skin::Player(name) => compound([("name", string(name))]),
    };
    let pose = if POSES.contains(&npc.pose.as_str()) {
        npc.pose.as_str()
    } else {
        "standing"
    };
    let mut role = said(&npc.role);
    if !npc.quests.is_empty() {
        role = colored(Text::literal("! ").append(role), "gold");
    }
    let mut look = compound([
        ("profile", Tag::Compound(profile)),
        ("pose", string(pose)),
        ("immovable", Tag::Byte(1)),
        ("Invulnerable", Tag::Byte(1)),
        ("CustomNameVisible", Tag::Byte(1)),
    ]);
    if npc.role.is_empty() {
        look.insert("hide_description".into(), Tag::Byte(1));
    } else if let Ok(role) = host.text_to_nbt(&role) {
        look.insert("description".into(), role);
        look.insert("hide_description".into(), Tag::Byte(0));
    }
    entity.merge_nbt(host, look);
    let _ = entity.set_custom_name(host, Some(said(&npc.name)));
    if let Some(living) = host.living(entity) {
        living.set_attribute_base(host, "minecraft:scale", f64::from(npc.size) / 100.0);
    }
}

/// Puts a new one in the world.
fn place(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    yaw: f32,
    npc: &Npc,
    holds: Option<ItemStack>,
) -> Option<EntityRef> {
    let id = host.summon(level.dimension_id(), MANNEQUIN, at, Compound::new())?;
    let entity = host.entity(id)?;
    entity.set_rotation(host, yaw, 0.0);
    npc.save(host, entity);
    dress(host, entity, npc);
    if let Some(living) = host.living(entity) {
        let _ = living.set_equipment(host, EquipmentSlot::MainHand, holds);
    }
    Some(entity)
}

/// One of the ready-made, under `name`.
fn ready_made(
    host: &mut dyn ServerHost,
    who: &Ready,
    name: String,
    yaw: f32,
) -> (Npc, Option<ItemStack>) {
    let offer = |host: &dyn Host, [sold, price]: &[(String, u32); 2]| {
        Some(Offer {
            sold: item(host, &sold.0, sold.1)?,
            price: item(host, &price.0, price.1)?,
        })
    };
    let offers = who
        .offers
        .iter()
        .filter_map(|sides| offer(&*host, sides))
        .collect();
    let quests = who.quests.iter().map(|quest| Quest {
        id: fresh(host),
        title: format!("@quest.{}.title", quest.key),
        story: format!("@quest.{}.story", quest.key),
        goal: quest.goal,
        target: quest.target.clone(),
        amount: quest.amount,
        reward: item(&*host, &quest.reward.0, quest.reward.1),
        xp: quest.xp,
        daily: false,
    });
    let npc = Npc {
        name,
        role: format!("@ready.{}.role", who.id),
        skin: who.skin.clone(),
        pose: "standing".into(),
        hello: format!("@ready.{}.hello", who.id),
        topics: String::new(),
        size: 100,
        follows: true,
        yaw: yaw as i32,
        offers,
        quests: quests.collect(),
    };
    (npc, item(&*host, &who.held, 1))
}

fn create(host: &mut dyn ServerHost, player: PlayerRef, told: &Compound) {
    let me = player.entity();
    let (Some(at), Some([yaw, _]), Some(level)) = (
        me.position(&*host),
        me.rotation(&*host),
        player.level(&*host),
    ) else {
        return;
    };
    let mut name: String = text_of(told, "name").trim().chars().take(64).collect();
    if name.is_empty() {
        name = NAMES[dice(host, NAMES.len())].into();
    }
    // It faces who made it.
    let yaw = yaw + 180.0;
    let from = text_of(told, "from");
    let (npc, holds) = match READY.iter().find(|who| who.id == from) {
        Some(who) => ready_made(host, who, name, yaw),
        None => {
            let npc = Npc {
                name,
                role: String::new(),
                skin: "steve".into(),
                pose: "standing".into(),
                hello: "...".into(),
                topics: String::new(),
                size: 100,
                follows: true,
                yaw: yaw as i32,
                offers: Vec::new(),
                quests: Vec::new(),
            };
            (npc, None)
        }
    };
    if let Some(entity) = place(host, level, at, yaw, &npc, holds) {
        let page = pages::edit(&*host, entity.id(), &npc);
        player.show_dialog(host, &page);
    }
}

/// The NPCs near a player look at them, and those with a quest for them glitter to them alone.
fn watch(host: &mut dyn ServerHost, player: PlayerRef, glitter: bool) {
    let (Some(eye), Some(level)) = (player.entity().eye_position(&*host), player.level(&*host))
    else {
        return;
    };
    for entity in people(&*host, level, eye, 16.0) {
        let (Some(npc), Some(at)) = (Npc::of(host, entity), entity.eye_position(&*host)) else {
            continue;
        };
        if npc.follows && npc.pose == "standing" || npc.pose == "crouching" {
            let far = rules::reach(at, eye);
            let [yaw, pitch] = if far <= REACH {
                rules::look(at, eye)
            } else {
                [npc.yaw as f32, 0.0]
            };
            entity.set_rotation(host, yaw, pitch);
            entity.set_head_yaw(host, yaw);
        }
        if !glitter {
            continue;
        }
        let log = Log::of(host, player);
        let waits = log.next(&npc, day(&*host, player)).is_some_and(|quest| {
            log.on(&quest.id)
                .is_none_or(|on| have(&*host, player, on) >= on.quest.amount)
        });
        if waits {
            let name = player.name(&*host).unwrap_or_default();
            let [x, y, z] = at;
            let y = y + 0.9 * f64::from(npc.size) / 100.0;
            let line =
                format!("particle minecraft:wax_on {x} {y} {z} 0.15 0.15 0.15 0 5 normal {name}");
            host.commands().run_command(&line);
        }
    }
}

/// Now and then someone moves into the village a player is in.
fn settle(host: &mut dyn ServerHost, player: PlayerRef) {
    if matches!(host.game_rule(SETTLE), Ok(GameRuleValue::Bool(false))) {
        return;
    }
    let (Some(at), Some(level)) = (player.entity().position(&*host), player.level(&*host)) else {
        return;
    };
    let (min, max) = (at.map(|v| v - 48.0), at.map(|v| v + 48.0));
    let mut homes = level.entities_in(&*host, min, max).unwrap_or_default();
    homes.retain(|entity| {
        entity
            .kind(&*host)
            .is_some_and(|kind| kind.id(&*host) == "minecraft:villager")
    });
    let here = people(&*host, level, at, 96.0);
    // A village has two villagers at least, and one character for each three of them, up to four.
    if homes.len() < 2 || here.len() >= homes.len().div_ceil(3).min(4) || dice(host, 2) != 0 {
        return;
    }
    let roles: Vec<String> = here
        .iter()
        .filter_map(|npc| Some(Npc::of(host, *npc)?.role))
        .collect();
    let free: Vec<&Ready> = READY
        .iter()
        .filter(|who| !roles.contains(&format!("@ready.{}.role", who.id)))
        .collect();
    let home = homes[dice(host, homes.len())];
    let Some(place_at) = home
        .position(&*host)
        .filter(|_| home.on_ground(&*host) == Some(true))
    else {
        return;
    };
    let who = free[dice(host, free.len())];
    let name = NAMES[dice(host, NAMES.len())];
    let yaw = home.rotation(&*host).map_or(0.0, |[yaw, _]| yaw);
    let (npc, holds) = ready_made(host, who, name.into(), yaw);
    if place(host, level, place_at, yaw, &npc, holds).is_some() {
        let line = tr("settled", vec![said(&npc.name), said(&npc.role)]);
        tell(host, player, line);
    }
}
