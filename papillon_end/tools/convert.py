"""Turns the data of the author's own Java mod (End Awakening) into Horizon content files.

    python3 tools/convert.py <end-awakening checkout>

Copies recipes, loot, tags, advancements, lang, models, biomes, features, structures and the bosses'
synthesised sounds under this mod's id, and writes data/papillon_end/horizon/*. Block, item and mob
textures are NOT copied: tools/textures.py draws them.
"""
import json, re, shutil, sys
from guide import CHAPTERS
from pathlib import Path

OLD, NEW = "endawakening", "papillon_end"
ROOT = Path(__file__).resolve().parent.parent
SRC = Path(sys.argv[1]) / "src/main/resources"
DATA, ASSETS = ROOT / "data", ROOT / "assets"


TRADES = ROOT / "src/trades.rs"
# A .hmod carries only the .rs and .toml files of src/, so data the code reads goes in as Rust (models.py too).
RUST = '//! Data written by the tools, in a `.rs` file: a .hmod carries only the .rs and .toml files of src/.\npub const TRADES: &str = r#"'


def write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def write_trades(value):
    TRADES.write_text(RUST + json.dumps(value, indent=2, ensure_ascii=False) + '\n"#;\n', encoding="utf-8")


def renamed(path):
    return json.loads(path.read_text(encoding="utf-8").replace(OLD, NEW))


def copy_json(source, target, skip=()):
    for path in sorted(source.rglob("*.json")):
        rel = path.relative_to(source)
        if not any(str(rel).startswith(s) for s in skip):
            write(target / str(rel).replace(OLD, NEW), renamed(path))


def block(name, template, hardness=None, resistance=None, light=None, sounds=None, tool=None, **extra):
    properties = {k: v for k, v in {
        "hardness": hardness, "explosion_resistance": resistance, "light": light,
        "sounds": sounds and f"minecraft:{sounds}", "requires_tool": tool}.items() if v is not None}
    value = {"template": f"minecraft:{template}"}
    properties.update({k: extra.pop(k) for k in ("occludes", "push_reaction") if k in extra})
    if properties:
        value["properties"] = properties
    value.update(extra)
    if name.startswith(("voidite", "dragon_scale")):
        value["components"] = {"minecraft:damage_resistant": {"types": "#minecraft:is_fire"}}
    write(DATA / NEW / "horizon/block" / f"{name}.json", value)


MATERIALS, BUILDING, NATURE = [], [], []


def add(tab, name, *args, **kwargs):
    tab.append(f"{NEW}:{name}")
    block(name, *args, **kwargs)


def family(name, base, *args, singular=None, **kwargs):
    """A full block with its stairs, slab and wall."""
    add(BUILDING, name, base, *args, **kwargs)
    stem = singular or name
    for shape in ("stairs", "slab", "wall"):
        add(BUILDING, f"{stem}_{shape}", f"stone_brick_{shape}", *args, **kwargs)


def blocks():
    end = dict(hardness=3.0, resistance=9.0, sounds="stone", tool=True)
    add(MATERIALS, "veiled_obsidian", "obsidian", 35.0, 1200.0)
    add(MATERIALS, "ender_shard_ore", "lapis_ore", 3.0, 9.0)
    add(MATERIALS, "aurorite_ore", "diamond_ore", 4.0, 9.0, 5)
    add(MATERIALS, "voidite_ore", "ancient_debris", 40.0, 1200.0)
    add(MATERIALS, "aurorite_block", "diamond_block", 5.0, 6.0, 12, "amethyst_block")
    add(MATERIALS, "voidite_block", "netherite_block", 55.0, 1200.0)
    add(MATERIALS, "dragon_scale_block", "netherite_block", 50.0, 1200.0)
    add(MATERIALS, "solarite_ore", "emerald_ore", 4.5, 9.0, 6)
    add(MATERIALS, "solarite_block", "diamond_block", 5.0, 6.0, 15, "amethyst_block")

    family("polished_end_stone", "end_stone_bricks", 3.0, 9.0, sounds="stone")
    for name in ("cracked_end_stone_bricks", "chiseled_end_stone_bricks"):
        add(BUILDING, name, "end_stone_bricks")
    for name in ("cracked_purpur_block", "chiseled_purpur"):
        add(BUILDING, name, "purpur_block")
    add(BUILDING, "purpur_lantern", "sea_lantern")
    family("aurorite_bricks", "diamond_block", 5.0, 6.0, 8, "amethyst_block", singular="aurorite_brick")
    add(BUILDING, "aurorite_glass", "glass", light=7)
    add(BUILDING, "aurorite_lamp", "sea_lantern", sounds="amethyst_block")
    add(BUILDING, "violet_basalt", "basalt")
    add(BUILDING, "polished_violet_basalt", "polished_basalt")
    add(BUILDING, "smooth_violet_basalt", "smooth_basalt")
    add(BUILDING, "polished_veiled_obsidian", "obsidian", 35.0, 1200.0)
    family("builder_bricks", "deepslate_bricks", 8.0, 1200.0, sounds="deepslate_bricks", singular="builder_brick")
    add(BUILDING, "cracked_builder_bricks", "deepslate_bricks", 8.0, 1200.0)
    add(BUILDING, "chiseled_builder_bricks", "deepslate_bricks", 8.0, 1200.0, 6)
    for name, template in {
        "log": "stem", "wood": "hyphae", "planks": "planks", "stairs": "stairs", "slab": "slab", "fence": "fence",
        "fence_gate": "fence_gate", "door": "door", "trapdoor": "trapdoor", "button": "button",
        "pressure_plate": "pressure_plate", "shelf": "shelf"}.items():
        add(BUILDING, f"chorus_{name}", f"crimson_{template}")
        if name in ("log", "wood"):
            add(BUILDING, f"stripped_chorus_{name}", f"stripped_crimson_{template}")
    for kind in ("sign", "hanging_sign"):
        wall = "wall_sign" if kind == "sign" else "wall_hanging_sign"
        add(BUILDING, f"chorus_{kind}", f"crimson_{kind}", wood_type=f"{NEW}:chorus", wall_block=f"{NEW}:chorus_{wall}",
            attachment_direction="down" if kind == "sign" else "up", components={"minecraft:max_stack_size": 16})
        block(f"chorus_{wall}", f"crimson_{wall}", wood_type=f"{NEW}:chorus", item=False)
    family("moonstone_bricks", "stone_bricks", 3.0, 9.0, sounds="calcite", singular="moonstone_brick")
    family("ember_bricks", "stone_bricks", 1.5, 6.0, sounds="stone", singular="ember_brick")
    family("dawnstone_bricks", "stone_bricks", 1.5, 6.0, sounds="stone", singular="dawnstone_brick")
    add(BUILDING, "opal_planks", "birch_planks")
    add(BUILDING, "amber_planks", "cherry_planks")

    # A plant is a poppy-like cross; PlantPart gives each its own soil.
    def plant(name, light=None):
        add(NATURE, name, "short_grass", light=light, sounds="short_grass")

    add(NATURE, "end_moss", "end_stone", sounds="moss_block")
    plant("chorus_grass", 3)
    for colour in ("", "azure_", "golden_", "crimson_", "white_"):
        add(NATURE, f"{colour}chorus_bloom", "shroomlight")
    add(NATURE, "frosted_end_stone", "end_stone")
    add(NATURE, "aurorite_cluster", "amethyst_cluster")
    for size in ("large", "medium", "small"):
        add(NATURE, f"{size}_aurorite_bud", f"{size}_amethyst_bud")
    add(NATURE, "void_soil", "end_stone", sounds="soul_soil")
    # Walkable but soft: collision a little under a full block, so standing in it counts as inside.
    add(NATURE, "void_goo", "stone", 0.8, 0.8, 2, "honey_block", False,
        collision_shapes={"default": [[0, 0, 0, 1, 0.8, 1]]}, shapes={"default": [[0, 0, 0, 1, 1, 1]]})
    plant("void_mushroom", 9)
    add(NATURE, "void_mushroom_block", "brown_mushroom_block", light=12)
    add(NATURE, "void_mushroom_stem", "mushroom_stem")
    plant("shadow_reed")
    add(NATURE, "end_sand", "sand")
    add(NATURE, "builder_altar", "lodestone", -1.0, 3600000.0, 10)
    add(NATURE, "plum_stone", "end_stone")
    add(NATURE, "moonstone", "calcite", 3.0, 9.0)
    add(NATURE, "void_slate", "deepslate_bricks", 3.0, 6.0, sounds="deepslate")
    add(NATURE, "end_sandstone", "sandstone")
    add(NATURE, "weathered_end_stone", "end_stone")
    add(NATURE, "star_snow", "snow_block", light=2)
    add(NATURE, "star_ice", "packed_ice", light=4)
    add(NATURE, "frozen_star", "sea_lantern", sounds="amethyst_block")
    plant("frost_fern", 4)
    add(NATURE, "amber_stone", "end_stone")
    add(NATURE, "amber_moss", "end_stone", sounds="moss_block")
    add(NATURE, "amber_log", "cherry_log")
    add(NATURE, "amber_leaves", "cherry_leaves", light=5)
    add(NATURE, "amber_block", "shroomlight", sounds="amethyst_block")
    plant("amber_bloom", 7)
    add(NATURE, "ember_ash", "soul_soil", sounds="sand")
    add(NATURE, "ember_stone", "blackstone")
    add(NATURE, "smoldering_stone", "magma_block")
    add(NATURE, "charred_log", "crimson_stem")
    plant("cinder_grass", 5)
    block("dawn_portal", "glass", -1.0, 3600000.0, 15, "glass", item=False, occludes=False,
          collision_shapes={"default": []}, push_reaction="IMMOVEABLE")
    add(NATURE, "dawnstone", "stone")
    add(NATURE, "dawn_soil", "dirt")
    add(NATURE, "dawn_grass", "dirt", 0.6, 0.6, sounds="grass_block")
    plant("dawn_tallgrass")
    plant("dawn_flower", 6)
    add(NATURE, "opal_log", "birch_log")
    add(NATURE, "opal_leaves", "cherry_leaves")
    add(NATURE, "sunstone", "dripstone_block")


ITEMS = []
FIRE = {"minecraft:damage_resistant": {"types": "#minecraft:is_fire"}}
GLINT = {"minecraft:enchantment_glint_override": True}


def item(name, template="amethyst_shard", rarity="common", stack=None, tab=ITEMS, **components):
    value = {"template": f"minecraft:{template}"}
    merged = {}
    for part in components.pop("parts", ()):
        merged.update(part)
    if rarity != "common":
        value["rarity"] = rarity
    if stack:
        value["max_stack_size"] = stack
    if merged:
        value["components"] = merged
    write(DATA / NEW / "horizon/item" / f"{name}.json", value)
    tab.append(f"{NEW}:{name}")


def modifier(attribute, amount, slot, id):
    return {"type": f"minecraft:{attribute}", "amount": amount, "operation": "add_value", "slot": slot, "id": id}


def weapon(damage, speed):
    return {"minecraft:attribute_modifiers": [
        modifier("attack_damage", damage, "mainhand", "minecraft:base_attack_damage"),
        modifier("attack_speed", speed, "mainhand", "minecraft:base_attack_speed")]}


def durable(durability, enchantability, repair):
    return {"minecraft:max_damage": durability, "minecraft:enchantable": {"value": enchantability},
            "minecraft:repairable": {"items": f"#{NEW}:{repair}"}}


def tool(kind, speed, incorrect):
    return {"minecraft:tool": {"rules": [
        {"blocks": f"#{NEW}:{incorrect}", "correct_for_drops": False},
        {"blocks": f"#minecraft:mineable/{kind}", "speed": speed, "correct_for_drops": True}]}}


def gear():
    # name, tool durability, speed, attack bonus, enchantability, armour factor, helmet/chest/legs/boots, toughness, knockback
    for name, uses, speed, bonus, ench, factor, armour, tough, kb, rarity in (
            ("voidite", 2600, 10.0, 5.0, 18, 42, (3, 9, 7, 3), 3.5, 0.15, "uncommon"),
            ("dragon_scale", 3400, 11.0, 6.0, 22, 50, (4, 10, 8, 4), 4.5, 0.2, "epic")):
        wear = durable(uses, ench, f"{name}_tool_materials")
        item(f"{name}_sword", "netherite_sword", rarity, parts=[wear, weapon(3 + bonus, -2.4)])
        for kind, damage, rate in (("pickaxe", 1, -2.8), ("axe", 5, -3.0), ("shovel", 1.5, -3.0), ("hoe", -5, 0.0)):
            item(f"{name}_{kind}", f"netherite_{kind}", rarity,
                 parts=[wear, weapon(damage + bonus, rate), tool(kind, speed, f"incorrect_for_{name}_tool")])
        for piece, slot, per, value in (("helmet", "head", 11, armour[0]), ("chestplate", "chest", 16, armour[1]),
                                        ("leggings", "legs", 15, armour[2]), ("boots", "feet", 13, armour[3])):
            id = f"minecraft:armor.{piece}"
            item(f"{name}_{piece}", f"netherite_{piece}", rarity, parts=[
                durable(factor * per, ench, f"repairs_{name}_armor"),
                {"minecraft:equippable": {"slot": slot, "asset_id": f"{NEW}:{name}",
                                          "equip_sound": "minecraft:item.armor.equip_netherite"},
                 "minecraft:attribute_modifiers": [
                     modifier("armor", value, slot, id), modifier("armor_toughness", tough, slot, id),
                     modifier("knockback_resistance", kb, slot, id)]}])


def meal(nutrition, saturation, drink, *effects):
    consumable = {"on_consume_effects": [{"type": "minecraft:apply_effects", "effects": [
        {"id": f"minecraft:{id}", "duration": ticks, "amplifier": amplifier, "show_icon": True}
        for id, ticks, amplifier in effects]}]}
    if drink:
        consumable.update(animation="drink", sound="minecraft:entity.generic.drink", has_consume_particles=False)
    return {"minecraft:food": {"nutrition": nutrition, "saturation": round(nutrition * saturation * 2, 2),
                               "can_always_eat": True}, "minecraft:consumable": consumable}


def items():
    item("codex", "book", "epic", 1)
    item("ender_shard")
    item("void_pearl", "snowball", "uncommon", 16)
    item("aurorite_shard")
    item("voidite_fragment", parts=[FIRE])
    item("voidite_ingot", rarity="uncommon", parts=[FIRE])
    item("dragon_scale", rarity="rare", parts=[FIRE])
    item("voidite_upgrade_smithing_template", rarity="uncommon")
    item("draconic_upgrade_smithing_template", rarity="epic")
    gear()
    item("worm_fang", rarity="epic", parts=[FIRE])
    item("queen_shell", rarity="epic", parts=[FIRE])
    item("sanctuary_key", rarity="epic", stack=1, parts=[FIRE, GLINT])
    item("builders_heart", rarity="epic", stack=1, parts=[FIRE, GLINT])
    item("void_blade", "netherite_sword", "epic",
         parts=[durable(4000, 25, "dragon_scale_tool_materials"), weapon(12, -2.4)])
    item("ember_shard", parts=[FIRE])
    item("solarite", rarity="uncommon")
    item("star_spyglass", rarity="rare", stack=1)
    item("void_amulet", rarity="epic", stack=1, parts=[GLINT, {"minecraft:max_damage": 8}])
    item("runic_hammer", "netherite_pickaxe", "rare", parts=[
        durable(2600, 18, "voidite_tool_materials"), weapon(7, -3.3), tool("pickaxe", 10.0, "incorrect_for_voidite_tool")])
    item("frost_bow", "bow", "rare", stack=1, parts=[
        {"minecraft:max_damage": 640, "minecraft:enchantable": {"value": 1}}])
    item("ember_heart", rarity="rare", stack=1, parts=[FIRE])
    item("ray_feather", rarity="rare", stack=1)
    item("builders_scepter", rarity="epic", stack=1, parts=[FIRE, GLINT, {"minecraft:max_damage": 250}])
    item("golden_chorus_fruit", rarity="uncommon",
         parts=[meal(6, 1.0, False, ("slow_falling", 1200, 0), ("regeneration", 200, 1))])
    item("amber_honey", rarity="uncommon", stack=16,
         parts=[meal(8, 0.8, True, ("absorption", 2400, 1), ("haste", 2400, 1))])
    item("solar_apple", rarity="rare", parts=[
        meal(6, 1.2, False, ("fire_resistance", 3600, 0), ("regeneration", 300, 1), ("strength", 1200, 0))])
    item("crystal_shard", tab=[])  # the look of the crystal enderman's projectile


# name: template, box, attributes, extra keys. The Rust side adds what each one does.
# Template, box, attributes, experience (the template's own reward is TEMPLATE_XP). A ravager is the plain
# melee monster: no gear, babies, sunburn or villager hunt once its goals are replaced (src/mobs).
ERRANT = ("wandering_trader", (0.78, 2.53), dict(max_health=30, movement_speed=0.5), 0)
DRAGON = ("ravager", (5.0, 2.8), dict(max_health=500, attack_damage=16, armor=10, follow_range=80, knockback_resistance=1), 800)
MOBS = {
    "void_ray": ("phantom", (0.9, 0.5), dict(max_health=26, attack_damage=5, follow_range=48), 10),
    "crystal_enderman": ("enderman", (0.6, 2.9), dict(max_health=40, attack_damage=7, armor=4, movement_speed=0.26,
                                                      knockback_resistance=0.5), 12),
    "void_creeper": ("endermite", (1.04, 0.78), dict(max_health=28, attack_damage=5, movement_speed=0.27, armor=2), 8),
    "obsidian_beetle": ("spider", (0.91, 0.585), dict(max_health=22, armor=14, attack_damage=4, movement_speed=0.32,
                                                      knockback_resistance=0.6), 6),
    "errant": ERRANT,
    "errant_smith": ERRANT,
    "errant_gardener": ERRANT,
    "void_worm": ("ravager", (2.0, 2.0), dict(max_health=300, attack_damage=16, armor=6, follow_range=64,
                                             knockback_resistance=1), 250),
    "shulker_queen": ("ravager", (3.2, 3.4), dict(max_health=400, attack_damage=10, armor=8, follow_range=48,
                                                 movement_speed=0.2, knockback_resistance=1), 300),
    "void_guardian": ("ravager", (1.4, 4.5), dict(max_health=700, attack_damage=16, attack_knockback=1.5, armor=14,
                                                 follow_range=48, movement_speed=0.3, knockback_resistance=1,
                                                 step_height=1.5), 600),
    "void_shade": ("ravager", (1.0, 3.2), dict(max_health=1, attack_damage=6, movement_speed=0.34, follow_range=32,
                                              attack_knockback=0, step_height=1), 0),
    "aurora_dragon": DRAGON,
    "void_dragon": DRAGON,
    "obsidian_dragon": DRAGON,
    "frost_stalker": ("stray", (0.6, 1.99), dict(max_health=30, armor=4, movement_speed=0.28, follow_range=24), 8),
    "amber_golem": ("wolf", (1.19, 2.3), dict(max_health=80, attack_damage=15, movement_speed=0.27, knockback_resistance=1,
                                             step_height=1), 0),
    "cinder_wraith": ("blaze", (0.6, 1.8), dict(max_health=30, attack_damage=7, movement_speed=0.25, follow_range=48,
                                               armor=4), 12),
    "builder_sentinel": ("ravager", (1.4, 2.7), dict(max_health=90, attack_damage=11, armor=8, movement_speed=0.26,
                                                    follow_range=24, knockback_resistance=1, attack_knockback=0), 20),
    "builder_colossus": ("ravager", (2.1, 4.05), dict(max_health=260, attack_damage=18, armor=8, movement_speed=0.26,
                                                     follow_range=24, knockback_resistance=1, step_height=1.5), 80),
    "builder_specter": ("vex", (0.4, 0.8), dict(max_health=20, attack_damage=5), 6),
    "aurochs": ("wolf", (1.08, 1.68), dict(max_health=16, movement_speed=0.2), 2),
    "dawn_sprite": ("parrot", (0.35, 0.6), dict(max_health=20), 0),
    "dawn_jelly": ("guardian", (0.8, 0.8), dict(max_health=10, movement_speed=0.2), 2),
}
TEMPLATE_XP = {"phantom": 5, "enderman": 5, "endermite": 3, "spider": 5, "ravager": 20, "stray": 5, "blaze": 10,
               "vex": 3, "guardian": 10, "wolf": 2, "parrot": 2, "wandering_trader": 1}
PEACEFUL = {"errant", "errant_smith", "errant_gardener", "amber_golem", "aurochs", "dawn_sprite", "dawn_jelly"}
VOICES = {"void_worm": "worm", "shulker_queen": "queen", "void_guardian": "guardian",
          "aurora_dragon": "dragon", "void_dragon": "dragon", "obsidian_dragon": "dragon"}


def mobs():
    eggs = []
    for name, (template, (width, height), attributes, xp) in MOBS.items():
        value = {"template": f"minecraft:{template}", "width": width, "height": height,
                 "attributes": {f"minecraft:{k}": float(v) for k, v in attributes.items()},
                 "allowed_in_peaceful": name in PEACEFUL,
                 # The game cuts the product to a whole number: a hair above lands on the wanted one.
                 "experience_multiplier": round(xp / TEMPLATE_XP[template] + 0.001, 4) if xp else 0.0}
        if voice := VOICES.get(name):
            prefix = f"{NEW}:boss.{voice}"
            value["sounds"] = {"ambient": "none" if voice == "dragon" else f"{prefix}.ambient",
                               "hurt": f"{prefix}.hurt", "death": f"{prefix}.death", "step": "none", "volume": 3.0}
        elif name == "aurochs":
            value["sounds"] = {k: f"minecraft:entity.cow.{k}" for k in ("ambient", "hurt", "death", "step")}
        elif name in ("dawn_sprite", "dawn_jelly"):
            kind = "allay" if name == "dawn_sprite" else "glow_squid"
            value["sounds"] = {"ambient": "minecraft:entity.allay.ambient_without_item" if kind == "allay" else
                               "minecraft:entity.glow_squid.ambient",
                               "hurt": f"minecraft:entity.{kind}.hurt", "death": f"minecraft:entity.{kind}.death"}
        elif name in ("amber_golem", "builder_sentinel", "builder_colossus"):
            value["sounds"] = {"ambient": "none", "hurt": "minecraft:entity.iron_golem.hurt",
                               "death": "minecraft:entity.iron_golem.death", "step": "minecraft:entity.iron_golem.step"}
        elif name == "void_creeper":
            value["sounds"] = {"ambient": "minecraft:entity.silverfish.ambient", "hurt": "minecraft:entity.endermite.hurt",
                               "death": "minecraft:entity.endermite.death", "step": "minecraft:entity.silverfish.step"}
        elif name == "void_shade":
            value["sounds"] = {"ambient": "none", "hurt": "minecraft:entity.vex.hurt",
                               "death": "minecraft:entity.vex.death", "step": "none"}
        write(DATA / NEW / "horizon/entity_type" / f"{name}.json", value)
        if name != "void_shade":
            egg = f"{name}_spawn_egg"
            item(egg, "zombie_spawn_egg", tab=eggs, parts=[{"minecraft:entity_data": {"id": f"{NEW}:{name}"}}])
    for name, thrown, damage in (("void_pearl", "void_pearl", 0.0), ("crystal_shard", "crystal_shard", 3.0)):
        write(DATA / NEW / "horizon/entity_type" / f"{name}.json",
              {"template": "minecraft:snowball", "item": f"{NEW}:{thrown}", "damage": damage})
    loot = DATA / NEW / "loot_table/entities"
    shutil.copy(loot / "builder_sentinel.json", loot / "builder_colossus.json")
    return eggs


def tabs(eggs):
    for name, icon, content in (("main", "voidite_ingot", ITEMS[:1] + MATERIALS + ITEMS[1:]),
                                ("building", "chiseled_builder_bricks", BUILDING),
                                ("nature", "aurorite_cluster", NATURE + eggs)):
        write(DATA / NEW / "horizon/creative_tab" / f"{name}.json",
              {"title": f"itemGroup.{NEW}.{name}", "icon": f"{NEW}:{icon}", "items": content})


def world():
    """What the Java mod did in code or by replacing the game's own files, as data of our own."""
    folder = DATA / NEW / "worldgen"
    edit = lambda path, change: write(path, change(json.loads(path.read_text(encoding="utf-8"))))

    # One structure type draws every layout.
    for path in (folder / "structure").glob("*.json"):
        edit(path, lambda d: {("layout" if k == "dungeon" else k): v for k, v in d.items()} | {
            "type": f"{NEW}:builder_structure"})
    ours = [f"{NEW}:{b}" for b in ("chorus_forest", "crystal_fields", "void_marsh", "obsidian_desert", "star_glacier",
                                   "amber_grove", "ember_wastes")]
    city = json.loads((SRC / "data/minecraft/worldgen/structure/end_city.json").read_text().replace(OLD, NEW))
    city["biomes"] = ours + ["minecraft:end_highlands", "minecraft:end_midlands"]
    write(folder / "structure/builder_city.json", city)
    write(folder / "structure/builder_ruin.json", {
        "type": f"{NEW}:builder_structure", "layout": "ruin", "biomes": [f"{NEW}:obsidian_desert"],
        "spawn_overrides": {}, "step": "surface_structures", "terrain_adaptation": "none"})
    for name, spacing, separation, salt, extra in (
            # Not the end cities' own 20: every place would then be within the 8 chunks kept free around one.
            ("builder_city", 23, 11, 48120937, {"exclusion_zone": {"other_set": "minecraft:end_cities", "chunk_count": 8}}),
            ("builder_ruin", 3, 1, 51730264, {})):
        write(folder / "structure_set" / f"{name}.json", {
            "placement": {"type": "minecraft:random_spread", "salt": salt, "separation": separation,
                          "spacing": spacing, **extra},
            "structures": [{"structure": f"{NEW}:{name}", "weight": 1}]})
    write(DATA / NEW / "tags/worldgen/structure/builder_cities.json", {"values": [f"{NEW}:builder_city"]})
    path = DATA / NEW / "advancement/main/builder_city.json"
    path.write_text(path.read_text(encoding="utf-8").replace("minecraft:end_city", f"{NEW}:builder_city"), encoding="utf-8")

    # The portal has no item to drop.
    (DATA / NEW / "loot_table/blocks/dawn_portal.json").unlink()

    # The ground pass comes first in every biome; the End's ores last in their own steps.
    write(folder / "feature/ground.json", {"type": f"{NEW}:ground"})
    write(folder / "placed_feature/ground.json", {"feature": f"{NEW}:ground", "placement": []})
    ores = [f"{NEW}:{o}" for o in ("ore_ender_shard", "ore_aurorite", "veiled_obsidian_blob")]
    for path in (folder / "biome").glob("*.json"):
        biome = json.loads(path.read_text(encoding="utf-8"))
        steps = biome["features"]
        steps[0].insert(0, f"{NEW}:ground")
        if f"{NEW}:builder_ruin" in steps[4]:
            steps[4].remove(f"{NEW}:builder_ruin")
        if f"{NEW}:{path.stem}" in ours:
            steps[6] += ores
            steps[7].append(f"{NEW}:ore_voidite")
        write(path, biome)
    outer = [f"minecraft:{b}" for b in ("end_highlands", "end_midlands", "end_barrens", "small_end_islands")]
    for name, biomes, features, step in (
            ("ground", outer, [f"{NEW}:ground"], "raw_generation"),
            ("ores", outer, ores, "underground_ores"),
            ("main_island_ores", ["minecraft:the_end"], ores[:1], "underground_ores"),
            ("voidite", outer, [f"{NEW}:ore_voidite"], "underground_decoration")):
        write(DATA / NEW / "neoforge/biome_modifier" / f"{name}.json", {
            "type": "neoforge:add_features", "biomes": biomes, "features": features, "step": step})
    # Mods may only name one of the game's rules, and it is what the land is made of: end stone, which the mod's own
    # "ground" feature turns into dawnstone, soil and bedrock.
    # Nor may it carry the game's own tables: the land comes from the overworld's functions by name, the water under it
    # from these constants (dry caves, seas filled to their level).
    edit(folder / "noise_settings/dawn.json", lambda d: {k: v for k, v in d.items() if k not in ("debug_functions", "spawn_target", "default_block")} | {
        "material_rule": "minecraft:end",
        "aquifers": {"barrier": 0.0, "exclusion": 0.0, "fluid_level_floodedness": -1.0, "fluid_level_spread": 0.0, "lava": 0.0,
                     "surface_level": "minecraft:overworld/preliminary_surface_level"}})

    edit(DATA / "minecraft/tags/block/overworld_carver_replaceables.json", lambda d: d | {"values": ["minecraft:end_stone"]})

    # The world type that has our biomes in its End.
    noise = lambda type, settings, source: {"type": type, "generator": {
        "type": "minecraft:noise", "settings": settings, "biome_source": source}}
    preset = lambda name: {"type": "minecraft:multi_noise", "preset": name}
    write(folder / "world_preset/papillon_end.json", {"dimensions": {
        "minecraft:overworld": noise("minecraft:overworld", "minecraft:overworld", preset("minecraft:overworld")),
        "minecraft:the_nether": noise("minecraft:the_nether", "minecraft:nether", preset("minecraft:nether")),
        "minecraft:the_end": noise("minecraft:the_end", "minecraft:end", {
            "type": f"{NEW}:outer_islands", "base": {"type": "minecraft:the_end"}, "config": {}})}})
    write(DATA / "minecraft/tags/worldgen/world_preset/normal.json", {"values": [f"{NEW}:papillon_end"]})


def trades():
    """Each trade's goods as a loot table (a map must be drawn where the trader stands), its price in src/trades.rs."""
    prices = {}
    for path in sorted((SRC / f"data/{OLD}/villager_trade/errant").rglob("*.json")):
        trade, kind = renamed(path), path.parent.name
        gives = trade["gives"]
        entry = {"type": "minecraft:item", "name": gives["id"]}
        modifier = [{"type": "minecraft:set_count", "count": gives["count"]}] if gives["count"] > 1 else []
        modifier += [m for m in trade.get("given_item_modifier", ()) if m["type"] != "minecraft:filtered"]
        if modifier:
            entry["modifier"] = modifier
        write(DATA / NEW / "loot_table/trade" / kind / path.name, {
            "type": "minecraft:chest", "pools": [{"rolls": 1, "entries": [entry]}]})
        extra = trade.get("additional_wants")
        prices.setdefault(kind, []).append({
            "goods": f"{NEW}:trade/{kind}/{path.stem}", "map": gives["id"] == "minecraft:map" and len(modifier) > 1,
            "price": [[w["id"], w["count"]] for w in (trade["wants"], extra) if w],
            "uses": trade["max_uses"], "xp": trade["xp"]})
    write_trades(prices)


def data():
    copy_json(SRC / f"data/{OLD}", DATA / NEW, skip=("worldgen/material_rule", "worldgen/feature/builder_ruin",
                                                     "worldgen/placed_feature/builder_ruin", "villager_trade",
                                                     "trade_set", "tags/villager_trade"))
    copy_json(SRC / "data/c", DATA / "c")
    copy_json(SRC / "data/minecraft/tags", DATA / "minecraft/tags", skip=("worldgen",))
    for tag in ("incorrect_for_voidite_tool", "incorrect_for_dragon_scale_tool"):
        write(DATA / NEW / "tags/block" / f"{tag}.json", {"values": []})


NAMES = {
    "generator.{}.{}": ("Papillon End Update", "Papillon End Update"),
    "entity.{}.errant_smith": ("Wanderer Smith", "Errant forgeron"),
    "entity.{}.errant_gardener": ("Wanderer Gardener", "Errant jardinier"),
    "item.{}.builder_colossus_spawn_egg": ("Builders' Colossus Spawn Egg", "Œuf d'apparition de colosse des Bâtisseurs"),
    "item.{}.errant_smith_spawn_egg": ("Wanderer Smith Spawn Egg", "Œuf d'apparition d'Errant forgeron"),
    "item.{}.errant_gardener_spawn_egg": ("Wanderer Gardener Spawn Egg", "Œuf d'apparition d'Errant jardinier"),
    "item.{}.crystal_shard": ("Crystal Shard", "Éclat de cristal"),
    "gamerule.category.{}.{}": ("Papillon End Update", "Papillon End Update"),
    "gamerule.{}.kept_items_percent": ("Items kept on death (%)", "Objets gardés à la mort (%)"),
    "gamerule.{}.kept_items_percent.description": ("Share of the inventory's stacks players keep when they die",
                                                    "Part des piles de l'inventaire que les joueurs gardent en mourant"),
    "gamerule.{}.dragon_respawn": ("End Crystals respawn the dragon", "Les cristaux de l'End font revenir le dragon"),
    "gamerule.{}.dragon_respawn.description": ("Off: the Ender Dragon is fought once, the ancient dragons take over",
                                                "Désactivé : l'Ender Dragon ne se combat qu'une fois, les dragons anciens prennent la suite"),
    "{}.setting.discord": ("Papillon Discord", "Discord Papillon"),
    "{}.setting.discord.open": ("Open", "Ouvrir"),
    "{}.setting.discord.tooltip": ("Opens the Papillon mods' Discord in your browser",
                                    "Ouvre le Discord des mods Papillon dans ton navigateur"),
    "codex.{}.back": ("Contents", "Sommaire"),
    "codex.{}.close": ("Close", "Fermer"),
    "codex.{}.next": ("Next", "Suivant"),
    "filled_map.{}.aurora_nest": ("Crystal Tower Map", "Carte de la Tour de cristal"),
    "filled_map.{}.void_nest": ("Void Colosseum Map", "Carte du Colisée du vide"),
    "filled_map.{}.obsidian_nest": ("Obsidian Volcano Map", "Carte du Volcan d'obsidienne"),
    "filled_map.{}.sunken_citadel": ("Queen's Pyramid Map", "Carte de la Pyramide de la Reine"),
    "filled_map.{}.void_chasm": ("Chasm Fortress Map", "Carte de la Forteresse du Gouffre"),
    "filled_map.{}.floating_sanctuary": ("Flying Cathedral Map", "Carte de la Cathédrale volante"),
    "advancements.{}.kill_queen.description": ("Defeat the Shulker Queen under her Pyramid", "Bats la Reine Shulker sous sa Pyramide"),
    "advancements.{}.kill_worm.description": ("Defeat the Void Worm in the Chasm Fortress", "Bats le Ver du Vide dans la Forteresse du Gouffre"),
    "filled_map.{}.errant_town": ("Giant Town Map", "Carte de ville géante"),
    "advancements.{}.town.title": ("City Lights", "Les lumières de la ville"),
    "advancements.{}.town.description": ("Find a giant Wanderer town, spread over nine islands", "Trouve une ville géante d'Errants, étalée sur neuf îles"),
    "advancements.{}.root.title": ("Papillon End Update", "Papillon End Update"),
}


def names():
    """Names of what this version adds, and its own title."""
    for index, code in enumerate(("en_us", "fr_fr")):
        path = ASSETS / NEW / "lang" / f"{code}.json"
        lang = json.loads(path.read_text(encoding="utf-8").replace("End Awakening", "Papillon End Update"))
        lang.update({key.format(NEW, NEW): value[index] for key, value in NAMES.items()})
        write(path, dict(sorted(lang.items())))
    # The game's own bow and bud, with our textures.
    write(ASSETS / NEW / "models/item/frost_bow.json", {
        "parent": "minecraft:item/bow", "textures": {"layer0": f"{NEW}:item/frost_bow"}})
    write(ASSETS / NEW / "models/item/aurorite_bud.json", {"parent": "minecraft:item/amethyst_bud"})
    for name in ("builder_colossus_spawn_egg", "errant_smith_spawn_egg", "errant_gardener_spawn_egg", "crystal_shard"):
        like = "errant_spawn_egg" if name.endswith("egg") else "aurorite_shard"
        for folder in ("items", "models/item"):
            source = ASSETS / NEW / folder / f"{like}.json"
            if source.exists():
                write(ASSETS / NEW / folder / f"{name}.json", json.loads(source.read_text(encoding="utf-8")))


def codex():
    """The Codex as dialogs: a contents page, then one page a chapter of tools/guide.py, in order."""
    key = lambda name: {"translate": f"codex.{NEW}.{name}"}
    paths = [ASSETS / NEW / "lang" / f"{code}.json" for code in ("fr_fr", "en_us")]
    before = [json.loads(path.read_text(encoding="utf-8")) for path in paths]
    prefix = f"codex.{NEW}."
    langs = [{k: v for k, v in lang.items() if not k.startswith(prefix)} for lang in before]
    def text(name, pair=None):
        """A text of the guide, or the original's own under the same name."""
        for i, lang in enumerate(langs):
            lang[prefix + name] = pair[i] if pair else before[i][prefix + name]
        return key(name)
    for name in ("intro.title", "back", "close", "next"):
        text(name)
    show = lambda label, target: {"label": key(label), "width": 100,
                                  "action": {"type": "minecraft:show_dialog", "dialog": f"{NEW}:{target}"}}
    for index, (chapter, icon, title, sections) in enumerate(CHAPTERS):
        text(f"{chapter}.title", title)
        pages = []
        for number, (icon, *section) in enumerate(sections):
            if len(section) == 1:
                head, body = text(f"{section[0]}.title"), text(section[0])
            else:
                head, body = (text(f"{chapter}.{number}{end}", pair) for end, pair in zip((".title", ""), section))
            message = {"contents": {"text": "", "extra": [{**head, "color": "light_purple", "bold": True}, {"text": "\n"}, body]}, "width": 280}
            if icon:
                pages.append({"type": "minecraft:item", "item": {"id": icon}, "description": message, "show_tooltip": True})
            else:
                pages.append({"type": "minecraft:plain_message", **message})
        actions = [show("back", "codex")]
        if index + 1 < len(CHAPTERS):
            actions.append(show("next", f"codex/{CHAPTERS[index + 1][0]}"))
        write(DATA / NEW / "dialog/codex" / f"{chapter}.json", {
            "type": "minecraft:multi_action", "title": key(f"{chapter}.title"), "body": pages, "pause": False,
            "actions": actions, "columns": 2, "exit_action": {"label": key("close"), "width": 100}})
    for path, lang in zip(paths, langs):
        write(path, dict(sorted(lang.items())))
    write(DATA / NEW / "dialog/codex.json", {
        "type": "minecraft:dialog_list", "title": key("intro.title"), "pause": False, "columns": 2, "button_width": 160,
        "dialogs": [f"{NEW}:codex/{c[0]}" for c in CHAPTERS], "exit_action": {"label": key("close"), "width": 100}})
    return CHAPTERS


def towns():
    """The giant towns: where they stand, the map to them, their chest and their advancement."""
    load = lambda path: json.loads(path.read_text(encoding="utf-8"))
    folder = DATA / NEW / "worldgen"
    town = load(folder / "structure/errant_village.json")
    town["layout"] = "town"
    # The game's own outer islands too, for worlds without our biomes.
    town["biomes"] = [b for b in town["biomes"] if "dawn" not in b and "opal" not in b] + [
        f"minecraft:{b}" for b in ("end_highlands", "end_midlands", "end_barrens", "small_end_islands")]
    town["step"] = "top_layer_modification"  # after the trees: none grows on a roof
    write(folder / "structure/errant_town.json", town)
    # src/world/towns.rs works out the same places, to keep everything else off them.
    write(folder / "structure_set/errant_town.json", {
        "placement": {"type": "minecraft:random_spread", "salt": 60431977, "separation": 18, "spacing": 32,
                      "exclusion_zone": {"other_set": "minecraft:end_cities", "chunk_count": 6}},
        "structures": [{"structure": f"{NEW}:errant_town", "weight": 1}]})
    # End cities may start every 20 chunks: a wider zone around each leaves next to no place at all.
    for name, chunks in (("great_city", 5), ("builder_city", 4)):
        path = folder / "structure_set" / f"{name}.json"
        cities = load(path)
        cities["placement"]["exclusion_zone"]["chunk_count"] = chunks
        write(path, cities)
    renamed_as = lambda path: json.loads(path.read_text(encoding="utf-8").replace("errant_village", "errant_town").replace(
        "main/hamlet", "main/village").replace(".village.", ".town."))
    write(DATA / NEW / "tags/worldgen/structure/on_errant_town_maps.json",
          renamed_as(DATA / NEW / "tags/worldgen/structure/on_errant_village_maps.json"))
    maps = DATA / NEW / "loot_table/trade/cartographer"
    write(maps / "errant_town_map.json", renamed_as(maps / "errant_village_map.json"))
    trades = json.loads(TRADES.read_text(encoding="utf-8").removeprefix(RUST).removesuffix('"#;\n'))
    village = next(t for t in trades["cartographer"] if t["goods"].endswith("errant_village_map"))
    trades["cartographer"].append({**village, "goods": village["goods"].replace("village", "town"),
                                   "price": [[f"{NEW}:ender_shard", 18], ["minecraft:compass", 1]]})
    write_trades(trades)
    advancement = renamed_as(DATA / NEW / "advancement/main/village.json")
    advancement["display"]["icon"]["id"] = "minecraft:bell"
    write(DATA / NEW / "advancement/main/town.json", advancement)
    drop = lambda name, least, most, weight=1: {"type": "minecraft:item", "name": name, "weight": weight, "modifier": [
        {"type": "minecraft:set_count", "count": {"type": "minecraft:uniform", "min": least, "max": most}}]}
    write(DATA / NEW / "loot_table/chests/town_hall.json", {"type": "minecraft:chest", "pools": [
        {"rolls": 1, "entries": [drop(f"{NEW}:ender_shard", 24, 40)]},
        {"rolls": 1, "entries": [drop("minecraft:compass", 2, 3)]},
        {"rolls": {"type": "minecraft:uniform", "min": 3, "max": 5}, "entries": [
            drop(f"{NEW}:void_pearl", 2, 4, 3), drop("minecraft:diamond", 2, 5, 3), drop("minecraft:golden_apple", 1, 2, 2),
            drop(f"{NEW}:voidite_fragment", 2, 4, 2)]}]})


def lairs():
    """Loot of the giant dungeons around the bosses. src/world/lairs.rs works out their places too."""
    drop = lambda name, least, most, weight: {"type": "minecraft:item", "name": name, "weight": weight, "modifier": [
        {"type": "minecraft:set_count", "count": {"type": "minecraft:uniform", "min": least, "max": most}}]}
    rolls = lambda least, most, *entries: {"rolls": {"type": "minecraft:uniform", "min": least, "max": most}, "entries": list(entries)}
    common = [drop(f"{NEW}:ender_shard", 3, 8, 12), drop(f"{NEW}:aurorite_shard", 2, 6, 8), drop("minecraft:ender_pearl", 1, 3, 6),
              drop("minecraft:arrow", 8, 20, 6), drop("minecraft:golden_carrot", 3, 6, 6), drop("minecraft:diamond", 1, 2, 3),
              drop(f"{NEW}:voidite_fragment", 1, 2, 3), drop("minecraft:golden_apple", 1, 1, 2)]
    write(DATA / NEW / "loot_table/chests/lair_room.json", {"type": "minecraft:chest", "pools": [rolls(3, 5, *common)]})
    write(DATA / NEW / "loot_table/chests/lair_vault.json", {"type": "minecraft:chest", "pools": [
        rolls(3, 5, *common), rolls(1, 1, drop(f"{NEW}:voidite_ingot", 1, 2, 1)),
        rolls(2, 3, drop("minecraft:diamond", 2, 5, 4), drop(f"{NEW}:void_pearl", 2, 4, 3), drop("minecraft:golden_apple", 1, 2, 3),
              drop(f"{NEW}:solar_apple", 1, 1, 1), drop("minecraft:experience_bottle", 6, 14, 3))]})
    for path in sorted((DATA / NEW / "worldgen/structure").glob("*.json")):
        structure = json.loads(path.read_text(encoding="utf-8"))
        if structure.get("layout") in ("chasm", "citadel", "sanctuary", "aurora_nest", "void_nest", "obsidian_nest"):
            structure["step"] = "top_layer_modification"  # after the trees and the small ruins
            write(path, structure)


def balance():
    """One clear path: voidite, the first two bosses, the ancient dragons, then the Guardian."""
    scale, tables = f"{NEW}:dragon_scale", DATA / NEW / "loot_table"
    def edit(name, change):
        path = tables / f"{name}.json"
        table = json.loads(path.read_text(encoding="utf-8"))
        table["pools"] = change(table["pools"])
        write(path, table)
    entry = lambda name, least, most: {"rolls": 1, "entries": [{"type": "minecraft:item", "name": name, "modifier": [
        {"type": "minecraft:set_count", "count": {"type": "minecraft:uniform", "min": least, "max": most}}]}]}
    drops = lambda pool, name: any(e.get("name") == name for e in pool["entries"])
    # Scales come from dragons, their nests and the two best chests: not from what is looted on the first day.
    for chest in ("builder_city_ship", "builder_city_treasure", "sunken_citadel", "void_chasm", "sanctuary", "dawn_palace"):
        def without(pools):
            assert any(drops(p, scale) for p in pools), chest
            return [{**p, "entries": [e for e in p["entries"] if e.get("name") != scale]} for p in pools]
        edit(f"chests/{chest}", without)
    swap = lambda name, pool: lambda pools: [p for p in pools if not drops(p, name)] + [pool]
    ingot = f"{NEW}:voidite_ingot"
    for boss, least, most in (("void_worm", 2, 3), ("shulker_queen", 2, 4)):
        edit(f"entities/{boss}", lambda pools: swap(scale, entry(ingot, least, most))([p for p in pools if not drops(p, ingot)]))
    for dragon in ("aurora_dragon", "void_dragon", "obsidian_dragon"):
        edit(f"entities/{dragon}", swap(scale, entry(scale, 12, 16)))
    edit("entities/builder_colossus", lambda pools: pools + [entry(ingot, 2, 4)])
    # Nine pieces took nine dragons, one template each: now a template can be copied, with scales.
    draconic = f"{NEW}:draconic_upgrade_smithing_template"
    write(DATA / NEW / "recipe/draconic_upgrade_smithing_template.json", {
        "type": "minecraft:crafting_shaped", "category": "misc", "pattern": ["DSD", "STS", "DSD"],
        "key": {"D": "minecraft:diamond", "S": scale, "T": draconic}, "result": {"id": draconic, "count": 2}})
    path = DATA / NEW / "recipe/sanctuary_key.json"
    key = json.loads(path.read_text(encoding="utf-8"))
    key["ingredients"] += [scale] * 4
    write(path, key)


def assets():
    source = SRC / f"assets/{OLD}"
    for part in ("blockstates", "items", "models", "equipment", "lang"):
        copy_json(source / part, ASSETS / NEW / part)
    write(ASSETS / NEW / "sounds.json", renamed(source / "sounds.json"))
    shutil.copytree(source / "sounds", ASSETS / NEW / "sounds", dirs_exist_ok=True)


if __name__ == "__main__":
    for folder in (DATA, ASSETS):
        shutil.rmtree(folder, ignore_errors=True)
    data()
    world()
    trades()
    assets()
    names()
    towns()
    lairs()
    print("codex", len(codex()), "chapters")
    blocks()
    items()
    tabs(mobs())
    balance()
    print("blocks", len(MATERIALS + BUILDING + NATURE), "items", len(ITEMS))
