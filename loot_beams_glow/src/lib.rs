//! Rarity Loot Beams: a beam of light over the dropped items worth picking up, in their rarity's
//! colour, with their name when you are near.
//!
//! It only draws, from the items the server already shows this window, and never through walls.
mod rules;

use mod_api::text::TextContent;
use mod_api::*;
use rules::{Wanted, Worth};
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

const ID: &str = "loot_beams_glow";
const DISCORD: &str = "https://discord.com/invite/K5HhUzF38W";
/// Blocks around the camera in which items glow.
const RANGE: f64 = 48.0;
/// Blocks within which names show.
const NAMES: f64 = 10.0;
/// Blocks within which a drop chimes: one farther away may only have come into view.
const HEARD: f64 = 16.0;
/// The nearest items get the beams and the names: every mod shares 4,096 quads a frame.
const MOST_BEAMS: usize = 200;
const MOST_NAMES: usize = 12;
/// Ticks a beam takes to grow.
const GROWS: f64 = 8.0;
/// Ticks between two looks at an item's stack, which a merge changes.
const LOOK_AGAIN: u64 = 20;
/// Ticks after joining a world when nothing chimes: its items are only just arriving.
const SETTLES: u64 = 60;

/// What an item looks like, from its stack.
#[derive(Clone, PartialEq, Debug)]
struct Look {
    worth: Worth,
    color: u32,
    name: String,
}

/// A dropped item in view.
#[derive(Clone, Debug)]
struct Drop {
    look: Look,
    /// Where it was a tick ago, and is.
    from: [f64; 3],
    at: [f64; 3],
    since: u64,
    read: u64,
}

struct Client {
    ticks: u64,
    /// When this world's first tick was.
    joined: u64,
    me: Option<u32>,
    drops: BTreeMap<u32, Drop>,
    pipeline: Option<RenderPipelineRef>,
    wanted: Wanted,
    height: f64,
    names: bool,
}

static CLIENT: Mutex<Client> = Mutex::new(Client {
    ticks: 0,
    joined: 0,
    me: None,
    drops: BTreeMap::new(),
    pipeline: None,
    wanted: Wanted::Valuable,
    height: 1.0,
    names: true,
});

fn lock() -> MutexGuard<'static, Client> {
    CLIENT.lock().unwrap_or_else(PoisonError::into_inner)
}

fn id() -> Identifier {
    Identifier::parse("loot_beams_glow:beam").expect("a valid id")
}

fn far(a: [f64; 3], b: [f64; 3]) -> f64 {
    let square: f64 = a.iter().zip(&b).map(|(a, b)| (a - b) * (a - b)).sum();
    square.sqrt()
}

/// The first colour in a name, wherever its server put it.
fn color_of(text: &Text) -> Option<u32> {
    let own = text.style.color.as_deref().and_then(rules::text_color);
    own.or_else(|| match &text.content {
        TextContent::Literal(value) => rules::legacy_color(value),
        _ => None,
    })
    .or_else(|| text.children.iter().find_map(color_of))
}

fn look(host: &dyn ClientHost, stack: &ItemStack) -> Look {
    let item = ItemResource::of(stack);
    let valuable = rules::valuable(&stack.item().id(host));
    let (mut worth, mut color) = match item.rarity(host) {
        ItemRarity::Uncommon => (Worth::Uncommon, 0xFFFF55),
        ItemRarity::Rare => (Worth::Rare, 0x55FFFF),
        ItemRarity::Epic => (Worth::Epic, 0xFF55FF),
        _ => match valuable {
            Some(color) => (Worth::Valuable, color),
            None => (Worth::Plain, 0xFFFFFF),
        },
    };
    // A server's own items are paper or a sword to the game: the name it wrote tells their worth.
    let written = ["minecraft:custom_name", "minecraft:item_name"]
        .iter()
        .filter_map(|id| ComponentId::new(id))
        .any(|id| item.component(&id).is_some());
    if written
        && let Ok(name) = host.hover_name_text(stack)
        && let Some(named) = color_of(&name).filter(|color| *color != 0xFFFFFF)
    {
        color = named;
        worth = worth.max(Worth::Valuable);
    }
    let mut name = rules::without_codes(&host.hover_name(stack));
    if stack.count() > 1 {
        name = format!("{name} x{}", stack.count());
    }
    Look {
        worth,
        color: rules::bright(color),
        name,
    }
}

/// The items around `me`, as they are now.
fn gather(host: &dyn ClientHost, client: &mut Client, me: PlayerRef) -> Option<Vec<Worth>> {
    let eye = me.entity().position(host)?;
    let around =
        me.level(host)?
            .entities_in(host, eye.map(|at| at - RANGE), eye.map(|at| at + RANGE))?;
    let now = client.ticks;
    let mut before = std::mem::take(&mut client.drops);
    let mut fresh = Vec::new();
    for entity in around {
        let id = entity.id();
        let known = before.remove(&id);
        let look = match &known {
            Some(drop) if now - drop.read < LOOK_AGAIN => drop.look.clone(),
            _ => match host.client_item_entity_stack(entity) {
                Some(stack) => look(host, &stack),
                None => continue,
            },
        };
        let Some(at) = entity.position(host) else {
            continue;
        };
        let read = known.as_ref().map_or(now, |drop| {
            if now - drop.read < LOOK_AGAIN {
                drop.read
            } else {
                now
            }
        });
        if known.is_none() && far(at, eye) <= HEARD {
            fresh.push(look.worth);
        }
        let drop = Drop {
            look,
            from: known.as_ref().map_or(at, |drop| drop.at),
            at,
            since: known.map_or(now, |drop| drop.since),
            read,
        };
        client.drops.insert(id, drop);
    }
    Some(fresh)
}

/// The items to draw, the nearest first: how far each is, where, and how solid.
type Shown<'a> = (f64, [f64; 3], f64, &'a Look);

fn shown<'a>(client: &'a Client, view: &WorldRenderView) -> Vec<Shown<'a>> {
    let partial = f64::from(view.partial_tick);
    let mut shown: Vec<_> = client
        .drops
        .values()
        .filter(|drop| drop.look.worth.wanted(client.wanted))
        .map(|drop| {
            let at: [f64; 3] =
                std::array::from_fn(|i| drop.from[i] + (drop.at[i] - drop.from[i]) * partial);
            let age = (client.ticks - drop.since) as f64 + partial;
            let away = far(at, view.camera);
            let grown = (age / GROWS).min(1.0) * rules::fade(away, RANGE);
            (away, at, grown, &drop.look)
        })
        .filter(|(_, _, grown, _)| *grown > 0.0)
        .collect();
    shown.sort_by(|a, b| a.0.total_cmp(&b.0));
    shown.truncate(MOST_BEAMS);
    shown
}

/// The glow on the ground and the beam of each item, the farthest first, as light over light.
fn light(client: &Client, view: &WorldRenderView) -> Vec<PipelineQuad> {
    let mut quads = Vec::new();
    for (_, at, grown, look) in shown(client, view).into_iter().rev() {
        let solid = if look.worth == Worth::Plain {
            0.45
        } else {
            1.0
        };
        let color = ((grown * solid * 255.0) as u32) << 24 | look.color;
        let wide = 0.45 + 0.08 * look.worth as u8 as f64;
        let [x, y, z] = [at[0], at[1] + 0.03, at[2]];
        let ground = [
            [x - wide, y, z - wide],
            [x - wide, y, z + wide],
            [x + wide, y, z + wide],
            [x + wide, y, z - wide],
        ];
        quads.push(PipelineQuad::new(
            ground,
            [[2.0, 0.0], [2.0, 1.0], [3.0, 1.0], [3.0, 0.0]],
            color,
        ));
        let height = look.worth.height() * client.height * grown;
        if height > 0.0 {
            let half = 0.22 + 0.04 * look.worth as u8 as f64;
            let beam = rules::beam([x, y, z], view.camera, half, height);
            quads.push(PipelineQuad::spanning(beam, color));
        }
    }
    quads
}

#[derive(Default)]
struct LootBeams;

impl LootBeams {
    fn settings(host: &dyn ClientHost, client: &mut Client) {
        client.wanted = match host.setting_choice("items") {
            Some(0) => Wanted::Rare,
            Some(2) => Wanted::All,
            _ => Wanted::Valuable,
        };
        client.height = host.setting_f64("height").unwrap_or(100.0) / 100.0;
        client.names = host.setting_bool("names").unwrap_or(true);
    }

    fn resolve(host: &dyn ClientHost) {
        // Without it the items keep their names: a card that can't draw the beams still plays.
        lock().pipeline = host.render_assets().render_pipeline(&id()).ok();
    }
}

#[mod_api::horizon_mod]
impl Hooks for LootBeams {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let label = |key: &str| format!("{ID}.setting.{key}");
        let tooltip = |key: &str| format!("{ID}.setting.{key}.tooltip");
        let items = ["rare", "valuable", "all"].map(|choice| label(&format!("items.{choice}")));
        for setting in [
            SettingSpec::choice("items", label("items"), items, 1),
            SettingSpec::range("height", label("height"), 0.0, 200.0, 10.0, 100.0),
            SettingSpec::toggle("names", label("names"), true),
            SettingSpec::toggle("sound", label("sound"), true),
            // Either choice opens it: settings have no buttons.
            SettingSpec::choice(
                "discord",
                label("discord"),
                [label("discord.open"), label("discord.open")],
                0,
            ),
        ] {
            let about = tooltip(&setting.key);
            // A refused setting keeps its default.
            let _ = r.register_setting(setting.tooltip(about));
        }
    }

    fn register_render_pipelines(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterRenderPipelinesEvent<'_>,
    ) {
        let beam = RenderPipeline::new(id(), id(), PipelineBlend::Translucent, WorldDepth::Tested);
        event.pipelines.push(beam.optional());
    }

    fn client_setup(&self, host: &mut dyn ClientHost, _: &mut ClientSetupEvent) {
        Self::resolve(&*host);
    }

    fn client_resources_reloaded(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
        Self::resolve(&*host);
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut SettingChangedEvent<'_>) {
        if event.key == "discord" {
            host.open_url(DISCORD);
        }
        Self::settings(&*host, &mut lock());
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        let me = host.local_player().filter(|_| host.on(ID));
        let mut client = lock();
        client.ticks += 1;
        let id = me.map(|me| me.entity().id());
        if client.me != id {
            client.me = id;
            client.joined = client.ticks;
            client.drops.clear();
            Self::settings(&*host, &mut client);
        }
        let Some(me) = me else {
            return;
        };
        let fresh = gather(&*host, &mut client, me).unwrap_or_default();
        let settled = client.ticks - client.joined > SETTLES;
        drop(client);
        let best = fresh
            .into_iter()
            .max()
            .filter(|worth| *worth >= Worth::Rare);
        if let Some(worth) = best.filter(|_| settled)
            && host.setting_bool("sound").unwrap_or(true)
            && let Some(at) = me.entity().position(&*host)
        {
            let pitch = if worth == Worth::Epic { 1.5 } else { 1.1 };
            let chime = SoundPlay::at(
                "minecraft:block.amethyst_block.chime",
                SoundSource::Players,
                at,
            )
            .with_volume(0.8)
            .with_pitch(pitch);
            let _ = host.play_local_sound(&chime, 0);
        }
    }

    fn render_level_stage(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        if event.stage != RenderLevelStage::AfterTranslucentBlocks || !host.on(ID) {
            return;
        }
        let client = lock();
        if client.drops.is_empty() {
            return;
        }
        // What a full view refuses goes without for that frame.
        if let Some(pipeline) = client.pipeline {
            let _ = event
                .draw
                .pipeline_quads(pipeline, &light(&client, event.view));
        }
        if !client.names {
            return;
        }
        let near = shown(&client, event.view)
            .into_iter()
            .take_while(|(away, ..)| *away <= NAMES)
            .filter(|(_, _, _, look)| look.worth > Worth::Plain)
            .take(MOST_NAMES);
        for (away, at, grown, look) in near {
            let solid = (grown * rules::fade(away, NAMES) * 255.0) as u32;
            let at = [at[0], at[1] + 0.85, at[2]];
            let text = WorldText::new(at, &look.name, solid << 24 | look.color, WorldDepth::Tested);
            let _ = event.draw.text(&text.scale(0.7).background());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::text::TextStyle;

    fn dropped(worth: Worth, at: [f64; 3], since: u64) -> Drop {
        let look = Look {
            worth,
            color: 0x55FFFF,
            name: "Trident".into(),
        };
        Drop {
            look,
            from: at,
            at,
            since,
            read: since,
        }
    }

    fn client(drops: Vec<Drop>) -> Client {
        Client {
            ticks: 100,
            joined: 0,
            me: Some(1),
            drops: (2..).zip(drops).collect(),
            pipeline: None,
            wanted: Wanted::Valuable,
            height: 1.0,
            names: true,
        }
    }

    const VIEW: [f64; 3] = [0.0, 65.0, 0.0];

    fn view() -> WorldRenderView {
        WorldRenderView::new(VIEW, 0.5, 0)
    }

    #[test]
    fn the_wanted_items_in_range_show_nearest_first() {
        let client = client(vec![
            dropped(Worth::Rare, [0.0, 65.0, 20.0], 0),
            dropped(Worth::Plain, [0.0, 65.0, 2.0], 0),
            dropped(Worth::Epic, [0.0, 65.0, 5.0], 0),
            dropped(Worth::Epic, [0.0, 65.0, 60.0], 0),
        ]);
        let far: Vec<f64> = shown(&client, &view()).iter().map(|s| s.0).collect();
        assert_eq!(far, [5.0, 20.0]);
    }

    #[test]
    fn an_item_moves_smoothly_and_its_beam_grows() {
        let mut drop = dropped(Worth::Rare, [4.0, 65.0, 0.0], 98);
        drop.from = [2.0, 65.0, 0.0];
        let client = client(vec![drop]);
        let (_, at, grown, _) = shown(&client, &view())[0];
        assert_eq!(at, [3.0, 65.0, 0.0]);
        // Two and a half of its eight ticks.
        assert!((grown - 0.3125).abs() < 1e-9);
    }

    #[test]
    fn no_height_leaves_the_glow_on_the_ground() {
        let mut client = client(vec![dropped(Worth::Epic, [0.0, 65.0, 5.0], 0)]);
        assert_eq!(light(&client, &view()).len(), 2);
        client.height = 0.0;
        let ground = light(&client, &view());
        assert_eq!(ground.len(), 1);
        assert!(ground[0].corners.iter().all(|corner| corner[1] < 65.1));
    }

    #[test]
    fn a_full_drop_farm_stays_within_the_quads_mods_share() {
        let pile = |i| dropped(Worth::Rare, [f64::from(i % 30), 65.0, 5.0], 0);
        let client = client((0..3000).map(pile).collect());
        assert_eq!(light(&client, &view()).len(), 2 * MOST_BEAMS);
    }

    #[test]
    fn a_name_is_as_coloured_as_its_first_coloured_part() {
        let mut gold = TextStyle::default();
        gold.color = Some("gold".into());
        let name = Text::literal("").append(Text::literal("Hyperion").with_style(gold));
        assert_eq!(color_of(&name), Some(0xFFAA00));
        assert_eq!(color_of(&Text::literal("§5Old name")), Some(0xAA00AA));
        assert_eq!(color_of(&Text::literal("Dirt")), None);
    }
}
