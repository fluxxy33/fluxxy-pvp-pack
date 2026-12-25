//! The screen a right click opens: a tab for biomes and one for structures, a search field, the
//! list, and buttons to clear the target or close.
use crate::rules::{Kind, matches};
use mod_api::client::widgets::{Button, Outcome, TextField, WidgetId, Widgets};
use mod_api::{ClientHost, DrawContext, FocusKind, Text};

const ROW: f32 = 14.0;
/// How far a wheel notch moves the list.
const NOTCH: f32 = 3.0 * ROW;
const PAD: f32 = 8.0;
const PANEL: u32 = 0xE814_0F22;
const RIM: u32 = 0xFF8E_5BD6;
const TITLE: u32 = 0xFFE7_D3FF;
const INK: u32 = 0xFFFF_FFFF;
const DIM: u32 = 0xFFA8_A0B8;
const HOVER: u32 = 0x608E_5BD6;
const LIST: u32 = 0x6000_0000;

/// A place in the list: its id and the name this client gives it.
pub struct Row {
    pub id: String,
    pub name: String,
}

/// What the player did, for the mod to act on.
#[derive(Clone, Debug, PartialEq)]
pub enum Choice {
    Find(Kind, String),
    Clear,
    Close,
}

pub struct Screen {
    widgets: Widgets,
    tabs: [WidgetId; 2],
    field: WidgetId,
    clear: WidgetId,
    close: WidgetId,
    kind: Kind,
    rows: [Vec<Row>; 2],
    /// The rows of the open tab that match what is typed.
    shown: Vec<usize>,
    query: String,
    scroll: f32,
    list: [f32; 4],
    panel: [f32; 4],
}

fn label(key: &str) -> Text {
    Text::translate(format!("papillon_compass.screen.{key}"), vec![])
}

fn inside([x, y, w, h]: [f32; 4], [px, py]: [f32; 2]) -> bool {
    px >= x && px < x + w && py >= y && py < y + h
}

impl Screen {
    pub fn new(host: &dyn ClientHost, rows: [Vec<Row>; 2], has_target: bool) -> Self {
        let mut widgets = Widgets::new();
        let tabs = ["biomes", "structures"]
            .map(|key| widgets.add_button(Button::new([0.0; 4], label(key))));
        let mut field = TextField::new([0.0; 4], 64);
        field.message = host.text_string(&label("search")).unwrap_or_default();
        let field = widgets.add_text_field(field);
        let clear = widgets.add_button(Button::new([0.0; 4], label("clear")));
        let close = widgets.add_button(Button::new([0.0; 4], label("close")));
        if let Some(button) = widgets.button_mut(clear) {
            button.active = has_target;
        }
        widgets.set_focus(host, Some(field));
        let mut screen = Self {
            widgets,
            tabs,
            field,
            clear,
            close,
            kind: Kind::Biome,
            rows,
            shown: Vec::new(),
            query: String::new(),
            scroll: 0.0,
            list: [0.0; 4],
            panel: [0.0; 4],
        };
        screen.open_tab(Kind::Biome);
        screen
    }

    fn open_tab(&mut self, kind: Kind) {
        self.kind = kind;
        for (tab, of) in self.tabs.into_iter().zip(Kind::ALL) {
            if let Some(button) = self.widgets.button_mut(tab) {
                button.active = of != kind;
            }
        }
        self.filter();
    }

    fn rows(&self) -> &[Row] {
        &self.rows[usize::from(self.kind == Kind::Structure)]
    }

    fn filter(&mut self) {
        let shown = (self.rows().iter().enumerate())
            .filter(|(_, row)| matches(&self.query, &row.name, &row.id))
            .map(|(i, _)| i)
            .collect();
        self.shown = shown;
        self.scroll = 0.0;
    }

    /// Puts everything in its place for a screen this big; it may have been resized.
    fn lay_out(&mut self, [width, height]: [f32; 2]) {
        let w = 240.0_f32.min(width - 8.0);
        let h = (height - 24.0).clamp(100.0, 260.0);
        let (x, y) = (((width - w) / 2.0).floor(), ((height - h) / 2.0).floor());
        self.panel = [x, y, w, h];
        let (left, inner) = (x + PAD, w - 2.0 * PAD);
        let half = ((inner - 4.0) / 2.0).floor();
        let foot = y + h - PAD - 20.0;
        for (id, rect) in [
            (self.tabs[0], [left, y + 20.0, half, 20.0]),
            (self.tabs[1], [left + half + 4.0, y + 20.0, half, 20.0]),
            (self.clear, [left, foot, half, 20.0]),
            (self.close, [left + half + 4.0, foot, half, 20.0]),
        ] {
            if let Some(button) = self.widgets.button_mut(id) {
                button.rect = rect;
            }
        }
        if let Some(field) = self.widgets.text_field_mut(self.field) {
            field.rect = [left, y + 44.0, inner, 18.0];
        }
        self.list = [left, y + 66.0, inner, (foot - 4.0 - (y + 66.0)).max(ROW)];
        self.scroll = self.scroll.clamp(0.0, self.most_scroll());
    }

    fn most_scroll(&self) -> f32 {
        (self.shown.len() as f32 * ROW - self.list[3]).max(0.0)
    }

    pub fn draw(&mut self, draw: &mut dyn DrawContext, host: &dyn ClientHost, mouse: [f32; 2]) {
        let size = draw.size();
        self.lay_out(size);
        let [x, y, w, h] = self.panel;
        draw.fill([x - 1.0, y - 1.0, w + 2.0, h + 2.0], RIM);
        draw.fill([x, y, w, h], PANEL | 0xFF00_0000);
        let title = host.text_string(&label("title")).unwrap_or_default();
        let at = [x + ((w - draw.text_width(&title)) / 2.0).floor(), y + 7.0];
        draw.text(&title, at, TITLE, true);
        // A refused label is not drawn; the screen still works.
        let _ = self.widgets.draw(draw, host, mouse);
        self.draw_list(draw, host, mouse);
    }

    fn draw_list(&self, draw: &mut dyn DrawContext, host: &dyn ClientHost, mouse: [f32; 2]) {
        let [x, y, w, h] = self.list;
        draw.fill(self.list, LIST);
        if self.shown.is_empty() {
            let none = host.text_string(&label("none")).unwrap_or_default();
            draw.text(&none, [x + 4.0, y + 4.0], DIM, false);
            return;
        }
        let most = self.most_scroll();
        draw.scroll_area(self.list, self.scroll, most);
        if draw.push_clip(self.list).is_err() {
            return;
        }
        let first = (self.scroll / ROW) as usize;
        let last = (((self.scroll + h) / ROW).ceil() as usize).min(self.shown.len());
        let hovered = self.row_at(mouse);
        for i in first..last {
            let row = &self.rows()[self.shown[i]];
            let rect = [x, y + i as f32 * ROW - self.scroll, w, ROW];
            if hovered == Some(i) {
                draw.fill(rect, HOVER);
            }
            draw.text(&row.name, [x + 4.0, rect[1] + 3.0], INK, true);
            // Whose place it is, when it isn't vanilla's.
            if let Some((namespace, _)) = row.id.split_once(':')
                && namespace != "minecraft"
            {
                let at = [x + w - 8.0 - draw.text_width(namespace), rect[1] + 3.0];
                draw.text(namespace, at, DIM, false);
            }
            draw.focus_target(rect, FocusKind::Row);
        }
        if most > 0.0 {
            let bar = (h * h / (h + most)).max(8.0);
            let top = y + (h - bar) * (self.scroll / most);
            draw.fill([x + w - 3.0, top, 2.0, bar], RIM);
        }
        let _ = draw.pop_clip();
    }

    /// The shown row under `at`, if it is over the list.
    fn row_at(&self, at: [f32; 2]) -> Option<usize> {
        if !inside(self.list, at) {
            return None;
        }
        let row = ((at[1] - self.list[1] + self.scroll) / ROW) as usize;
        (row < self.shown.len()).then_some(row)
    }

    fn choose(&self, shown: usize) -> Option<Choice> {
        let row = self.rows().get(*self.shown.get(shown)?)?;
        Some(Choice::Find(self.kind, row.id.clone()))
    }

    /// What the widgets answered: a choice, and whether the input was theirs.
    fn act(&mut self, outcome: Outcome) -> (Option<Choice>, bool) {
        let choice = match outcome {
            Outcome::Pressed(id) if id == self.tabs[0] => {
                self.open_tab(Kind::Biome);
                None
            }
            Outcome::Pressed(id) if id == self.tabs[1] => {
                self.open_tab(Kind::Structure);
                None
            }
            Outcome::Pressed(id) if id == self.clear => Some(Choice::Clear),
            Outcome::Pressed(id) if id == self.close => Some(Choice::Close),
            _ => None,
        };
        let typed = self
            .widgets
            .text_field(self.field)
            .map(|f| f.value())
            .unwrap_or_default();
        if typed != self.query {
            self.query = typed.to_owned();
            self.filter();
        }
        (choice, outcome.handled())
    }

    pub fn pressed(
        &mut self,
        host: &dyn ClientHost,
        at: [f32; 2],
        button: i32,
        modifiers: u32,
    ) -> (Option<Choice>, bool) {
        if button == 0
            && let Some(row) = self.row_at(at)
        {
            return (self.choose(row), true);
        }
        let outcome = self.widgets.mouse_pressed(host, at, button, modifiers);
        self.act(outcome)
    }

    pub fn released(&mut self, button: i32) -> bool {
        self.widgets.mouse_released(button).handled()
    }

    pub fn dragged(&mut self, host: &dyn ClientHost, at: [f32; 2], button: i32) -> bool {
        self.widgets.mouse_dragged(host, at, button).handled()
    }

    pub fn scrolled(&mut self, notches: f64) {
        self.scroll = (self.scroll - notches as f32 * NOTCH).clamp(0.0, self.most_scroll());
    }

    pub fn key(
        &mut self,
        host: &dyn ClientHost,
        key: &str,
        modifiers: u32,
    ) -> (Option<Choice>, bool) {
        // Enter in the search field takes the first match.
        let enter = matches!(key, "key.keyboard.enter" | "key.keyboard.keypad.enter");
        if enter && self.widgets.focused() == Some(self.field) {
            return (self.choose(0), true);
        }
        let outcome = self.widgets.key_pressed(host, key, modifiers);
        self.act(outcome)
    }

    pub fn typed(&mut self, host: &dyn ClientHost, c: char) -> (Option<Choice>, bool) {
        let outcome = self.widgets.char_typed(host, c);
        self.act(outcome)
    }
}
