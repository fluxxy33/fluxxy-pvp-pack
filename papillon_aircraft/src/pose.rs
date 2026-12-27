//! Where the 3D models go: 3x4 row-major matrices.

/// The models are made this many times smaller than the plane: a model file reaches 3 blocks at most.
/// `tools/draw_art.py` has the same number.
const SHRUNK: f32 = 4.0;
/// The plane pitches and rolls about its pilot, in blocks above its wheels.
const SEAT: f32 = 1.0;

use crate::rules::Craft;

/// What turns on `craft`: about which axis (0 x, 1 y, 2 z), and a point of it in blocks.
fn hub(craft: Craft) -> (usize, [f32; 3]) {
    match craft {
        Craft::Gyrocopter => (1, [0.0, 0.0, -11.5 / 16.0]),
        _ => (2, [0.0, 13.0 / 16.0, 0.0]),
    }
}

type Pose = [f32; 12];

fn times(a: Pose, b: Pose) -> Pose {
    std::array::from_fn(|i| {
        let (row, column) = (i / 4 * 4, i % 4);
        let moved = if column == 3 { a[row + 3] } else { 0.0 };
        (0..3).map(|k| a[row + k] * b[k * 4 + column]).sum::<f32>() + moved
    })
}

fn shift(x: f32, y: f32, z: f32) -> Pose {
    [1.0, 0.0, 0.0, x, 0.0, 1.0, 0.0, y, 0.0, 0.0, 1.0, z]
}

/// A turn of `degrees` about the axis `axis` (0 x, 1 y, 2 z).
fn turned(axis: usize, degrees: f32) -> Pose {
    let (s, c) = degrees.to_radians().sin_cos();
    match axis {
        0 => [1.0, 0.0, 0.0, 0.0, 0.0, c, -s, 0.0, 0.0, s, c, 0.0],
        1 => [c, 0.0, s, 0.0, 0.0, 1.0, 0.0, 0.0, -s, 0.0, c, 0.0],
        _ => [c, -s, 0.0, 0.0, s, c, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
    }
}

/// The model of `craft` and of what turns on it, from the ground under the pilot.
pub fn plane(craft: Craft, yaw: f32, pitch: f32, roll: f32, blades: f32) -> [Pose; 2] {
    let model = [
        SHRUNK,
        0.0,
        0.0,
        -SHRUNK / 2.0, //
        0.0,
        SHRUNK,
        0.0,
        0.0, //
        0.0,
        0.0,
        SHRUNK,
        -SHRUNK / 2.0,
    ];
    let stands = [
        turned(1, -yaw),
        turned(0, pitch),
        turned(2, roll),
        shift(0.0, -SEAT, 0.0),
    ]
    .into_iter()
    .fold(shift(0.0, SEAT, 0.0), times);
    let (axis, [x, y, z]) = hub(craft);
    let spun = [shift(x, y, z), turned(axis, blades), shift(-x, -y, -z)]
        .into_iter()
        .fold(stands, times);
    [times(stands, model), times(spun, model)]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where the model file's point (in its own 16ths of a block) ends up.
    fn at(pose: Pose, p: [f32; 3]) -> [f32; 3] {
        [0, 4, 8].map(|row| {
            let v = (0..3).map(|k| pose[row + k] * p[k] / 16.0).sum::<f32>() + pose[row + 3];
            (v * 100.0).round() / 100.0
        })
    }

    #[test]
    fn the_nose_points_where_the_plane_flies() {
        // 2 blocks ahead of the pilot, at the seat's height: 8 + 32 / 4 and 16 / 4 in the file.
        let nose = [8.0, 4.0, 16.0];
        assert_eq!(
            at(plane(Craft::Biplane, 0.0, 0.0, 0.0, 0.0)[0], nose),
            [0.0, 1.0, 2.0]
        );
        // Yaw 90 is west, pitch 90 down.
        assert_eq!(
            at(plane(Craft::Biplane, 90.0, 0.0, 0.0, 0.0)[0], nose),
            [-2.0, 1.0, 0.0]
        );
        assert_eq!(
            at(plane(Craft::Biplane, 0.0, 90.0, 0.0, 0.0)[0], nose),
            [0.0, -1.0, 0.0]
        );
        // Leaning right puts the right wing (west, flying south) down.
        assert_eq!(
            at(
                plane(Craft::Biplane, 0.0, 0.0, 90.0, 0.0)[0],
                [0.0, 4.0, 8.0]
            ),
            [0.0, -1.0, 0.0]
        );
        // The propeller turns about its hub, which stays.
        let blades = plane(Craft::Biplane, 0.0, 0.0, 0.0, 90.0)[1];
        assert_eq!(at(blades, [8.0, 3.25, 16.0]), [0.0, 0.81, 2.0]);
        assert_eq!(at(blades, [8.0, 7.25, 16.0]), [-1.0, 0.81, 2.0]);
    }

    #[test]
    fn a_rotor_turns_flat_over_its_mast() {
        let rotor = |blades| plane(Craft::Gyrocopter, 0.0, 0.0, 0.0, blades)[1];
        // The mast stands 11.5 sixteenths behind the pilot: 8 - 11.5 / 4 in the file.
        let (mast, tip) = ([8.0, 12.0, 5.125], [22.0, 12.0, 5.125]);
        assert_eq!(at(rotor(90.0), mast), at(rotor(0.0), mast));
        let [x, y, z] = at(rotor(90.0), tip);
        assert_eq!((x, y), (0.0, 3.0));
        assert!((z.abs() - 3.5).abs() < 0.75, "{z}");
    }
}
