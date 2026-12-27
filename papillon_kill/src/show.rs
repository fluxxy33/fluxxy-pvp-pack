//! What is heard and seen around each animation: the game's own sounds and particles, by the beat: 30 in each.

use crate::moves::Move;

/// The beat it plays at, the game's sound, its volume and its pitch.
pub type Sound = (u64, &'static str, f32, f32);
/// The first and the last beat, which particle, how many a beat, and how they fly.
pub type Puff = (u64, u64, Bit, u32, Way);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    /// Out from the body's middle, this fast.
    Burst(f64),
    /// Out along the ground at its feet, this fast.
    Ring(f64),
    /// All around the body, rising this fast.
    Around(f64),
    /// Out from under the body.
    Under,
}
use Way::*;

macro_rules! bits {
    ($($bit:ident $id:literal),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub enum Bit { $($bit),* }
        /// The particles, in the order of `Bit`.
        pub const BITS: &[&str] = &[$($id),*];
    };
}
bits! {
    Cloud "minecraft:cloud", Poof "minecraft:poof", Smoke "minecraft:smoke",
    LargeSmoke "minecraft:large_smoke", Flame "minecraft:flame", SoulFire "minecraft:soul_fire_flame",
    Lava "minecraft:lava", Soul "minecraft:soul", SculkSoul "minecraft:sculk_soul",
    Boom "minecraft:explosion", Gust "minecraft:small_gust", Spark "minecraft:electric_spark",
    EndRod "minecraft:end_rod", Firework "minecraft:firework", Totem "minecraft:totem_of_undying",
    Note "minecraft:note", Heart "minecraft:heart", Happy "minecraft:happy_villager",
    Angry "minecraft:angry_villager", Crit "minecraft:crit", Magic "minecraft:enchanted_hit",
    Rune "minecraft:enchant", Portal "minecraft:portal", BackPortal "minecraft:reverse_portal",
    Witch "minecraft:witch", Petal "minecraft:cherry_leaves", Snow "minecraft:snowflake",
    Snowball "minecraft:item_snowball", Slime "minecraft:item_slime", Splash "minecraft:splash",
    Bubble "minecraft:bubble_pop", Ink "minecraft:squid_ink", Honey "minecraft:falling_honey",
    Dust "minecraft:dust_plume", Damage "minecraft:damage_indicator", Glow "minecraft:glow",
}
use Bit::*;

/// Every body gives up its soul at the end.
pub const LAST: Puff = (23, 29, Soul, 1, Around(0.05));

pub fn show(play: Move) -> (&'static [Sound], &'static [Puff]) {
    use Move::*;
    match play {
        Backflip => (
            &[
                (1, "entity.breeze.jump", 0.7, 1.3),
                (12, "entity.player.attack.sweep", 0.5, 1.4),
                (18, "entity.player.big_fall", 0.9, 0.9),
            ],
            &[
                (1, 2, Cloud, 6, Ring(0.12)),
                (3, 12, Crit, 2, Around(0.0)),
                (18, 18, Poof, 14, Ring(0.16)),
            ],
        ),
        Frontflip => (
            &[
                (1, "entity.goat.long_jump", 0.8, 1.2),
                (15, "entity.player.big_fall", 0.9, 1.0),
                (15, "block.wool.fall", 1.0, 0.8),
            ],
            &[
                (1, 2, Cloud, 6, Ring(0.12)),
                (3, 14, Magic, 2, Around(0.0)),
                (15, 15, Dust, 12, Ring(0.12)),
            ],
        ),
        Tornado => (
            &[
                (0, "entity.breeze.whirl", 1.0, 0.8),
                (12, "entity.breeze.inhale", 0.9, 0.9),
                (26, "entity.breeze.wind_burst", 0.9, 1.1),
            ],
            &[
                (0, 26, Cloud, 5, Ring(0.18)),
                (4, 26, Gust, 1, Around(0.05)),
                (26, 26, Poof, 20, Burst(0.2)),
            ],
        ),
        Rocket => (
            &[
                (0, "entity.creeper.primed", 0.8, 1.2),
                (9, "entity.firework_rocket.launch", 1.6, 0.8),
                (28, "entity.firework_rocket.large_blast_far", 1.6, 1.0),
            ],
            &[
                (0, 8, Smoke, 5, Ring(0.08)),
                (9, 11, LargeSmoke, 10, Ring(0.2)),
                (9, 28, Flame, 6, Under),
                (9, 28, Firework, 4, Under),
            ],
        ),
        Pancake => (
            &[
                (1, "block.anvil.fall", 0.5, 1.4),
                (6, "block.anvil.land", 0.7, 0.9),
                (6, "entity.slime.squish", 1.0, 0.7),
            ],
            &[
                (6, 6, Dust, 24, Ring(0.22)),
                (6, 6, Crit, 14, Burst(0.5)),
                (8, 20, Magic, 1, Around(0.05)),
            ],
        ),
        Balloon => (
            &[
                (0, "entity.puffer_fish.blow_up", 1.0, 0.8),
                (8, "entity.puffer_fish.blow_up", 1.0, 1.1),
                (17, "entity.firework_rocket.blast", 1.0, 1.3),
                (17, "entity.puffer_fish.blow_out", 1.0, 0.8),
            ],
            &[
                (0, 16, Cloud, 1, Under),
                (17, 17, Boom, 1, Burst(0.0)),
                (17, 17, Petal, 24, Burst(0.3)),
                (17, 17, Poof, 20, Burst(0.25)),
            ],
        ),
        Knees => (
            &[
                (5, "entity.player.small_fall", 1.0, 0.8),
                (8, "entity.villager.no", 0.8, 0.7),
                (17, "entity.player.big_fall", 1.0, 0.8),
            ],
            &[
                (5, 5, Dust, 8, Ring(0.1)),
                (6, 14, Damage, 1, Around(0.05)),
                (17, 17, Dust, 12, Ring(0.14)),
            ],
        ),
        Disco => (
            &[
                (0, "block.note_block.basedrum", 1.0, 1.0),
                (0, "block.note_block.pling", 0.8, 0.75),
                (3, "block.note_block.hat", 0.8, 1.2),
                (3, "block.note_block.pling", 0.8, 0.89),
                (6, "block.note_block.basedrum", 1.0, 1.0),
                (6, "block.note_block.pling", 0.8, 1.12),
                (9, "block.note_block.hat", 0.8, 1.2),
                (9, "block.note_block.pling", 0.8, 0.89),
                (12, "block.note_block.basedrum", 1.0, 1.0),
                (12, "block.note_block.pling", 0.8, 1.5),
                (19, "entity.player.big_fall", 0.9, 1.0),
            ],
            &[
                (0, 17, Note, 2, Around(0.0)),
                (0, 17, EndRod, 1, Around(0.02)),
            ],
        ),
        Angel => (
            &[
                (0, "block.beacon.activate", 0.9, 1.3),
                (4, "block.amethyst_block.chime", 1.0, 1.0),
                (12, "block.amethyst_block.chime", 1.0, 1.3),
                (20, "block.amethyst_block.chime", 1.0, 1.6),
            ],
            &[
                (0, 29, EndRod, 2, Around(0.03)),
                (0, 29, Glow, 1, Around(0.05)),
                (0, 3, Totem, 5, Around(0.2)),
            ],
        ),
        Shutdown => (
            &[
                (1, "block.lever.click", 1.0, 0.9),
                (4, "block.lever.click", 1.0, 0.7),
                (5, "block.beacon.deactivate", 1.0, 1.2),
                (8, "block.lever.click", 1.0, 0.55),
                (19, "block.anvil.land", 0.4, 1.3),
            ],
            &[
                (1, 12, Spark, 3, Around(0.0)),
                (10, 22, Smoke, 2, Around(0.05)),
                (19, 19, Spark, 16, Burst(0.5)),
            ],
        ),
        Cartwheel => (
            &[
                (1, "entity.player.attack.sweep", 0.6, 1.2),
                (8, "entity.player.attack.sweep", 0.6, 1.5),
                (19, "entity.player.big_fall", 0.9, 1.1),
            ],
            &[
                (1, 15, Petal, 2, Around(0.0)),
                (1, 15, Cloud, 1, Under),
                (19, 19, Dust, 12, Ring(0.14)),
            ],
        ),
        Puppet => (
            &[
                (0, "item.crossbow.loading_middle", 1.0, 0.8),
                (6, "entity.leash_knot.place", 1.0, 0.8),
                (14, "entity.leash_knot.break", 1.0, 1.2),
                (14, "entity.sheep.shear", 1.0, 1.2),
                (18, "entity.skeleton.death", 0.7, 1.0),
            ],
            &[
                (0, 13, Rune, 3, Around(0.0)),
                (14, 14, Crit, 10, Burst(0.4)),
                (18, 18, Dust, 14, Ring(0.14)),
            ],
        ),
        Helicopter => (
            &[
                (0, "entity.ender_dragon.flap", 0.6, 1.4),
                (5, "entity.ender_dragon.flap", 0.6, 1.6),
                (9, "entity.ender_dragon.flap", 0.6, 1.8),
                (13, "entity.ender_dragon.flap", 0.6, 2.0),
                (17, "entity.ender_dragon.flap", 0.6, 2.0),
                (21, "entity.ender_dragon.flap", 0.6, 2.0),
            ],
            &[(2, 14, Dust, 5, Ring(0.25)), (2, 29, Cloud, 3, Under)],
        ),
        Headspin => (
            &[
                (0, "block.note_block.snare", 1.0, 1.0),
                (4, "block.note_block.bass", 1.0, 0.7),
                (8, "block.note_block.snare", 1.0, 1.0),
                (10, "block.note_block.bass", 1.0, 0.94),
                (12, "block.note_block.snare", 1.0, 1.2),
                (19, "entity.player.big_fall", 0.9, 1.0),
            ],
            &[
                (4, 16, Crit, 4, Ring(0.35)),
                (4, 16, Note, 1, Around(0.0)),
                (19, 19, Dust, 12, Ring(0.14)),
            ],
        ),
        Drill => (
            &[
                (6, "block.grindstone.use", 1.0, 1.4),
                (9, "block.gravel.break", 1.0, 0.8),
                (12, "block.stone.break", 1.0, 0.7),
                (15, "block.gravel.break", 1.0, 0.7),
                (18, "block.stone.break", 1.0, 0.6),
                (21, "block.gravel.break", 0.8, 0.5),
            ],
            &[
                (7, 22, Dust, 6, Ring(0.12)),
                (7, 22, Crit, 4, Ring(0.4)),
                (7, 22, Smoke, 3, Ring(0.05)),
            ],
        ),
        Lotus => (
            &[
                (0, "block.bell.resonate", 1.0, 1.2),
                (4, "block.amethyst_block.resonate", 1.0, 0.8),
                (16, "block.amethyst_block.chime", 1.0, 1.4),
            ],
            &[
                (0, 29, Rune, 5, Around(0.0)),
                (0, 29, Petal, 1, Around(0.0)),
                (6, 29, Glow, 1, Around(0.02)),
            ],
        ),
        Butterfly => (
            &[
                (0, "entity.parrot.fly", 1.0, 1.2),
                (6, "block.amethyst_block.chime", 1.0, 1.5),
                (10, "entity.parrot.fly", 1.0, 1.4),
                (14, "block.amethyst_block.chime", 1.0, 1.8),
                (20, "entity.parrot.fly", 1.0, 1.6),
            ],
            &[
                (0, 29, Petal, 2, Around(0.0)),
                (0, 29, Glow, 2, Around(0.02)),
                (0, 29, Happy, 1, Around(0.0)),
            ],
        ),
        Dab => (
            &[
                (1, "item.goat_horn.sound.0", 0.5, 1.4),
                (3, "entity.firework_rocket.twinkle", 1.0, 1.2),
                (19, "entity.player.big_fall", 0.9, 1.0),
            ],
            &[
                (3, 3, Firework, 18, Burst(0.3)),
                (3, 13, Totem, 2, Around(0.1)),
                (19, 19, Dust, 12, Ring(0.14)),
            ],
        ),
        Timber => (
            &[
                (0, "block.wood.break", 1.0, 0.7),
                (5, "block.wooden_door.open", 1.0, 0.5),
                (15, "block.wood.fall", 1.0, 0.6),
                (15, "entity.generic.big_fall", 1.0, 0.7),
            ],
            &[
                (0, 4, Happy, 3, Around(0.0)),
                (15, 15, Dust, 26, Ring(0.22)),
                (15, 15, Poof, 8, Ring(0.1)),
            ],
        ),
        Shrink => (
            &[
                (0, "entity.illusioner.cast_spell", 0.8, 1.6),
                (6, "entity.chicken.step", 1.0, 1.6),
                (8, "entity.bat.ambient", 0.5, 1.6),
                (10, "entity.chicken.step", 1.0, 1.7),
                (14, "entity.chicken.step", 1.0, 1.8),
                (18, "entity.chicken.step", 1.0, 1.9),
                (22, "entity.chicken.step", 1.0, 2.0),
                (27, "entity.item.pickup", 0.8, 1.6),
            ],
            &[
                (0, 5, Witch, 6, Around(0.0)),
                (7, 25, Dust, 1, Under),
                (27, 27, Poof, 6, Burst(0.05)),
            ],
        ),
        Superman => (
            &[
                (0, "item.armor.equip_elytra", 1.0, 0.9),
                (7, "entity.wind_charge.wind_burst", 1.0, 0.9),
                (8, "entity.firework_rocket.launch", 1.0, 1.1),
                (20, "entity.lightning_bolt.thunder", 0.25, 1.8),
            ],
            &[
                (7, 7, Gust, 4, Burst(0.1)),
                (7, 8, Cloud, 14, Ring(0.3)),
                (8, 29, EndRod, 3, Under),
                (8, 29, Cloud, 2, Under),
            ],
        ),
        Shock => (
            &[
                (0, "entity.lightning_bolt.impact", 0.6, 1.4),
                (4, "entity.guardian.attack", 0.8, 1.8),
                (8, "block.fire.extinguish", 0.5, 1.8),
                (18, "entity.player.big_fall", 0.9, 0.9),
                (18, "block.fire.extinguish", 0.8, 0.9),
            ],
            &[
                (0, 14, Spark, 8, Burst(0.6)),
                (0, 14, Magic, 2, Around(0.0)),
                (16, 26, LargeSmoke, 2, Around(0.05)),
            ],
        ),
        Ragdoll => (
            &[
                (0, "entity.player.attack.knockback", 1.0, 0.8),
                (12, "entity.player.big_fall", 1.0, 0.8),
                (15, "entity.skeleton.hurt", 0.7, 0.8),
                (17, "entity.player.small_fall", 1.0, 0.8),
            ],
            &[
                (0, 0, Crit, 20, Burst(0.6)),
                (1, 12, Cloud, 2, Under),
                (12, 12, Dust, 16, Ring(0.18)),
                (17, 17, Dust, 8, Ring(0.12)),
            ],
        ),
        Matrix => (
            &[
                (0, "block.respawn_anchor.deplete", 0.8, 0.6),
                (3, "entity.arrow.shoot", 0.7, 0.5),
                (6, "entity.arrow.shoot", 0.7, 0.6),
                (9, "entity.arrow.shoot", 0.7, 0.5),
                (18, "entity.player.big_fall", 0.9, 0.7),
            ],
            &[
                (0, 15, Happy, 4, Around(-0.1)),
                (3, 12, Magic, 3, Around(0.0)),
                (18, 18, Dust, 12, Ring(0.14)),
            ],
        ),
        Melt => (
            &[
                (0, "block.honey_block.slide", 1.0, 0.8),
                (5, "block.lava.pop", 1.0, 0.8),
                (10, "block.honey_block.slide", 1.0, 0.6),
                (15, "block.lava.pop", 1.0, 0.6),
                (18, "entity.slime.squish", 1.0, 0.5),
            ],
            &[
                (0, 18, Honey, 5, Around(0.0)),
                (4, 18, Lava, 1, Around(0.0)),
                (10, 26, Smoke, 2, Around(0.02)),
            ],
        ),
        Glitch => (
            &[
                (1, "entity.enderman.teleport", 0.7, 1.6),
                (4, "block.note_block.bit", 1.0, 0.6),
                (6, "entity.enderman.teleport", 0.7, 0.7),
                (9, "block.note_block.bit", 1.0, 1.7),
                (11, "entity.enderman.teleport", 0.7, 2.0),
                (14, "block.note_block.bit", 1.0, 0.5),
                (17, "block.beacon.deactivate", 0.8, 2.0),
            ],
            &[
                (0, 17, BackPortal, 8, Burst(0.3)),
                (0, 17, Spark, 3, Burst(0.5)),
                (0, 17, Portal, 4, Burst(1.0)),
            ],
        ),
        Voodoo => (
            &[
                (1, "entity.skeleton.hurt", 1.0, 0.7),
                (4, "entity.skeleton.hurt", 1.0, 0.8),
                (6, "entity.skeleton.hurt", 1.0, 0.9),
                (9, "entity.skeleton.hurt", 1.0, 1.0),
                (11, "entity.turtle.egg_crack", 1.0, 0.6),
                (19, "entity.skeleton.death", 1.0, 0.7),
            ],
            &[
                (0, 14, Witch, 5, Around(0.0)),
                (0, 14, SoulFire, 1, Around(0.03)),
                (19, 19, Dust, 12, Ring(0.14)),
            ],
        ),
        Dragged => (
            &[
                (0, "entity.warden.emerge", 0.6, 1.4),
                (2, "block.sculk_shrieker.shriek", 0.6, 1.2),
                (8, "block.soul_sand.break", 1.0, 0.7),
                (13, "block.soul_sand.break", 1.0, 0.6),
                (19, "entity.warden.dig", 0.6, 1.4),
            ],
            &[
                (0, 20, SculkSoul, 1, Ring(0.05)),
                (0, 20, SoulFire, 3, Ring(0.05)),
                (0, 20, LargeSmoke, 2, Ring(0.04)),
            ],
        ),
        Fireworks => (
            &[
                (2, "entity.firework_rocket.launch", 1.4, 1.0),
                (17, "entity.firework_rocket.large_blast", 1.6, 1.0),
                (22, "entity.firework_rocket.twinkle", 1.6, 1.0),
            ],
            &[
                (4, 16, Firework, 5, Under),
                (4, 16, Flame, 2, Under),
                (17, 17, Boom, 1, Burst(0.0)),
            ],
        ),
        BlackHole => (
            &[
                (0, "block.portal.trigger", 0.4, 1.6),
                (6, "entity.warden.sonic_charge", 0.8, 1.2),
                (22, "entity.enderman.teleport", 1.0, 0.5),
                (22, "block.respawn_anchor.deplete", 0.9, 0.6),
            ],
            &[
                (0, 21, Portal, 14, Burst(2.0)),
                (4, 21, Ink, 1, Burst(0.05)),
                (22, 22, BackPortal, 40, Burst(0.5)),
            ],
        ),
        Meteor => (
            &[
                (1, "entity.breeze.jump", 1.0, 0.8),
                (12, "entity.ghast.shoot", 0.8, 0.7),
                (17, "entity.generic.explode", 0.8, 0.9),
                (17, "item.mace.smash_ground_heavy", 1.2, 0.9),
            ],
            &[
                (1, 2, Cloud, 8, Ring(0.15)),
                (12, 16, Flame, 10, Burst(0.05)),
                (12, 16, LargeSmoke, 4, Burst(0.02)),
                (17, 17, Boom, 3, Burst(0.0)),
                (17, 17, Dust, 40, Ring(0.35)),
                (17, 17, Lava, 14, Burst(0.0)),
            ],
        ),
        Moonwalk => (
            &[
                (0, "block.note_block.bass", 1.0, 0.75),
                (2, "block.note_block.hat", 0.8, 1.0),
                (4, "block.note_block.bass", 1.0, 0.75),
                (6, "block.note_block.snare", 1.0, 1.0),
                (8, "block.note_block.bass", 1.0, 0.89),
                (10, "block.note_block.hat", 0.8, 1.0),
                (12, "block.note_block.bass", 1.0, 1.0),
                (14, "block.note_block.snare", 1.0, 1.0),
                (17, "entity.villager.celebrate", 0.8, 1.6),
                (23, "entity.player.big_fall", 0.9, 1.0),
            ],
            &[
                (0, 18, Note, 1, Around(0.0)),
                (2, 18, EndRod, 2, Ring(0.03)),
                (23, 23, Dust, 12, Ring(0.14)),
            ],
        ),
        Worm => (
            &[
                (4, "entity.player.small_fall", 1.0, 1.0),
                (8, "block.note_block.basedrum", 1.0, 0.8),
                (12, "entity.slime.squish_small", 1.0, 1.0),
                (16, "block.note_block.basedrum", 1.0, 0.8),
                (20, "entity.slime.squish_small", 1.0, 1.0),
                (24, "block.note_block.basedrum", 1.0, 0.8),
            ],
            &[
                (4, 4, Dust, 12, Ring(0.12)),
                (5, 25, Dust, 2, Ring(0.06)),
                (5, 25, Note, 1, Around(0.0)),
            ],
        ),
        Floss => (
            &[
                (0, "block.note_block.basedrum", 1.0, 1.0),
                (0, "block.note_block.banjo", 1.0, 1.0),
                (3, "block.note_block.banjo", 1.0, 1.19),
                (6, "block.note_block.basedrum", 1.0, 1.0),
                (6, "block.note_block.banjo", 1.0, 1.33),
                (9, "block.note_block.banjo", 1.0, 1.19),
                (12, "block.note_block.basedrum", 1.0, 1.0),
                (12, "block.note_block.banjo", 1.0, 1.5),
                (15, "block.note_block.banjo", 1.0, 1.78),
                (23, "entity.player.big_fall", 0.9, 1.0),
            ],
            &[
                (0, 18, Note, 2, Around(0.0)),
                (0, 18, Happy, 1, Around(0.0)),
                (23, 23, Dust, 12, Ring(0.14)),
            ],
        ),
        Ballerina => (
            &[
                (0, "block.note_block.harp", 1.0, 1.0),
                (3, "block.note_block.harp", 1.0, 1.26),
                (6, "block.note_block.harp", 1.0, 1.5),
                (9, "block.note_block.chime", 1.0, 1.0),
                (12, "block.note_block.chime", 1.0, 1.26),
                (15, "block.note_block.chime", 1.0, 1.5),
                (18, "block.note_block.harp", 1.0, 2.0),
                (24, "entity.player.small_fall", 1.0, 1.0),
            ],
            &[
                (0, 24, Petal, 4, Around(0.0)),
                (0, 18, EndRod, 2, Ring(0.08)),
                (20, 20, Heart, 3, Around(0.0)),
            ],
        ),
        Zombie => (
            &[
                (0, "entity.zombie.ambient", 1.0, 0.9),
                (6, "entity.zombie.step", 1.0, 0.9),
                (11, "entity.zombie.step", 1.0, 0.8),
                (12, "entity.zombie.infect", 0.7, 1.0),
                (16, "entity.zombie.step", 1.0, 0.9),
                (22, "entity.zombie.death", 1.0, 0.8),
            ],
            &[
                (0, 20, Slime, 1, Around(0.0)),
                (0, 4, Angry, 1, Around(0.0)),
                (0, 20, Smoke, 2, Around(0.0)),
                (23, 23, Dust, 14, Ring(0.14)),
            ],
        ),
        Bouncy => (
            &[
                (2, "entity.slime.jump", 1.0, 1.0),
                (10, "entity.slime.squish", 1.0, 1.0),
                (16, "entity.slime.squish", 0.9, 1.2),
                (20, "entity.slime.squish_small", 0.9, 1.2),
                (23, "entity.slime.squish_small", 0.8, 1.4),
                (27, "entity.slime.death_small", 0.9, 0.9),
            ],
            &[
                (3, 3, Slime, 10, Ring(0.2)),
                (10, 10, Slime, 20, Ring(0.3)),
                (16, 16, Slime, 14, Ring(0.25)),
                (20, 20, Slime, 8, Ring(0.2)),
            ],
        ),
        Frozen => (
            &[
                (0, "entity.player.hurt_freeze", 1.0, 1.0),
                (0, "block.powder_snow.place", 1.0, 0.8),
                (11, "block.glass.hit", 1.0, 1.4),
                (15, "block.glass.hit", 1.0, 1.7),
                (18, "block.glass.break", 1.2, 0.9),
                (18, "block.amethyst_cluster.break", 1.0, 1.2),
            ],
            &[
                (0, 17, Snow, 4, Around(0.0)),
                (18, 18, Snowball, 40, Burst(0.3)),
                (18, 18, Snow, 40, Burst(0.35)),
                (18, 19, Cloud, 8, Burst(0.1)),
            ],
        ),
        Swim => (
            &[
                (3, "entity.player.splash", 0.8, 1.1),
                (8, "entity.player.swim", 1.0, 1.0),
                (13, "entity.player.swim", 1.0, 1.1),
                (18, "entity.player.swim", 1.0, 0.9),
                (26, "entity.player.splash.high_speed", 0.8, 0.9),
                (26, "entity.fish.swim", 1.0, 0.8),
            ],
            &[
                (3, 24, Splash, 8, Around(0.1)),
                (3, 24, Bubble, 4, Around(0.03)),
                (27, 27, Splash, 30, Ring(0.3)),
            ],
        ),
        Possessed => (
            &[
                (0, "entity.elder_guardian.curse", 0.5, 1.3),
                (2, "entity.vex.ambient", 0.8, 1.2),
                (8, "entity.ghast.scream", 0.5, 0.7),
                (12, "entity.skeleton.hurt", 0.8, 0.6),
                (23, "entity.player.big_fall", 1.0, 0.7),
                (23, "entity.vex.death", 0.8, 0.7),
            ],
            &[
                (0, 20, SoulFire, 4, Ring(0.05)),
                (2, 20, Witch, 4, Around(0.0)),
                (2, 20, LargeSmoke, 1, Under),
                (23, 23, SculkSoul, 6, Around(0.1)),
            ],
        ),
        SpinningTop => (
            &[
                (0, "item.spear.attack", 0.7, 1.2),
                (3, "entity.breeze.slide", 0.9, 1.3),
                (12, "entity.breeze.slide", 0.9, 1.0),
                (18, "block.grindstone.use", 0.6, 1.8),
                (23, "entity.item.break", 1.0, 0.8),
            ],
            &[
                (1, 22, Crit, 4, Ring(0.35)),
                (1, 22, Spark, 3, Ring(0.4)),
                (23, 23, Dust, 14, Ring(0.16)),
            ],
        ),
        Salute => (
            &[
                (1, "block.note_block.didgeridoo", 0.8, 1.0),
                (4, "block.note_block.snare", 1.0, 1.0),
                (6, "block.note_block.snare", 1.0, 1.0),
                (8, "block.note_block.snare", 1.0, 1.0),
                (10, "block.bell.use", 1.0, 0.7),
                (22, "entity.generic.big_fall", 1.0, 0.8),
            ],
            &[
                (4, 14, Totem, 2, Around(0.1)),
                (4, 14, Firework, 1, Around(0.05)),
                (22, 22, Dust, 24, Ring(0.2)),
            ],
        ),
        Thunder => (
            &[
                (0, "entity.lightning_bolt.thunder", 1.0, 1.2),
                (0, "entity.lightning_bolt.impact", 1.2, 0.9),
                (9, "block.fire.extinguish", 0.7, 0.8),
                (11, "entity.player.small_fall", 1.0, 0.8),
                (24, "entity.player.big_fall", 1.0, 0.7),
            ],
            &[
                (0, 0, Boom, 1, Burst(0.0)),
                (0, 2, EndRod, 14, Around(0.6)),
                (0, 6, Spark, 14, Burst(0.8)),
                (0, 6, Flame, 3, Ring(0.1)),
                (9, 28, LargeSmoke, 3, Around(0.06)),
            ],
        ),
        JumpingJacks => (
            &[
                (3, "entity.player.small_fall", 0.9, 1.2),
                (6, "entity.experience_orb.pickup", 0.5, 1.0),
                (9, "entity.player.small_fall", 0.9, 1.1),
                (12, "entity.experience_orb.pickup", 0.5, 1.2),
                (15, "entity.player.small_fall", 0.9, 1.0),
                (18, "entity.player.breath", 1.0, 0.8),
                (25, "entity.player.big_fall", 0.9, 0.9),
            ],
            &[
                (0, 19, Splash, 2, Around(0.1)),
                (3, 3, Dust, 6, Ring(0.1)),
                (9, 9, Dust, 6, Ring(0.1)),
                (15, 15, Dust, 6, Ring(0.1)),
                (25, 25, Dust, 12, Ring(0.14)),
            ],
        ),
    }
}
