//! Rarity Tooltips & Item Borders: tooltips in a drawn frame of the item's colour, and slots that
//! glow in it.
//!
//! It only draws. The colour is the item's rarity, raised by its enchantments, or that of a material
//! worth keeping; a server's own colours are for who asks.
mod rules;

use mod_api::text::TextContent;
use mod_api::*;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

const ID: &str = "rarity_tooltips";

struct State {
    tooltips: bool,
    border: bool,
    glow: bool,
    hotbar: bool,
    valuables: bool,
    names: bool,
    /// The tooltip on screen: its text's box and its colour.
    shown: Option<([f32; 4], u32)>,
    /// The colour of the items seen so far, for a stack with nothing of its own: an inventory asks
    /// for each of its slots every frame.
    plain: HashMap<ItemKey, Option<u32>>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(|| {
    Mutex::new(State {
        tooltips: true,
        border: true,
        glow: true,
        hotbar: true,
        valuables: true,
        names: false,
        shown: None,
        plain: HashMap::new(),
    })
});

fn lock() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The first colour in a name, wherever its server put it.
fn written(text: &Text) -> Option<u32> {
    let own = text.style.color.as_deref().and_then(rules::text_color);
    own.or_else(|| match &text.content {
        TextContent::Literal(value) => rules::legacy_color(value),
        _ => None,
    })
    .or_else(|| text.children.iter().find_map(written))
}

/// A component as the game saves it.
struct Raw(&'static str);

impl Component for Raw {
    type Value = Tag;

    fn id(&self) -> &str {
        self.0
    }
    fn decode(&self, value: &Tag) -> Option<Tag> {
        Some(value.clone())
    }
    fn encode(&self, value: Tag) -> Tag {
        value
    }
}

/// The levels of all the item's enchantments together, a book's too. Curses are none.
fn enchantments(stack: &ItemStack) -> u32 {
    ["minecraft:enchantments", "minecraft:stored_enchantments"]
        .into_iter()
        .filter_map(|id| stack.get(&Raw(id)))
        .map(|tag| match tag {
            Tag::Compound(levels) => levels
                .iter()
                .filter(|(id, _)| id.to_string().is_ok_and(|id| !id.contains("curse")))
                .filter_map(|(_, level)| match level {
                    Tag::Int(level) => u32::try_from(*level).ok(),
                    _ => None,
                })
                .fold(0, u32::saturating_add),
            _ => 0,
        })
        .fold(0, u32::saturating_add)
}

fn read(host: &dyn ClientHost, stack: &ItemStack, valuables: bool, names: bool) -> Option<u32> {
    let item = ItemResource::of(stack);
    let named = names
        && ["minecraft:custom_name", "minecraft:item_name"]
            .iter()
            .filter_map(|id| ComponentId::new(id))
            .any(|id| item.component(&id).is_some());
    let written = named
        .then(|| host.hover_name_text(stack).ok())
        .flatten()
        .and_then(|name| written(&name))
        .filter(|color| *color != 0xFFFFFF);
    let own = match item.rarity(host) {
        ItemRarity::Uncommon => 1,
        ItemRarity::Rare => 2,
        ItemRarity::Epic => 3,
        _ => 0,
    };
    let color = written.or_else(|| {
        rules::grade(own, enchantments(stack))
            .or_else(|| rules::valuable(&stack.item().id(host)).filter(|_| valuables))
    });
    color.map(rules::bright)
}

/// The colour of `stack`, or none for an ordinary item.
fn color(host: &dyn ClientHost, state: &mut State, stack: &ItemStack) -> Option<u32> {
    if stack.components().is_some() {
        return read(host, stack, state.valuables, state.names);
    }
    let (valuables, names) = (state.valuables, state.names);
    let known = state.plain.entry(stack.item());
    *known.or_insert_with(|| read(host, stack, valuables, names))
}

/// A slot's glow, which rises from its foot, and its border, brighter at the corners.
fn paint(draw: &mut dyn DrawContext, [x, y]: [f32; 2], color: u32, border: bool, glow: bool) {
    let with = |alpha: u32| alpha << 24 | color;
    if glow {
        draw.fill_gradient([x, y, 16.0, 16.0], with(0x08), with(0x80));
    }
    if border {
        for rect in [
            [x, y, 16.0, 1.0],
            [x, y + 15.0, 16.0, 1.0],
            [x, y + 1.0, 1.0, 14.0],
            [x + 15.0, y + 1.0, 1.0, 14.0],
        ] {
            draw.fill(rect, with(0x90));
        }
        for (dx, dy) in [(0.0, 0.0), (13.0, 0.0), (0.0, 15.0), (13.0, 15.0)] {
            draw.fill([x + dx, y + dy, 3.0, 1.0], with(0xFF));
        }
        for (dx, dy) in [(0.0, 1.0), (15.0, 1.0), (0.0, 13.0), (15.0, 13.0)] {
            draw.fill([x + dx, y + dy, 1.0, 2.0], with(0xFF));
        }
    }
}

#[derive(Default)]
struct RarityTooltips;

impl RarityTooltips {
    fn settings(host: &dyn ClientHost) {
        let on = |key| host.setting_bool(key).unwrap_or(true);
        let slots = host.setting_choice("slots").unwrap_or(3);
        *lock() = State {
            tooltips: on("tooltips"),
            border: slots & 1 != 0,
            glow: slots & 2 != 0,
            hotbar: on("hotbar"),
            valuables: on("valuables"),
            names: host.setting_bool("names").unwrap_or(false),
            shown: None,
            plain: HashMap::new(),
        };
    }
}

#[mod_api::horizon_mod]
impl Hooks for RarityTooltips {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let label = |key: &str| format!("{ID}.setting.{key}");
        // By their bits: 1 the border, 2 the glow.
        let slots = ["off", "border", "glow", "both"].map(|how| label(&format!("slots.{how}")));
        for setting in [
            SettingSpec::toggle("tooltips", label("tooltips"), true),
            SettingSpec::choice("slots", label("slots"), slots, 3),
            SettingSpec::toggle("hotbar", label("hotbar"), true),
            SettingSpec::toggle("valuables", label("valuables"), true),
            SettingSpec::toggle("names", label("names"), false),
        ] {
            let about = format!("{}.tooltip", setting.label);
            // A refused setting keeps its default.
            let _ = r.register_setting(setting.tooltip(about));
        }
    }

    fn client_player_logging_in(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingInEvent,
    ) {
        // Another server may give its items other components.
        Self::settings(&*host);
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, _: &mut SettingChangedEvent<'_>) {
        Self::settings(&*host);
    }
    fn render_tooltip_texture(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderTooltipTextureEvent<'_>,
    ) {
        let mut state = lock();
        // A style of its own, a server's or a resource pack's, stays.
        let Some(stack) = event
            .stack
            .filter(|_| state.tooltips && event.texture.is_none())
        else {
            return;
        };
        let Some(color) = color(host, &mut state, stack) else {
            return;
        };
        event.background = 0xF4 << 24 | rules::shade(color, 0.13) & 0xFFFFFF;
        event.border_top = rules::shade(color, 1.0);
        event.border_bottom = rules::shade(color, 0.5);
        if let Some((_, shown)) = &mut state.shown {
            *shown = color;
        }
    }

    /// Asked before the box's look: here is where it goes, whatever its size.
    fn render_tooltip_transform(
        &self,
        _: &dyn ClientHost,
        event: &mut RenderTooltipTransformEvent<'_>,
    ) {
        let size = |v: i32| v as f32 * event.scale;
        let at = [
            event.x as f32 + event.offset[0],
            event.y as f32 + event.offset[1],
            size(event.width),
            size(event.height),
        ];
        lock().shown = Some((at, 0));
    }

    /// The tooltip is drawn: its corners go on top.
    fn screen_render_post(&self, _: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if let Some((at, color)) = lock().shown.take()
            && color != 0
        {
            for (rect, color) in rules::corners(at, color) {
                event.draw.fill(rect, color);
            }
        }
    }

    fn item_icon_draw(&self, host: &dyn ClientHost, event: &mut ItemIconDrawEvent<'_>) -> Flow {
        let mut state = lock();
        let wanted = (state.border || state.glow) && (event.slot >= 0 || state.hotbar);
        if wanted
            && !event.carried
            && let Some(color) = color(host, &mut state, event.stack)
        {
            paint(event.draw, event.at, color, state.border, state.glow);
        }
        Flow::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Drawn {
        fills: Vec<[f32; 4]>,
        gradients: usize,
    }
    impl DrawContext for Drawn {
        fn fill(&mut self, rect: [f32; 4], _: u32) {
            self.fills.push(rect);
        }
        fn fill_gradient(&mut self, rect: [f32; 4], _: u32, _: u32) {
            assert_eq!(rect, [8.0, 18.0, 16.0, 16.0]);
            self.gradients += 1;
        }
    }

    #[test]
    fn a_slot_is_painted_inside_its_sixteen_pixels() {
        let mut drawn = Drawn::default();
        paint(&mut drawn, [8.0, 18.0], 0xFF55FF, true, true);
        assert_eq!(drawn.gradients, 1);
        assert!(!drawn.fills.is_empty());
        for [x, y, w, h] in drawn.fills {
            assert!(x >= 8.0 && y >= 18.0 && x + w <= 24.0 && y + h <= 34.0);
        }
        let mut nothing = Drawn::default();
        paint(&mut nothing, [8.0, 18.0], 0xFF55FF, false, false);
        assert!(nothing.fills.is_empty() && nothing.gradients == 0);
    }

    #[test]
    fn a_name_is_as_coloured_as_its_first_coloured_part() {
        let mut style = mod_api::text::TextStyle::default();
        style.color = Some("gold".into());
        let name = Text::literal("").append(Text::literal("Hyperion").with_style(style));
        assert_eq!(written(&name), Some(0xFFAA00));
        assert_eq!(written(&Text::literal("Dirt")), None);
    }
}
