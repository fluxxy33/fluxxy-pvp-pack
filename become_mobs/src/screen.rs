//! The menu of forms: every mob the player may be, alive in its box.
use crate::ID;
use crate::rules::{Gift, Power, finds, person};
use mod_api::client::widgets::{Outcome, TextField, WidgetId, Widgets};
use mod_api::{
    ClientHost, DrawContext, FocusKind, GuiEntity, GuiEntityLook, GuiEntityView,
    GuiPlayerProfile, GuiPlayerProfileError, Text,
};

const CELL: [f32; 2] = [52.0, 62.0];
const GAP: f32 = 4.0;
const PAD: f32 = 10.0;
const PANEL: u32 = 0xF014_1A16;
const RIM: u32 = 0xFF4F_9E63;
const TITLE: u32 = 0xFFD9_FFE2;
const INK: u32 = 0xFFFF_FFFF;
const DIM: u32 = 0xFF9A_AB9F;
const BOX: u32 = 0xFF1F_2A22;
const HOVER: u32 = 0xFF30_4636;
const NOW: u32 = 0xFFFF_D75E;

pub struct Row {
    /// Empty for the player's own body.
    pub kind: String,
    pub title: String,
    pub size: [f32; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub enum Choice {
    Become(String),
    Close,
}

pub struct Screen {
    widgets: Widgets,
    field: WidgetId,
    rows: Vec<Row>,
    now: String,
    shown: Vec<usize>,
    query: String,
    scroll: f32,
    columns: usize,
    list: [f32; 4],
    panel: [f32; 4],
}

fn text(host: &dyn ClientHost, key: &str) -> String {
    let text = Text::translate(format!("{ID}.{key}"), vec![]);
    host.text_string(&text).unwrap_or_default()
}

fn inside([x, y, w, h]: [f32; 4], [px, py]: [f32; 2]) -> bool {
    px >= x && px < x + w && py >= y && py < y + h
}

/// How many pixels a block is, for a mob of this size to fill its box and no more.
fn zoom([wide, high]: [f32; 2], [w, h]: [f32; 2]) -> f32 {
    (w / wide.max(0.2)).min(h / high.max(0.2)).min(34.0)
}

impl Screen {
    pub fn new(host: &dyn ClientHost, mut rows: Vec<Row>, now: String) -> Self {
        let own = Row {
            kind: String::new(),
            title: text(host, "screen.yourself"),
            size: [0.6, 1.8],
        };
        rows.insert(0, own);
        let mut widgets = Widgets::new();
        let mut field = TextField::new([0.0; 4], 40);
        field.message = text(host, "screen.search");
        let field = widgets.add_text_field(field);
        widgets.set_focus(host, Some(field));
        let mut screen = Self {
            widgets,
            field,
            rows,
            now,
            shown: Vec::new(),
            query: String::new(),
            scroll: 0.0,
            columns: 1,
            list: [0.0; 4],
            panel: [0.0; 4],
        };
        screen.filter();
        screen
    }

    fn filter(&mut self) {
        let rows = self.rows.iter().enumerate();
        self.shown = rows
            .filter(|(_, row)| finds(&self.query, &row.title, &row.kind))
            .map(|(i, _)| i)
            .collect();
        // Husk before Camel Husk.
        let query = self.query.trim().to_lowercase();
        let later = |i: &usize| !self.rows[*i].title.to_lowercase().starts_with(&query);
        self.shown.sort_by_key(later);
        self.scroll = 0.0;
    }

    /// Puts everything in its place for a screen this big; it may have been resized.
    fn lay_out(&mut self, [width, height]: [f32; 2]) {
        let fits = ((width - 16.0 - 2.0 * PAD + GAP) / (CELL[0] + GAP)).floor();
        let columns = fits.clamp(2.0, 7.0);
        self.columns = columns as usize;
        let inner = columns * (CELL[0] + GAP) - GAP;
        let w = inner + 2.0 * PAD + 6.0;
        let h = (height - 24.0).clamp(130.0, 300.0);
        let (x, y) = (((width - w) / 2.0).floor(), ((height - h) / 2.0).floor());
        self.panel = [x, y, w, h];
        if let Some(field) = self.widgets.text_field_mut(self.field) {
            field.rect = [x + PAD, y + 22.0, inner, 18.0];
        }
        let top = y + 46.0;
        self.list = [x + PAD, top, inner + 6.0, y + h - 24.0 - top];
        self.scroll = self.scroll.clamp(0.0, self.most_scroll());
    }

    fn most_scroll(&self) -> f32 {
        let lines = self.shown.len().div_ceil(self.columns) as f32;
        (lines * (CELL[1] + GAP) - GAP - self.list[3]).max(0.0)
    }

    fn cell(&self, nth: usize) -> [f32; 4] {
        let (column, line) = (nth % self.columns, nth / self.columns);
        [
            self.list[0] + column as f32 * (CELL[0] + GAP),
            self.list[1] + line as f32 * (CELL[1] + GAP) - self.scroll,
            CELL[0],
            CELL[1],
        ]
    }

    fn at(&self, mouse: [f32; 2]) -> Option<usize> {
        if !inside(self.list, mouse) {
            return None;
        }
        (0..self.shown.len()).find(|nth| inside(self.cell(*nth), mouse))
    }

    pub fn draw(&mut self, draw: &mut dyn DrawContext, host: &dyn ClientHost, mouse: [f32; 2]) {
        let size = draw.size();
        self.lay_out(size);
        let [x, y, w, h] = self.panel;
        draw.fill([x - 1.0, y - 1.0, w + 2.0, h + 2.0], RIM);
        draw.fill([x, y, w, h], PANEL | 0xFF00_0000);
        let title = text(host, "screen.title");
        draw.text(&title, [x + PAD, y + 8.0], TITLE, true);
        let count = (self.rows.len() - 1).to_string();
        let right = x + w - PAD - draw.text_width(&count);
        draw.text(&count, [right, y + 8.0], DIM, false);
        // A refused label is not drawn; the menu still works.
        let _ = self.widgets.draw(draw, host, mouse);
        let hovered = self.at(mouse);
        self.draw_cells(draw, host, mouse, hovered);
        let line = match hovered {
            Some(nth) => self.about(host, nth),
            None if self.rows.len() == 1 => text(host, "screen.none_yet"),
            None => text(host, "screen.pick"),
        };
        draw.text(&line, [x + PAD, y + h - 16.0], DIM, false);
    }

    /// What a form gives, in a line.
    fn about(&self, host: &dyn ClientHost, nth: usize) -> String {
        let row = &self.rows[self.shown[nth]];
        let gifts = Gift::ALL.into_iter().filter(|gift| gift.of(&row.kind));
        let mut all: Vec<String> = gifts
            .map(|gift| text(host, &format!("gift.{}", gift.key())))
            .collect();
        if let Some(power) = Power::of(&row.kind) {
            all.push(text(host, &format!("power.{}", power.key())));
        }
        if all.is_empty() {
            row.title.clone()
        } else {
            format!("{}: {}", row.title, all.join(", "))
        }
    }

    fn draw_cells(
        &self,
        draw: &mut dyn DrawContext,
        host: &dyn ClientHost,
        mouse: [f32; 2],
        hovered: Option<usize>,
    ) {
        let [x, y, w, h] = self.list;
        let most = self.most_scroll();
        draw.scroll_area(self.list, self.scroll, most);
        if draw.push_clip(self.list).is_err() {
            return;
        }
        for (nth, row) in self.shown.iter().enumerate() {
            let rect = self.cell(nth);
            if rect[1] + rect[3] < y || rect[1] > y + h {
                continue;
            }
            let row = &self.rows[*row];
            if row.kind == self.now {
                let [x, y, w, h] = rect;
                draw.fill([x, y, w, h], NOW);
                draw.fill([x + 1.0, y + 1.0, w - 2.0, h - 2.0], BOX);
            } else {
                draw.fill(rect, if hovered == Some(nth) { HOVER } else { BOX });
            }
            let view = [rect[0] + 2.0, rect[1] + 2.0, rect[2] - 4.0, rect[3] - 14.0];
            let look = if hovered == Some(nth) {
                GuiEntityLook::At(mouse)
            } else {
                GuiEntityLook::Turned {
                    yaw: 28.0,
                    pitch: 0.0,
                }
            };
            let size = zoom(row.size, [view[2] - 6.0, view[3] - 6.0]);
            // The game's clip is a box of its own: half a mob would stick out of the list.
            let whole = view[1] >= y && view[1] + view[3] <= y + h;
            let corners = [view[0], view[1], view[0] + view[2], view[1] + view[3]];
            let view = GuiEntityView::new(corners, size, 0.0, look);
            let entity = if let Some((uuid, _)) = person(&row.kind) {
                let who = GuiPlayerProfile::ById(uuid);
                // Someone without an account has the default skin.
                let drawn = if whole { draw.player_profile(&who, view) } else { Ok(()) };
                matches!(drawn, Err(e) if e != GuiPlayerProfileError::Pending)
                    .then(|| GuiEntity::kind("minecraft:mannequin".to_owned()))
            } else if row.kind.is_empty() {
                host.local_player()
                    .map(|me| GuiEntity::existing(me.entity()))
            } else {
                Some(GuiEntity::kind(row.kind.clone()))
            };
            if let Some(entity) = entity.filter(|_| whole) {
                let _ = draw.entity(&entity, view);
            }
            let mut name = row.title.clone();
            if draw.text_width(&name) > CELL[0] - 4.0 {
                while draw.text_width(&name) > CELL[0] - 8.0 && name.pop().is_some() {}
                name.push('…');
            }
            let at = [
                rect[0] + ((CELL[0] - draw.text_width(&name)) / 2.0).floor(),
                rect[1] + CELL[1] - 10.0,
            ];
            draw.text(&name, at, INK, true);
            draw.focus_target(rect, FocusKind::Row);
        }
        if most > 0.0 {
            let bar = (h * h / (h + most)).max(8.0);
            let top = y + (h - bar) * (self.scroll / most);
            draw.fill([x + w - 3.0, top, 2.0, bar], RIM);
        }
        let _ = draw.pop_clip();
    }

    fn choose(&self, nth: usize) -> Option<Choice> {
        let row = self.rows.get(*self.shown.get(nth)?)?;
        Some(Choice::Become(row.kind.clone()))
    }

    fn act(&mut self, outcome: Outcome) -> (Option<Choice>, bool) {
        let typed = self
            .widgets
            .text_field(self.field)
            .map(|field| field.value())
            .unwrap_or_default();
        if typed != self.query {
            self.query = typed.to_owned();
            self.filter();
        }
        (None, outcome.handled())
    }

    pub fn pressed(
        &mut self,
        host: &dyn ClientHost,
        at: [f32; 2],
        button: i32,
        modifiers: u32,
    ) -> (Option<Choice>, bool) {
        if button == 0 {
            if let Some(nth) = self.at(at) {
                return (self.choose(nth), true);
            }
            if !inside(self.panel, at) {
                return (Some(Choice::Close), true);
            }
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
        let line = CELL[1] + GAP;
        self.scroll = (self.scroll - notches as f32 * line).clamp(0.0, self.most_scroll());
    }

    pub fn key(
        &mut self,
        host: &dyn ClientHost,
        key: &str,
        modifiers: u32,
    ) -> (Option<Choice>, bool) {
        // Enter takes the first match.
        if matches!(key, "key.keyboard.enter" | "key.keyboard.keypad.enter") {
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
