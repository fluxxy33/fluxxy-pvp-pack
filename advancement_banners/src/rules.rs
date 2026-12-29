//! What a banner shows and how it moves: no game types here.

/// Seconds a banner takes to open, and to close.
const OPEN: f32 = 0.7;
const CLOSE: f32 = 0.45;

/// The kinds of advancement, as the game's toasts tell them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Frame {
    Task,
    Goal,
    Challenge,
}

impl Frame {
    /// From the key of the toast's title; a server's own title counts as a task.
    pub fn from_key(key: Option<&str>) -> Self {
        match key {
            Some("advancements.toast.goal") => Self::Goal,
            Some("advancements.toast.challenge") => Self::Challenge,
            _ => Self::Task,
        }
    }

    pub fn sprite(self) -> &'static str {
        match self {
            Self::Task => "advancements/task_frame_obtained",
            Self::Goal => "advancements/goal_frame_obtained",
            Self::Challenge => "advancements/challenge_frame_obtained",
        }
    }

    pub fn color(self) -> u32 {
        match self {
            Self::Task => 0xFF_D75E,
            Self::Goal => 0x5E_E0FF,
            Self::Challenge => 0xE0_7BFF,
        }
    }

    /// What it shows where the advancement's own icon isn't known.
    pub fn icon(self) -> &'static str {
        match self {
            Self::Task => "book",
            Self::Goal => "gold_ingot",
            Self::Challenge => "nether_star",
        }
    }
}

/// The item the game shows for the advancement its title `key` names: a client is not told.
pub fn icon(key: &str) -> Option<&'static str> {
    let name = key.strip_prefix("advancements.")?.strip_suffix(".title")?;
    include_str!("../data/advancement_banners/icons.txt")
        .lines()
        .filter_map(|line| line.split_once(' '))
        .find_map(|(advancement, item)| (advancement == name).then_some(item))
}

/// A banner's look at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// The icon's size, 1 at rest; it overshoots as it pops.
    pub icon: f32,
    /// How far the banner is open, 0 to 1.
    pub open: f32,
    /// How visible the text is, 0 to 1.
    pub text: f32,
}

fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// The look `age` seconds after it came, of a banner that lasts `length`; none once it is over.
pub fn look(age: f32, length: f32) -> Option<Look> {
    if !(0.0..length).contains(&age) {
        return None;
    }
    let left = length - age;
    if left < CLOSE {
        let t = left / CLOSE;
        return Some(Look {
            icon: ease(t * 2.0),
            open: ease(t * 1.5 - 0.5),
            text: (t * 3.0 - 2.0).clamp(0.0, 1.0),
        });
    }
    let t = (age / OPEN).min(1.0);
    let pop = (t / 0.45).min(1.0) - 1.0;
    Some(Look {
        // Past its size and back, as a spring.
        icon: 1.0 + 2.7 * pop.powi(3) + 1.7 * pop.powi(2),
        open: ease((t - 0.3) / 0.7),
        text: ((t - 0.6) / 0.4).clamp(0.0, 1.0),
    })
}

/// `color` (RGB) at `alpha`, 0 to 1.
pub fn argb(color: u32, alpha: f32) -> u32 {
    ((alpha.clamp(0.0, 1.0) * 255.0).round() as u32) << 24 | color
}

/// Where spark `i` is after `age` seconds, from the banner's middle and as parts of its half
/// size, and how bright it is.
pub fn spark(i: u32, age: f32) -> ([f32; 2], f32) {
    // The golden ratio spreads them evenly without a random number.
    let spread = (i as f32 * 0.618_034).fract();
    let life = (age * (0.45 + spread * 0.4) + i as f32 * 0.37).fract();
    let x = spread * 2.0 - 1.0 + (age * 2.0 + i as f32).sin() * 0.03;
    let y = 0.9 - life * 2.4;
    ([x, y], (life * std::f32::consts::PI).sin())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_banner_opens_stays_and_closes() {
        assert_eq!(look(-0.1, 5.0), None);
        assert_eq!(look(5.0, 5.0), None);
        let start = look(0.0, 5.0).unwrap();
        assert!(start.icon.abs() < 1e-4 && start.open == 0.0 && start.text == 0.0);
        let rest = look(2.5, 5.0).unwrap();
        assert!(
            [rest.icon, rest.open, rest.text]
                .iter()
                .all(|v| (v - 1.0).abs() < 1e-4)
        );
        let end = look(4.999, 5.0).unwrap();
        assert!(end.icon < 0.05 && end.open == 0.0 && end.text == 0.0);
        let most = (0..70).map(|i| look(i as f32 / 100.0, 5.0).unwrap().icon);
        let most = most.fold(0.0, f32::max);
        assert!(most > 1.05 && most < 1.4, "{most}");
    }

    #[test]
    fn closing_starts_from_the_open_banner() {
        let before = look(5.0 - CLOSE - 1e-4, 5.0).unwrap();
        let after = look(5.0 - CLOSE + 1e-4, 5.0).unwrap();
        for (a, b) in [
            (before.icon, after.icon),
            (before.open, after.open),
            (before.text, after.text),
        ] {
            assert!((a - b).abs() < 0.01);
        }
    }

    #[test]
    fn icons_and_frames_are_the_games() {
        assert_eq!(
            icon("advancements.story.mine_diamond.title"),
            Some("diamond")
        );
        assert_eq!(icon("advancements.end.elytra.title"), Some("elytra"));
        assert_eq!(icon("advancements.some_mod.thing.title"), None);
        assert_eq!(icon("A name of the server's own"), None);
        let frame = |kind| Frame::from_key(Some(kind));
        assert_eq!(frame("advancements.toast.challenge"), Frame::Challenge);
        assert_eq!(frame("advancements.toast.goal"), Frame::Goal);
        assert_eq!(frame("advancements.toast.task"), Frame::Task);
        assert_eq!(Frame::from_key(None), Frame::Task);
    }

    #[test]
    fn sparks_stay_near_the_banner() {
        for i in 0..30 {
            for t in 0..100 {
                let ([x, y], light) = spark(i, t as f32 / 10.0);
                assert!(x.abs() < 1.1 && (-1.6..1.0).contains(&y));
                assert!((-0.01..=1.0).contains(&light));
            }
        }
    }
}
