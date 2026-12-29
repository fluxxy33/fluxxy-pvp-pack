//! Advancement Banners: a big animated banner for each advancement, in place of its toast.
//!
//! The game says which toast is about to show; the mod keeps the advancements and draws them
//! itself, one after the other.
mod rules;

use mod_api::text::TextContent;
use mod_api::*;
use rules::{Frame, Look, argb};
use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};

const ID: &str = "advancement_banners";
const DISCORD: &str = "https://discord.com/invite/K5HhUzF38W";
/// The most banners that wait; what comes after keeps its toast.
const WAITING: usize = 12;
const HEIGHT: f32 = 34.0;
const NAME: f32 = 1.5;

struct Banner {
    frame: Frame,
    label: String,
    name: String,
    icon: Option<ItemKey>,
    /// The time it opened, in milliseconds, once it has.
    since: Option<u64>,
}

/// The first one is on screen, the others wait.
static BANNERS: Mutex<VecDeque<Banner>> = Mutex::new(VecDeque::new());

fn lock() -> MutexGuard<'static, VecDeque<Banner>> {
    BANNERS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn key(text: &Text) -> Option<&str> {
    match &text.content {
        TextContent::Translatable { key, .. } => Some(key),
        _ => None,
    }
}

/// Seconds a banner of this kind stays: a challenge is worth a longer look.
fn length(host: &dyn ClientHost, frame: Frame) -> f32 {
    let seconds = host.setting_f64("seconds").unwrap_or(5.0) as f32;
    if frame == Frame::Challenge {
        seconds * 1.4
    } else {
        seconds
    }
}

/// Seconds since `since`.
fn age(host: &dyn ClientHost, since: u64) -> f32 {
    host.millis().saturating_sub(since) as f32 / 1000.0
}

/// A rectangle whose colour goes from `left` to `right`.
fn blend(draw: &mut dyn DrawContext, [x, y, w, h]: [f32; 4], left: u32, right: u32) {
    let at = |x, y, argb| GuiVertex { pos: [x, y], argb };
    let (a, b) = (at(x, y, left), at(x, y + h, left));
    let (c, d) = (at(x + w, y + h, right), at(x + w, y, right));
    draw.triangles(&[[a, b, c], [a, c, d]]);
}

fn paint(draw: &mut dyn DrawContext, banner: &Banner, look: Look, age: f32, top: f32) {
    let [screen, _] = draw.size();
    let color = banner.frame.color();
    let label = draw.text_width(&banner.label);
    let name = draw.text_width(&banner.name).max(1.0);
    // A long name gets smaller rather than leaving the screen.
    let most = (screen - 110.0).max(60.0);
    let scale = NAME.min(most / name);
    let words = label.max(name * scale);
    let icon_box = 40.0;
    let full = icon_box + words + 14.0;
    let wide = full * look.open;
    let middle = screen / 2.0;
    let (left, center) = (middle - wide / 2.0, top + HEIGHT / 2.0);

    if look.open > 0.0 {
        // Its two ends fade into the world.
        let end = 40.0 * look.open;
        for (from, w, a, b) in [
            (left - end, end, 0.0, 1.0),
            (left, wide, 1.0, 1.0),
            (left + wide, end, 1.0, 0.0),
        ] {
            let dark = |a: f32| argb(0x08_0810, a * 0.72);
            blend(draw, [from, top, w, HEIGHT], dark(a), dark(b));
            for y in [top, top + HEIGHT - 1.0] {
                blend(draw, [from, y, w, 1.0], argb(color, a), argb(color, b));
            }
        }
        // A glint crosses it once open.
        let sweep = (age - 0.9) / 0.6;
        if (0.0..1.0).contains(&sweep) && draw.push_clip([left, top, wide, HEIGHT]).is_ok() {
            let x = left - 40.0 + (wide + 40.0) * sweep;
            let bright = argb(0xFF_FFFF, 0.28);
            blend(draw, [x, top, 20.0, HEIGHT], argb(0xFF_FFFF, 0.0), bright);
            blend(
                draw,
                [x + 20.0, top, 20.0, HEIGHT],
                bright,
                argb(0xFF_FFFF, 0.0),
            );
            let _ = draw.pop_clip();
        }
    }
    if banner.frame == Frame::Challenge {
        for i in 0..26 {
            let ([x, y], light) = rules::spark(i, age);
            let size = 1.0 + (i % 3) as f32 * 0.5;
            let at = [
                middle + x * full * 0.6 * look.open,
                center + y * HEIGHT * 0.7,
            ];
            let spark = argb(color, light * look.open);
            draw.fill([at[0], at[1], size, size], spark);
        }
    }

    // The icon is there first, in the middle, and makes room for the words.
    let x = middle + (left + icon_box / 2.0 - middle) * look.open;
    let size = 39.0 * look.icon;
    if size > 1.0 {
        let glow = size * 0.95;
        let light = argb(color, 0.28 * look.icon.min(1.0));
        let dim = argb(color, 0.0);
        let corners = [[-1.0, 0.0], [-0.7, -0.7], [0.0, -1.0], [0.7, -0.7]];
        let corners = corners.into_iter().chain(corners.map(|[x, y]| [-x, -y]));
        let ring: Vec<[f32; 2]> = corners
            .map(|[a, b]| [x + a * glow, center + b * glow])
            .collect();
        let rays: Vec<[GuiVertex; 3]> = (0..ring.len())
            .map(|i| {
                let at = |pos, argb| GuiVertex { pos, argb };
                let next = ring[(i + 1) % ring.len()];
                [at([x, center], light), at(ring[i], dim), at(next, dim)]
            })
            .collect();
        draw.triangles(&rays);
        let frame = [x - size / 2.0, center - size / 2.0, size, size];
        draw.sprite(banner.frame.sprite(), [0.0, 0.0, 26.0, 26.0], frame, None);
        if let Some(icon) = banner.icon {
            let size = size * 16.0 / 26.0;
            draw.item(icon, [x - size / 2.0, center - size / 2.0], size);
        }
    }
    // The game draws text of next to no alpha as opaque.
    if look.text > 0.05 {
        let from = left + icon_box + 4.0;
        draw.text(
            &banner.label,
            [from, top + 6.0],
            argb(color, look.text),
            true,
        );
        let white = argb(0xFF_FFFF, look.text);
        draw.text_scaled(&banner.name, [from, top + 17.0], white, true, scale);
    }
}

#[derive(Default)]
struct AdvancementBanners;

#[mod_api::horizon_mod]
impl Hooks for AdvancementBanners {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let label = |key: &str| format!("{ID}.setting.{key}");
        let open = [label("discord.open"), label("discord.open")];
        for setting in [
            SettingSpec::range("seconds", label("seconds"), 3.0, 10.0, 0.5, 5.0),
            SettingSpec::range("height", label("height"), 0.0, 80.0, 5.0, 10.0),
            SettingSpec::toggle("sound", label("sound"), true),
            // Either choice opens it: settings have no buttons.
            SettingSpec::choice("discord", label("discord"), open, 0),
        ] {
            let about = format!("{}.tooltip", setting.label);
            // A refused setting keeps its default.
            let _ = r.register_setting(setting.tooltip(about));
        }
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut SettingChangedEvent<'_>) {
        if event.key == "discord" {
            host.open_url(DISCORD);
        }
    }

    fn client_player_logging_in(&self, _: &mut dyn ClientHost, _: &mut ClientPlayerLoggingInEvent) {
        lock().clear();
    }

    /// Takes an advancement's toast over. One it can't show stays the game's.
    fn toast_add(&self, host: &dyn ClientHost, event: &mut ToastAddEvent<'_>) -> Flow {
        if event.kind != ToastKind::Advancement || !host.on(ID) {
            return Flow::Continue;
        }
        let Some(description) = event.description.as_ref() else {
            return Flow::Continue;
        };
        let (Ok(label), Ok(name)) = (host.text_string(event.title), host.text_string(description))
        else {
            return Flow::Continue;
        };
        let frame = Frame::from_key(key(event.title));
        let item = key(description).and_then(rules::icon);
        let item = Identifier::parse(&format!("minecraft:{}", item.unwrap_or(frame.icon())));
        let mut banners = lock();
        if banners.len() >= WAITING {
            return Flow::Continue;
        }
        banners.push_back(Banner {
            frame,
            label,
            name,
            icon: item.ok().and_then(|id| host.item_key(&id)),
            since: None,
        });
        Flow::Cancel
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        let opened = {
            let mut banners = lock();
            let over = banners.front().is_some_and(|banner| {
                let since = banner.since.map(|since| age(&*host, since));
                since.is_some_and(|age| age >= length(&*host, banner.frame))
            });
            if over {
                banners.pop_front();
            }
            match banners.front_mut() {
                Some(banner) if banner.since.is_none() => {
                    banner.since = Some(host.millis());
                    Some(banner.frame)
                }
                _ => None,
            }
        };
        let Some(frame) = opened else {
            return;
        };
        if host.setting_bool("sound").unwrap_or(true) {
            let sound = match frame {
                Frame::Challenge => "minecraft:ui.toast.challenge_complete",
                _ => "minecraft:entity.player.levelup",
            };
            let _ = host.play_local_sound(&SoundPlay::ui(sound).with_volume(0.6), 0);
        }
    }

    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        let banners = lock();
        let Some(banner) = banners.front() else {
            return;
        };
        let Some(since) = banner.since else {
            return;
        };
        let age = age(host, since);
        let Some(look) = rules::look(age, length(host, banner.frame)) else {
            return;
        };
        let top = host.setting_f64("height").unwrap_or(10.0) as f32;
        paint(&mut *event.draw, banner, look, age, top);
    }
}
