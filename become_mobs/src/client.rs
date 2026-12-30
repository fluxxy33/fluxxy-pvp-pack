//! What the player sees of it: the menu's list, and their own new body from behind.
use crate::rules::{self, Gift, Motion};
use crate::screen::{Choice, Row, Screen};
use crate::{ASK, Ask, Forms, ID, MENU, POWER};
use mod_api::*;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// A part of a body that moves: where it is in the tree, its name and how it rests.
struct Limb {
    index: u32,
    path: String,
    rest: PartPose,
}

struct Layer {
    model: KeptModel,
    skin: String,
    limbs: Vec<Limb>,
}

#[derive(Default)]
struct Client {
    /// What the server said, and whether to open the menu on it.
    arrived: Option<Forms>,
    now: String,
    me: Option<u32>,
    body: Vec<Layer>,
    forward: bool,
    sneak: bool,
    screen: Option<Screen>,
    choice: Option<Choice>,
}

static CLIENT: Mutex<Option<Client>> = Mutex::new(None);

fn lock() -> MutexGuard<'static, Option<Client>> {
    CLIENT.lock().unwrap_or_else(PoisonError::into_inner)
}

fn with<T>(act: impl FnOnce(&mut Client) -> T) -> T {
    act(lock().get_or_insert_with(Client::default))
}

pub fn clear() {
    let me = with(|client| client.me);
    if let Some(me) = me {
        crate::sizes(me, None);
    }
    *lock() = None;
}

pub fn told(forms: Forms) {
    with(|client| {
        // A list that opens the menu isn't lost to one that doesn't.
        let open = client.arrived.as_ref().is_some_and(|had| had.open) || forms.open;
        client.arrived = Some(Forms { open, ..forms });
    });
}

fn ask(host: &mut dyn ClientHost, what: i32, kind: String) -> bool {
    let ask = Ask {
        what: VarInt(what),
        kind,
    };
    ASK.get().is_some_and(|token| token.send(host, &ask).is_ok())
}

fn limbs(kind: &str, model: &ModelPart) -> Vec<(String, PartPose)> {
    fn walk(kind: &str, part: &ModelPart, above: &str, all: &mut Vec<(String, PartPose)>) {
        for (name, child) in part.children() {
            let path = format!("{above}{name}");
            let mut rest = child.store_pose();
            if rules::circles(kind, name) {
                (rest.x, rest.y, rest.z) = (0.0, 0.0, 0.0);
            }
            all.push((path.clone(), rest));
            walk(kind, child, &format!("{path}/"), all);
        }
    }
    let mut all = Vec::new();
    walk(kind, model, "", &mut all);
    let still = Motion::default();
    all.retain(|(path, _)| {
        rules::hides(kind, path) || rules::moves(kind, path, still).is_some() || {
            // Wings rest on the ground.
            path.contains("wing")
        }
    });
    all
}

fn build(host: &mut dyn ClientHost, kind: &str) -> Vec<Layer> {
    let mut body = Vec::new();
    for (nth, (layer, skin)) in rules::body(kind).into_iter().enumerate() {
        let Some(model) = host.bake_layer(&layer) else {
            continue;
        };
        let Ok(id) = Identifier::parse(&format!("{ID}:body_{nth}")) else {
            continue;
        };
        let Ok(kept) = host.keep_model(&id, &model) else {
            continue;
        };
        let limbs = limbs(kind, &model)
            .into_iter()
            .filter_map(|(path, rest)| {
                let index = model.part_index(&path)?;
                Some(Limb { index, path, rest })
            })
            .collect();
        body.push(Layer {
            model: kept,
            skin,
            limbs,
        });
    }
    body
}

fn rows(host: &dyn ClientHost, may: Vec<String>) -> Vec<Row> {
    let mut rows: Vec<Row> = may
        .into_iter()
        .map(|kind| {
            if let Some((_, name)) = rules::person(&kind) {
                let title = name.to_owned();
                let size = [0.6, 1.8];
                return Row { kind, title, size };
            }
            let key = format!("entity.minecraft.{}", rules::name(&kind));
            let title = host
                .text_string(&Text::translate(key, vec![]))
                .unwrap_or_else(|_| rules::name(&kind).to_owned());
            let size = host.entity_type_dimensions(&kind);
            let size = size.map_or([1.0, 1.0], |size| [size.width, size.height]);
            Row { kind, title, size }
        })
        .collect();
    rows.sort_by_cached_key(|row| row.title.to_lowercase());
    rows
}

pub fn tick(host: &mut dyn ClientHost) {
    let (arrived, choice) = with(|client| (client.arrived.take(), client.choice.take()));
    let me = host.local_player().map(|player| player.entity().id());
    with(|client| client.me = me);
    if let Some(forms) = arrived
        && host.playing()
    {
        if with(|client| client.now != forms.now) {
            // A player's form is their skin, which the game draws.
            let body = if forms.now.is_empty() || rules::person(&forms.now).is_some() {
                Vec::new()
            } else {
                build(host, &forms.now)
            };
            with(|client| {
                client.now.clone_from(&forms.now);
                client.body = body;
            });
        }
        if let Some(me) = me {
            let size = host.entity_type_dimensions(&forms.now);
            let size = size.map(|size| [size.width, size.height, size.eye_height]);
            crate::sizes(me, size.filter(|_| !forms.now.is_empty()));
            crate::is(me, &forms.now);
        }
        if forms.open {
            let rows = rows(&*host, forms.may);
            let screen = Screen::new(&*host, rows, forms.now);
            with(|client| client.screen = Some(screen));
            host.mod_screen_open(ID);
        }
    }
    match choice {
        Some(choice) => {
            host.mod_screen_close(ID);
            with(|client| client.screen = None);
            if let Choice::Become(kind) = choice {
                ask(host, 1, kind);
            }
        }
        None => {
            if host.consume_click(ID, MENU) && !ask(host, 0, String::new()) {
                let text = Text::translate(format!("{ID}.message.no_server"), vec![]);
                let _ = host.show_action_bar(text);
            }
            if host.consume_click(ID, POWER) {
                ask(host, 2, String::new());
            }
        }
    }
}

pub fn keys(event: &MovementInputEvent) {
    with(|client| {
        client.forward = event.forward > 0.0;
        client.sneak = event.sneak;
    });
}

/// A spider goes up what it walks into, and holds on when it sneaks.
pub fn climb(host: &mut dyn ClientHost, player: PlayerRef) {
    let (climbs, forward, sneak) = with(|client| {
        let climbs = !client.now.is_empty() && Gift::Climb.of(&client.now);
        (climbs, client.forward, client.sneak)
    });
    if !climbs || !(forward || sneak) || host.local_is_flying() {
        return;
    }
    let me = player.entity();
    let (Some([x, y, z]), Some([vx, vy, vz]), Some(level)) = (
        me.position(&*host),
        me.velocity(&*host),
        player.level(&*host),
    ) else {
        return;
    };
    let [wide, high, _] = crate::size(me.id()).unwrap_or([0.6, 1.8, 1.62]);
    let reach = f64::from(wide) / 2.0 + 0.08;
    let near = [
        x - reach,
        y + 0.1,
        z - reach,
        x + reach,
        y + f64::from(high),
        z + reach,
    ];
    if level.has_collisions(&*host, near) != Some(true) {
        return;
    }
    if sneak && !host.local_is_on_ground() {
        // The game takes its gravity off after this.
        host.set_local_player_velocity([vx, 0.0, vz]);
        host.reset_local_fall_distance();
    } else if forward && vy < 0.2 {
        host.set_local_player_velocity([vx, 0.2, vz]);
        host.reset_local_fall_distance();
    }
}

/// How much further back a big body puts the camera, in blocks.
pub fn wide() -> f32 {
    let size = with(|client| client.me).and_then(crate::size);
    size.map_or(0.0, |[wide, high, _]| (wide.max(high * 0.6) - 1.2).max(0.0) * 1.2)
}

/// Draws the player's own form in the place of their body. Whether it did.
pub fn draw(mob: &MobRender<'_>, draw: &mut dyn BlockEntityDrawContext) -> bool {
    with(|client| {
        if client.body.is_empty() {
            return false;
        }
        let at = Motion {
            walked: mob.walk_position,
            speed: mob.walk_speed,
            age: mob.age,
            yaw: mob.head_yaw.to_radians(),
            pitch: mob.pitch.to_radians(),
            grounded: mob.on_ground,
        };
        let tint = if mob.hurt_time > 0 { 0xFF_8080 } else { 0xFF_FFFF };
        draw.push();
        // The frame a mob's model is made in.
        let big = rules::grows(&client.now);
        draw.scale([big, -big, -big]);
        draw.translate([0.0, rules::drop(&client.now) - 1.501, 0.0]);
        for layer in &client.body {
            let poses: Vec<PartOverride> = layer
                .limbs
                .iter()
                .map(|limb| {
                    let mut pose = limb.rest;
                    if let Some((by, turn)) = rules::moves(&client.now, &limb.path, at) {
                        pose.x += by[0];
                        pose.y += by[1];
                        pose.z += by[2];
                        pose.x_rot += turn[0];
                        pose.y_rot += turn[1];
                        pose.z_rot += turn[2];
                    }
                    let shows = !rules::hides(&client.now, &limb.path);
                    PartOverride::new(limb.index, pose, shows)
                })
                .collect();
            draw.kept_model(layer.model, &poses, &layer.skin, tint);
        }
        draw.pop();
        true
    })
}

/// Runs an input on the open menu. `Flow::Cancel` when it took it.
pub fn input(
    host: &dyn ClientHost,
    act: impl FnOnce(&mut Screen) -> (Option<Choice>, bool),
) -> Flow {
    if host.mod_screen() != Some(ID) {
        return Flow::Continue;
    }
    with(|client| {
        let Some(screen) = client.screen.as_mut() else {
            return Flow::Continue;
        };
        let (choice, taken) = act(screen);
        if choice.is_some() {
            client.choice = choice;
        }
        if taken { Flow::Cancel } else { Flow::Continue }
    })
}

pub fn show(host: &dyn ClientHost, draw: &mut dyn DrawContext, mouse: [f32; 2]) {
    if host.mod_screen() == Some(ID) {
        with(|client| {
            if let Some(screen) = client.screen.as_mut() {
                screen.draw(draw, host, mouse);
            }
        });
    }
}
