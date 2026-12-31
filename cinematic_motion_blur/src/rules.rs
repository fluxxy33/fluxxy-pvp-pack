//! What to blur, in numbers: no game here.

/// How long the picture is exposed at full strength, in seconds: what turns by in it is one streak.
const EXPOSURE: f32 = 1.0 / 30.0;
/// How long a trail takes to fade to a third at full strength, in seconds.
const TRAIL: f32 = 0.09;
/// A turn of more than this in one frame, in degrees, is a teleport and not a movement.
const CUT: f32 = 75.0;
/// The longest streak, in radians.
const LONGEST: f32 = 0.35;

/// How the view turned during one exposure: the axis in the camera's own space (+x right, +y up,
/// looking down -z), as long as the angle in radians. None when it hardly moved.
///
/// `before` and `now` are yaw and pitch in degrees, `frame` the seconds between them.
pub fn turn(before: [f32; 2], now: [f32; 2], frame: f32, strength: f32) -> Option<[f32; 3]> {
    let yaw = (now[0] - before[0] + 180.0).rem_euclid(360.0) - 180.0;
    let pitch = now[1] - before[1];
    if !(yaw.abs() < CUT && pitch.abs() < CUT && frame > 0.0) {
        return None;
    }
    let part = (strength * EXPOSURE / frame).to_radians();
    let (sin, cos) = now[1].to_radians().sin_cos();
    let axis = [-pitch * part, -yaw * part * cos, -yaw * part * sin];
    let angle = axis.iter().map(|v| v * v).sum::<f32>().sqrt();
    // Under a tenth of a pixel on the largest screens nothing would show.
    (angle > 1e-4).then(|| axis.map(|v| v * (LONGEST / angle).min(1.0)))
}

/// How much of the picture before stays in this one, `frame` seconds later.
pub fn trail(frame: f32, strength: f32) -> f32 {
    if strength <= 0.0 {
        return 0.0;
    }
    (-frame / (TRAIL * strength)).exp().min(0.95)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn length(axis: [f32; 3]) -> f32 {
        axis.iter().map(|v| v * v).sum::<f32>().sqrt()
    }

    #[test]
    fn a_turn_blurs_the_same_at_any_frame_rate() {
        // 90 degrees a second: at full strength, 3 degrees in one exposure.
        let slow = turn([0.0, 0.0], [3.0, 0.0], 1.0 / 30.0, 1.0).unwrap();
        let fast = turn([0.0, 0.0], [0.375, 0.0], 1.0 / 240.0, 1.0).unwrap();
        assert!((length(slow) - 0.05236).abs() < 1e-4);
        assert!((length(fast) - 0.05236).abs() < 1e-4);
    }

    #[test]
    fn the_axis_follows_the_view() {
        // Level, a turn is about the screen's vertical; looking straight down, about its centre.
        let level = turn([0.0, 0.0], [2.0, 0.0], 0.02, 1.0).unwrap();
        assert!(level[1].abs() > 0.05 && level[0] == 0.0 && level[2].abs() < 1e-6);
        let down = turn([0.0, 90.0], [2.0, 90.0], 0.02, 1.0).unwrap();
        assert!(down[2].abs() > 0.05 && down[1].abs() < 1e-6);
    }

    #[test]
    fn a_full_circle_is_a_step_and_a_jump_is_a_cut() {
        assert!(turn([179.0, 0.0], [-179.0, 0.0], 0.02, 1.0).is_some_and(|a| length(a) < 0.1));
        assert_eq!(turn([0.0, 0.0], [120.0, 0.0], 0.02, 1.0), None);
        assert_eq!(turn([10.0, 5.0], [10.0, 5.0], 0.02, 1.0), None);
        assert_eq!(turn([0.0, 0.0], [5.0, 0.0], 0.0, 1.0), None);
    }

    #[test]
    fn a_trail_fades_as_fast_at_any_frame_rate() {
        let slow = trail(1.0 / 60.0, 0.5);
        let fast = trail(1.0 / 240.0, 0.5).powi(4);
        assert!((slow - fast).abs() < 1e-4 && slow > 0.6 && slow < 0.8);
        assert_eq!(trail(0.01, 0.0), 0.0);
    }
}
