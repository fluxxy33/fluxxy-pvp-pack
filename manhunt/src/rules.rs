//! Who runs, who hunts and who has won, without the game.
use std::collections::BTreeMap;

pub type V3 = [f64; 3];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Idle,
    /// The hunters wait: ticks left.
    Wait(u32),
    /// Ticks since they were let go.
    Hunt(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Winner {
    Runners,
    Hunters,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Whole seconds left to wait.
    Soon(u32),
    Go,
    Over(Winner),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Death {
    /// Not a runner's, or no hunt is on.
    Nothing,
    /// Lives left.
    Lost(u32),
    Caught,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Game {
    pub phase: Phase,
    /// The runners and their lives. All others hunt.
    pub runners: BTreeMap<u128, u32>,
    /// How many hunters the game plays.
    pub bots: u32,
}

impl Game {
    /// Starts a hunt; refused without a runner.
    pub fn start(&mut self, wait: u32, lives: u32, bots: u32) -> bool {
        if self.runners.is_empty() {
            return false;
        }
        for left in self.runners.values_mut() {
            *left = lives.max(1);
        }
        self.bots = bots;
        self.phase = Phase::Wait(wait * 20 + 1);
        true
    }

    pub const fn is_on(&self) -> bool {
        !matches!(self.phase, Phase::Idle)
    }

    pub fn runs(&self, player: u128) -> bool {
        self.runners.contains_key(&player)
    }

    /// One tick; `survive` is how long the runners must last, 0 for no end.
    pub fn tick(&mut self, survive: u32) -> Option<Event> {
        match &mut self.phase {
            Phase::Idle => None,
            Phase::Wait(left) => {
                *left = left.saturating_sub(1);
                if *left == 0 {
                    self.phase = Phase::Hunt(0);
                    return Some(Event::Go);
                }
                left.is_multiple_of(20).then_some(Event::Soon(*left / 20))
            }
            Phase::Hunt(ticks) => {
                *ticks = ticks.saturating_add(1);
                (survive > 0 && *ticks >= survive).then(|| self.over(Winner::Runners))
            }
        }
    }

    pub fn over(&mut self, winner: Winner) -> Event {
        self.phase = Phase::Idle;
        Event::Over(winner)
    }

    /// A player died: a runner out of lives joins the hunters.
    pub fn died(&mut self, player: u128) -> Death {
        if !self.is_on() {
            return Death::Nothing;
        }
        let Some(left) = self.runners.get_mut(&player) else {
            return Death::Nothing;
        };
        *left = left.saturating_sub(1);
        if *left > 0 {
            return Death::Lost(*left);
        }
        self.runners.remove(&player);
        Death::Caught
    }

    /// As one line a field, to be taken up again when the world opens.
    pub fn write(&self) -> String {
        let phase = match self.phase {
            Phase::Idle => "idle 0".to_owned(),
            Phase::Wait(left) => format!("wait {left}"),
            Phase::Hunt(ticks) => format!("hunt {ticks}"),
        };
        let mut text = format!("{phase}\nbots {}\n", self.bots);
        for (uuid, lives) in &self.runners {
            text.push_str(&format!("{uuid:032x} {lives}\n"));
        }
        text
    }

    /// Lines it can't read are left out.
    pub fn read(text: &str) -> Self {
        let mut game = Self::default();
        for (key, value) in text.lines().filter_map(|line| line.split_once(' ')) {
            let Ok(value) = value.parse::<u32>() else {
                continue;
            };
            match key {
                "idle" => game.phase = Phase::Idle,
                "wait" => game.phase = Phase::Wait(value),
                "hunt" => game.phase = Phase::Hunt(value),
                "bots" => game.bots = value.min(MOST_BOTS),
                _ => {
                    if let Ok(uuid) = u128::from_str_radix(key, 16) {
                        game.runners.insert(uuid, value.max(1));
                    }
                }
            }
        }
        if game.runners.is_empty() {
            game.phase = Phase::Idle;
        }
        game
    }
}

pub const MOST_BOTS: u32 = 10;

/// `1:02:03`, or `2:03` in the first hour.
pub fn clock(ticks: u32) -> String {
    let seconds = ticks / 20;
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// What the game's hunters hold, and the points of armour they have, after this long: they gather
/// as players would.
pub const fn gear(ticks: u32) -> (&'static str, f64) {
    match ticks / 1200 {
        0..=3 => ("minecraft:stone_sword", 3.0),
        4..=11 => ("minecraft:iron_sword", 8.0),
        12..=29 => ("minecraft:iron_sword", 15.0),
        _ => ("minecraft:diamond_sword", 20.0),
    }
}

pub fn distance([a, b, c]: V3, [x, y, z]: V3) -> f64 {
    (a - x).hypot(b - y).hypot(c - z)
}

/// The nearest of `spots` to `me`.
pub fn nearest<T: Copy>(me: V3, spots: &[(T, V3)]) -> Option<(T, V3, f64)> {
    spots
        .iter()
        .map(|(who, at)| (*who, *at, distance(me, *at)))
        .min_by(|a, b| a.2.total_cmp(&b.2))
}

/// What a hunter the game plays does when it gets nowhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Work {
    /// The blocks to break, the first solid one at a time.
    Dig([[i32; 3]; 3]),
    /// Stand on a block put under it; what is above its head goes first.
    Climb([i32; 3]),
}

/// From `me` to `prey`, both the blocks their feet are in.
pub fn work(me: [i32; 3], prey: [i32; 3]) -> Work {
    let [x, y, z] = me;
    let (dx, dy, dz) = (prey[0] - x, prey[1] - y, prey[2] - z);
    let near = dx.abs().max(dz.abs()) <= 3;
    if dy >= 2 && near {
        return Work::Climb([x, y + 2, z]);
    }
    if dy <= -2 && near {
        return Work::Dig([[x, y - 1, z]; 3]);
    }
    let (sx, sz) = if dx.abs() >= dz.abs() {
        (dx.signum(), 0)
    } else {
        (0, dz.signum())
    };
    let (ax, az) = (x + sx, z + sz);
    // Up a step when it has to climb, down one when it has to go down.
    match dy.signum() {
        1 => Work::Dig([[x, y + 2, z], [ax, y + 2, az], [ax, y + 1, az]]),
        -1 => Work::Dig([[ax, y + 1, az], [ax, y, az], [ax, y - 1, az]]),
        _ => Work::Dig([[ax, y + 1, az], [ax, y, az], [ax, y, az]]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(lives: u32) -> Game {
        let mut game = Game::default();
        game.runners.insert(7, 1);
        assert!(game.start(2, lives, 3));
        game
    }

    #[test]
    fn hunters_wait_then_go() {
        let mut game = game(1);
        let events: Vec<_> = (0..60).filter_map(|_| game.tick(0)).collect();
        assert_eq!(events, [Event::Soon(2), Event::Soon(1), Event::Go]);
        assert_eq!(game.phase, Phase::Hunt(19));
    }

    #[test]
    fn nobody_runs_nothing_starts() {
        assert!(!Game::default().start(2, 1, 0));
    }

    #[test]
    fn a_runner_out_of_lives_joins_the_hunters() {
        let mut game = game(2);
        assert_eq!(game.died(8), Death::Nothing);
        assert_eq!(game.died(7), Death::Lost(1));
        assert_eq!(game.died(7), Death::Caught);
        assert!(!game.runs(7));
        assert_eq!(game.died(7), Death::Nothing);
    }

    #[test]
    fn lasting_long_enough_wins() {
        let mut game = game(1);
        game.phase = Phase::Hunt(98);
        assert_eq!(game.tick(100), None);
        assert_eq!(game.tick(100), Some(Event::Over(Winner::Runners)));
        assert!(!game.is_on());
        assert_eq!(game.tick(100), None);
    }

    #[test]
    fn a_hunt_goes_on_after_the_world_was_closed() {
        let mut game = game(3);
        game.runners.insert(u128::MAX, 2);
        game.phase = Phase::Hunt(1234);
        assert_eq!(Game::read(&game.write()), game);
        assert_eq!(Game::read("hunt 5\nnonsense\n"), Game::default());
        assert_eq!(Game::read("bots 999\n").bots, 10);
    }

    #[test]
    fn times_read_as_a_clock() {
        assert_eq!(clock(0), "0:00");
        assert_eq!(clock(20 * 754), "12:34");
        assert_eq!(clock(20 * 3723), "1:02:03");
    }

    #[test]
    fn the_nearest_is_tracked() {
        let spots = [('a', [10.0, 0.0, 0.0]), ('b', [0.0, 3.0, 4.0])];
        assert_eq!(
            nearest([0.0; 3], &spots),
            Some(('b', [0.0, 3.0, 4.0], 5.0))
        );
        assert_eq!(nearest::<char>([0.0; 3], &[]), None);
    }

    #[test]
    fn stuck_hunters_dig_and_climb_toward_the_runner() {
        // Straight ahead, along the longer way.
        assert_eq!(
            work([0, 64, 0], [9, 64, -4]),
            Work::Dig([[1, 65, 0], [1, 64, 0], [1, 64, 0]])
        );
        // On a pillar above, and in a hole below.
        assert_eq!(work([0, 64, 0], [1, 70, 0]), Work::Climb([0, 66, 0]));
        assert_eq!(work([0, 64, 0], [1, 60, 0]), Work::Dig([[0, 63, 0]; 3]));
        // Stairs up to a far one.
        assert_eq!(
            work([0, 64, 0], [0, 70, 20]),
            Work::Dig([[0, 66, 0], [0, 66, 1], [0, 65, 1]])
        );
    }
}
