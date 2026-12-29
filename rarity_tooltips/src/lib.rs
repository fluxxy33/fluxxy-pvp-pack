//! Rarity Tooltips & Item Borders: tooltips in a drawn frame of the item's colour, and slots that
//! glow in it.
//!
//! It only draws. The colour is the item's rarity, the one a server wrote its name in, or that of
//! a material worth keeping.
mod rules;

use mod_api::text::TextContent;
use mod_api::*;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

const ID: &str = "rarity_tooltips";
const DISCORD: &str = "https://discord.com/invite/K5HhUzF38W";

struct State {
    tooltips: bool,
    border: bool,
    glow: bool,
    hotbar: bool,
    valuables: bool,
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

fn read(host: &dyn ClientHost, stack: &ItemStack, valuables: bool) -> Option<u32> {
    let item = ItemResource::of(stack);
    // A server's own items are paper or a sword to the game: the name it wrote tells their worth.
    let named = ["minecraft:custom_name", "minecraft:item_name"]
        .iter()
        .filter_map(|id| ComponentId::new(id))
        .any(|id| item.component(&id).is_some());
    let written = named
        .then(|| host.hover_name_text(stack).ok())
        .flatten()
        .and_then(|name| written(&name))
        .filter(|color| *color != 0xFFFFFF);
    let color = written.or_else(|| match item.rarity(host) {
        ItemRarity::Uncommon => Some(rules::RARITY[0]),
        ItemRarity::Rare => Some(rules::RARITY[1]),
        ItemRarity::Epic => Some(rules::RARITY[2]),
        _ => rules::valuable(&stack.item().id(host)).filter(|_| valuables),
    });
    color.map(rules::bright)
}

/// The colour of `stack`, or none for an ordinary item.
fn color(host: &dyn ClientHost, state: &mut State, stack: &ItemStack) -> Option<u32> {
    if stack.components().is_some() {
        return read(host, stack, state.valuables);
    }
    let valuables = state.valuables;
    let known = state.plain.entry(stack.item());
    *known.or_insert_with(|| read(host, stack, valuables))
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
        let open = [label("discord.open"), label("discord.open")];
        for setting in [
            SettingSpec::toggle("tooltips", label("tooltips"), true),
            SettingSpec::choice("slots", label("slots"), slots, 3),
            SettingSpec::toggle("hotbar", label("hotbar"), true),
            SettingSpec::toggle("valuables", label("valuables"), true),
            // Either choice opens it: settings have no buttons.
            SettingSpec::choice("discord", label("discord"), open, 0),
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

    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut SettingChangedEvent<'_>) {
        if event.key == "discord" {
            host.open_url(DISCORD);
        }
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
        if rules::framed(color) {
            *event.texture = Identifier::parse(&format!("{ID}:{color:06x}")).ok();
        } else {
            event.border_top = rules::shade(color, 1.0);
            event.border_bottom = rules::shade(color, 0.5);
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
