//! Its body: a model made here, posed by what it is doing.
use crate::ID;
use mod_api::{
    BlockEntityDrawContext, CubeListBuilder, EntityRenderState, EntityRenderer, EntityRenderers,
    LayerDefinition, MeshDefinition, ModelPart, PartPose, Pose,
};
use std::collections::BTreeMap;
use std::f32::consts::{FRAC_PI_2, PI};
use std::sync::{Arc, Mutex, PoisonError};

/// The pose the server gives it in a chase: one its kind has no other use for.
pub const HUNTING: Pose = Pose::Roaring;

/// The model's height is 3 blocks; the box that hits walls is lower, as it stoops.
const SIZE: f32 = 1.0;

/// (name, parent, joint, boxes as [u, v, x, y, z, width, height, depth])
type Piece = (&'static str, &'static str, [f32; 3], &'static [[f32; 8]]);

/// In texels, y down, feet at 24, facing -z, as the game's own models are.
#[rustfmt::skip]
const PIECES: [Piece; 17] = [
    ("hips", "", [0.0, 0.0, 0.0], &[[0.0, 40.0, -3.0, -2.0, -1.5, 6.0, 3.0, 3.0]]),
    ("chest", "hips", [0.0, -2.0, 0.0], &[[0.0, 16.0, -4.0, -13.0, -2.0, 8.0, 13.0, 4.0], [24.0, 16.0, -1.0, -14.0, 1.5, 2.0, 13.0, 2.0]]),
    ("neck", "chest", [0.0, -12.5, -0.5], &[[32.0, 16.0, -1.0, -5.0, -1.0, 2.0, 5.0, 2.0]]),
    ("head", "neck", [0.0, -4.0, 0.0], &[[0.0, 0.0, -3.5, -8.0, -4.0, 7.0, 8.0, 7.0]]),
    ("jaw", "head", [0.0, -1.0, 2.0], &[[28.0, 0.0, -3.0, 0.0, -5.5, 6.0, 3.0, 6.0]]),
    ("eyes", "head", [0.0, 0.0, 0.0], &[[28.0, 10.0, -2.5, -5.5, -4.1, 1.0, 1.0, 0.0], [28.0, 10.0, 1.5, -5.5, -4.1, 1.0, 1.0, 0.0]]),
    ("right_arm", "chest", [-5.0, -11.5, 0.0], &[[40.0, 16.0, -1.0, -1.0, -1.0, 2.0, 14.0, 2.0]]),
    ("right_fore", "right_arm", [0.0, 12.5, 0.0], &[[48.0, 16.0, -1.0, 0.0, -1.0, 2.0, 14.0, 2.0]]),
    ("right_hand", "right_fore", [0.0, 14.0, 0.0], &[[56.0, 16.0, -1.5, 0.0, -1.5, 1.0, 6.0, 1.0], [56.0, 16.0, 0.5, 0.0, -1.5, 1.0, 6.0, 1.0], [56.0, 16.0, -0.5, 0.0, 0.5, 1.0, 5.0, 1.0]]),
    ("left_arm", "chest", [5.0, -11.5, 0.0], &[[40.0, 16.0, -1.0, -1.0, -1.0, 2.0, 14.0, 2.0]]),
    ("left_fore", "left_arm", [0.0, 12.5, 0.0], &[[48.0, 16.0, -1.0, 0.0, -1.0, 2.0, 14.0, 2.0]]),
    ("left_hand", "left_fore", [0.0, 14.0, 0.0], &[[56.0, 16.0, -1.5, 0.0, -1.5, 1.0, 6.0, 1.0], [56.0, 16.0, 0.5, 0.0, -1.5, 1.0, 6.0, 1.0], [56.0, 16.0, -0.5, 0.0, 0.5, 1.0, 5.0, 1.0]]),
    ("right_leg", "hips", [-2.0, 1.0, 0.0], &[[20.0, 40.0, -1.0, 0.0, -1.0, 2.0, 12.0, 2.0]]),
    ("right_shin", "right_leg", [0.0, 11.5, 0.0], &[[28.0, 40.0, -1.0, 0.0, -1.0, 2.0, 12.0, 2.0], [36.0, 40.0, -1.0, 11.0, -4.0, 2.0, 1.0, 4.0]]),
    ("left_leg", "hips", [2.0, 1.0, 0.0], &[[20.0, 40.0, -1.0, 0.0, -1.0, 2.0, 12.0, 2.0]]),
    ("left_shin", "left_leg", [0.0, 11.5, 0.0], &[[28.0, 40.0, -1.0, 0.0, -1.0, 2.0, 12.0, 2.0], [36.0, 40.0, -1.0, 11.0, -4.0, 2.0, 1.0, 4.0]]),
    ("ribs", "chest", [0.0, -6.0, -2.1], &[[0.0, 52.0, -3.5, -6.0, 0.0, 7.0, 9.0, 0.0]]),
];

fn build(only: impl Fn(&str) -> bool) -> ModelPart {
    let mut mesh = MeshDefinition::new();
    let mut ids = BTreeMap::new();
    for (name, parent, [x, y, z], boxes) in PIECES {
        let mut cubes = CubeListBuilder::create();
        for [u, v, x, y, z, w, h, d] in boxes.iter().filter(|_| only(name)) {
            cubes = cubes
                .tex_offs(*u as i32, *v as i32)
                .add_box([*x, *y, *z], [*w, *h, *d]);
        }
        let parent = ids.get(parent).copied().unwrap_or_else(|| mesh.root());
        ids.insert(
            name,
            mesh.add_or_replace_child(parent, name, cubes, PartPose::offset(x, y, z)),
        );
    }
    LayerDefinition::create(mesh, 64, 64).bake_root()
}

/// What it is seen doing, from its pose and its pace.
#[derive(Clone, Copy)]
struct Now {
    age: f32,
    walked: f32,
    pace: f32,
    look: [f32; 2],
    /// 0 stands, 1 runs at you.
    hunts: f32,
}

/// Turns of the joints, in radians, and how much the hips come down.
fn joints(name: &str, now: Now) -> [f32; 3] {
    let Now {
        age,
        walked,
        pace,
        look,
        hunts,
    } = now;
    let calm = 1.0 - hunts;
    let gait = walked * 0.55;
    let side = if name.starts_with("left") { 0.0 } else { PI };
    let step = (gait + side).cos() * pace;
    let lift = (gait + side).sin().max(0.0) * pace;
    let breathes = (age * 0.09).sin();
    // Now and then the head snaps aside.
    let twitch = if (age * 0.021).sin() > 0.94 {
        (age * 1.9).sin() * 0.28
    } else {
        0.0
    };
    match name
        .trim_start_matches("left_")
        .trim_start_matches("right_")
    {
        "hips" => [0.25 * calm + 0.75 * hunts, 0.0, (gait).sin() * 0.05 * pace],
        "chest" => [
            0.22 + 0.02 * breathes + 0.15 * hunts,
            (gait).cos() * 0.12 * pace,
            0.0,
        ],
        "neck" => [0.35 - 0.75 * hunts, 0.0, 0.0],
        "head" => [
            -0.75 * calm - 0.35 * hunts + look[1],
            look[0],
            0.22 * calm + twitch + (age * 0.7).sin() * 0.06 * hunts,
        ],
        "jaw" => [0.08 + hunts * (0.65 + (age * 0.9).sin() * 0.12), 0.0, 0.0],
        "arm" => {
            let out = if side == 0.0 { -1.0 } else { 1.0 };
            [
                -0.35 - step * 0.45 - hunts * (1.35 + (age * 0.35 + side).sin() * 0.25),
                0.0,
                out * (0.1 + 0.03 * breathes),
            ]
        }
        "fore" => [-0.35 - 0.25 * hunts - lift * 0.3, 0.0, 0.0],
        "hand" => [-0.25 + hunts * 0.5, (age * 0.13 + side).sin() * 0.12, 0.0],
        "leg" => [
            -0.45 * calm - 0.95 * hunts + step * (0.55 + 0.35 * hunts),
            0.0,
            0.0,
        ],
        "shin" => [0.4 + lift * 0.9 + 0.35 * hunts, 0.0, 0.0],
        _ => [0.0; 3],
    }
}

struct Creature {
    body: Mutex<ModelPart>,
    eyes: Mutex<ModelPart>,
    /// How far each one seen is from standing to hunting, and when that was.
    moods: Mutex<BTreeMap<u32, (f32, f32)>>,
}

pub fn register(renderers: &mut dyn EntityRenderers) {
    let body = Mutex::new(build(|name| name != "eyes"));
    let eyes = Mutex::new(build(|name| name == "eyes"));
    renderers.register(
        format!("{ID}:it"),
        Arc::new(Creature {
            body,
            eyes,
            moods: Mutex::default(),
        }),
    );
}

fn pose(part: &mut ModelPart, now: Now) {
    for (name, child) in part.children_mut() {
        child.reset_pose();
        let [x, y, z] = joints(name, now);
        (child.x_rot, child.y_rot, child.z_rot) = (x, y, z);
        pose(child, now);
    }
}

impl EntityRenderer for Creature {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let Some(living) = &entity.living else {
            return Ok(());
        };
        let hunts = {
            let mut moods = self.moods.lock().unwrap_or_else(PoisonError::into_inner);
            if moods.len() > 16 {
                moods.clear();
            }
            let (mood, then) = moods.entry(entity.id).or_insert((0.0, entity.age));
            let step = (entity.age - *then).clamp(0.0, 5.0) * 0.12;
            let wanted = f32::from(u8::from(living.pose == HUNTING));
            *mood += (wanted - *mood).clamp(-step, step);
            *then = entity.age;
            *mood
        };
        let now = Now {
            age: entity.age,
            walked: living.walk_animation_pos,
            pace: living.walk_animation_speed.min(1.0),
            look: [
                living.y_rot.to_radians().clamp(-1.2, 1.2),
                living.x_rot.to_radians().clamp(-0.7, 0.7),
            ],
            hunts,
        };
        draw.push();
        draw.rotate_about([0.0, 1.0, 0.0], -living.body_rot, [0.0; 3]);
        if living.death_time > 0.0 {
            let fallen = ((living.death_time - 1.0).max(0.0) / 20.0 * 1.6)
                .sqrt()
                .min(1.0);
            draw.rotate_about([1.0, 0.0, 0.0], fallen * FRAC_PI_2.to_degrees(), [0.0; 3]);
        }
        let size = SIZE * living.scale;
        draw.scale([size, -size, -size]);
        // The hips are a leg's length over the ground, less when it is bent to run.
        draw.translate([0.0, -(22.5 - hunts * 4.5) / 16.0, 0.0]);
        let tint = if living.has_red_overlay {
            0xFF8080
        } else {
            0xFFFFFF
        };
        let sprite = format!("{ID}:entity/it");
        let mut known = false;
        for (part, glows) in [(&self.body, false), (&self.eyes, true)] {
            let mut part = part.lock().unwrap_or_else(PoisonError::into_inner);
            pose(&mut part, now);
            let light = draw.light();
            if glows {
                draw.set_light(0x00F0_00F0);
            }
            known = draw.model_part(&part, &sprite, tint);
            draw.set_light(light);
        }
        draw.pop();
        if known {
            Ok(())
        } else {
            Err(format!("no {sprite} sprite"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_piece_hangs_from_one_before_it_and_fits_the_picture() {
        let mut known = vec![""];
        for (name, parent, _, boxes) in PIECES {
            assert!(known.contains(&parent), "{name}");
            known.push(name);
            for [u, v, _, _, _, w, h, d] in boxes {
                assert!(u + 2.0 * (w + d) <= 64.0 && v + h + d <= 64.0, "{name}");
            }
        }
    }
}
