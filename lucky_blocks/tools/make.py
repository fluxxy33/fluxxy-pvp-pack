#!/usr/bin/env python3
"""Writes the blocks' data, models and textures, and the surprises' names. Run after a change here."""
import json
import math
import pathlib
import re

from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parent.parent
ID = "lucky_blocks"
GOLD, DROPPER = "minecraft:gold_ingot", "minecraft:dropper"
# block: name, French name, light, (dark, base, light, mark), middle of the recipe, around it
BLOCKS = {
    "lucky_block": ("Lucky Block", "Bloc chanceux", 6, ("a85f00", "f2a900", "ffdf5e", "ffffff"), DROPPER, GOLD),
    "fortune_block": ("Fortune Block", "Bloc de fortune", 8, ("0d6b35", "22b85a", "8bf5a6", "ffffff"), f"{ID}:lucky_block", "minecraft:emerald"),
    "cursed_block": ("Cursed Block", "Bloc maudit", 3, ("1d0f2b", "3f2160", "7b3fb0", "ff5470"), f"{ID}:lucky_block", "minecraft:rotten_flesh"),
    "infernal_block": ("Infernal Block", "Bloc infernal", 10, ("3b0d0d", "8e1f14", "f0641e", "ffe08a"), f"{ID}:lucky_block", "minecraft:magma_block"),
    "void_block": ("Void Block", "Bloc du vide", 8, ("120a24", "2b1a4d", "9a63e8", "e8fbc8"), f"{ID}:lucky_block", "minecraft:ender_pearl"),
    "rainbow_block": ("Rainbow Block", "Bloc arc-en-ciel", 12, None, "minecraft:nether_star", f"{ID}:lucky_block"),
}
MARK = ["..####..", ".##..##.", ".....##.", "....##..", "...##...", "........", "...##...", "...##..."]


def rgb(color):
    return tuple(int(color[i : i + 2], 16) for i in (0, 2, 4))


def mix(a, b, t):
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


def hue(turn):
    return tuple(round(255 * (0.62 + 0.38 * math.cos(math.tau * (turn - i / 3)))) for i in range(3))


def face(colors, frame=0, frames=1):
    """A bevelled block with studs, a question mark and a glint that crosses it."""
    image = Image.new("RGB", (16, 16))
    for y in range(16):
        for x in range(16):
            if colors:
                dark, base, light, mark = map(rgb, colors)
            else:
                base = hue((x + y) / 30 + frame / frames)
                dark, light, mark = mix(base, (0, 0, 0), 0.5), mix(base, (255, 255, 255), 0.45), (255, 255, 255)
            edge = min(x, y, 15 - x, 15 - y)
            color = mix(base, light, max(0, 0.32 - (x + y) / 60))
            if edge == 0:
                color = dark
            elif edge == 1:
                color = light if x == 1 or y == 1 else mix(base, dark, 0.55)
            if (x, y) in {(3, 3), (12, 3), (3, 12), (12, 12)}:
                color = dark
            on = lambda u, v: 0 <= u < 8 and 0 <= v < 8 and MARK[v][u] == "#"
            if on(x - 4, y - 4):
                color = mark
            elif on(x - 5, y - 5):
                color = mix(dark, (0, 0, 0), 0.35)
            glint = (x + y) - (frame * 3 - 4)
            if edge and frame * 3 < 36 and 0 <= glint <= 2:
                color = mix(color, (255, 255, 255), 0.45)
            image.putpixel((x, y), color)
    return image


def write(path, data):
    path = ROOT / path
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def title(words):
    return words.replace("_", " ").capitalize()


def main():
    english = {}
    french = {}
    frames = 32
    for name, (en, fr, light, colors, middle, around) in BLOCKS.items():
        strip = Image.new("RGB", (16, 16 * frames))
        for i in range(frames):
            strip.paste(face(colors, i, frames), (0, 16 * i))
        out = ROOT / f"assets/{ID}/textures/block/{name}.png"
        out.parent.mkdir(parents=True, exist_ok=True)
        strip.save(out, optimize=True)
        write(f"assets/{ID}/textures/block/{name}.png.mcmeta", {"animation": {"frametime": 2, "interpolate": True}})
        model = f"{ID}:block/{name}"
        write(f"assets/{ID}/models/block/{name}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": model}})
        write(f"assets/{ID}/blockstates/{name}.json", {"variants": {"": {"model": model}}})
        write(f"assets/{ID}/items/{name}.json", {"model": {"type": "minecraft:model", "model": model}})
        block = {"template": "minecraft:gold_block", "properties": {"hardness": 0.4, "explosion_resistance": 1200.0, "light": light, "requires_tool": False}}
        write(f"data/{ID}/horizon/block/{name}.json", block)
        write(f"data/{ID}/recipe/{name}.json", {
            "type": "minecraft:crafting_shaped", "category": "misc",
            "key": {"#": around, "o": middle}, "pattern": ["###", "#o#", "###"],
            "result": {"id": f"{ID}:{name}", "count": 1},
        })
        english[f"block.{ID}.{name}"], french[f"block.{ID}.{name}"] = en, fr
    write(f"data/{ID}/horizon/creative_tab/{ID}.json", {"title": f"itemGroup.{ID}", "icon": f"{ID}:lucky_block", "items": [f"{ID}:{b}" for b in BLOCKS]})

    # In the world: one on the ground now and then, the themed ones in their dimension.
    places = {
        "lucky_block": ("#minecraft:is_overworld", 45, "WORLD_SURFACE_WG"),
        "infernal_block": ("#minecraft:is_nether", 14, None),
        "void_block": ("#minecraft:is_end", 30, "WORLD_SURFACE_WG"),
    }
    for name, (biomes, chance, surface) in places.items():
        write(f"data/{ID}/worldgen/feature/{name}.json", {"type": "minecraft:simple_block", "to_place": {"id": f"{ID}:{name}"}})
        height = [{"type": "minecraft:heightmap", "heightmap": surface}] if surface else [
            {"type": "minecraft:height_range", "height": {"type": "minecraft:uniform", "min_inclusive": {"absolute": 32}, "max_inclusive": {"absolute": 100}}},
            {"type": "minecraft:environment_scan", "direction_of_search": "down", "max_steps": 24,
             "target_condition": {"type": "minecraft:solid"}, "allowed_search_condition": {"type": "minecraft:matching_blocks", "blocks": "minecraft:air"}},
            {"type": "minecraft:offset", "x": 0, "y": 1, "z": 0},
        ]
        on_ground = {"type": "minecraft:block_predicate_filter", "predicate": {"type": "minecraft:all_of", "predicates": [
            {"type": "minecraft:matching_blocks", "blocks": "minecraft:air"},
            {"type": "minecraft:solid", "offset": [0, -1, 0]},
        ]}}
        write(f"data/{ID}/worldgen/placed_feature/{name}.json", {"feature": f"{ID}:{name}", "placement": [
            {"type": "minecraft:rarity_filter", "chance": chance}, {"type": "minecraft:in_square"}, *height, {"type": "minecraft:biome"}, on_ground]})
        write(f"data/{ID}/neoforge/biome_modifier/{name}.json", {"type": "neoforge:add_features", "biomes": biomes, "features": [f"{ID}:{name}"], "step": "vegetal_decoration"})

    write(f"data/{ID}/loot_table/entities/piggy_bank.json", {"type": "minecraft:entity", "pools": [
        {"rolls": 3, "entries": [
            {"type": "minecraft:item", "name": item, "weight": weight, "functions": [{"function": "minecraft:set_count", "count": {"type": "minecraft:uniform", "min": low, "max": high}}]}
            for item, weight, low, high in (("minecraft:gold_ingot", 6, 4, 12), ("minecraft:emerald", 4, 3, 9), ("minecraft:diamond", 2, 1, 4))]}]})
    write(f"data/{ID}/tags/block/lucky.json", {"values": [f"{ID}:{b}" for b in BLOCKS]})
    steps = {"root": ("lucky_block", None, "task"), "rainbow": ("rainbow_block", "root", "goal"), "jackpot": ("fortune_block", "root", "challenge"), "doom": ("cursed_block", "root", "challenge")}
    for name, (icon, parent, frame) in steps.items():
        made = {"display": {"icon": {"id": f"{ID}:{icon}"}, "title": {"translate": f"advancements.{ID}.{name}.title"}, "description": {"translate": f"advancements.{ID}.{name}.description"}, "frame": frame},
                "criteria": {"done": {"trigger": "minecraft:impossible"}}}
        if parent:
            made["parent"] = f"{ID}:{parent}"
        else:
            made["display"]["background"] = "minecraft:block/gold_block"
        write(f"data/{ID}/advancement/{name}.json", made)

    names = dict(line.split("=", 1) for line in (ROOT / "tools/noms.txt").read_text(encoding="utf-8").split("\n") if "=" in line)
    for at in re.findall(r"^\[(\w+) ", (ROOT / "data/lucky_blocks/outcomes.txt").read_text(), re.M):
        english[f"{ID}.outcome.{at}"], french[f"{ID}.outcome.{at}"] = title(at) + "!", names[at] + " !"
    english |= {key: en for key, (en, _) in TEXTS.items()}
    french |= {key: fr for key, (_, fr) in TEXTS.items()}
    write(f"assets/{ID}/lang/en_us.json", english)
    write(f"assets/{ID}/lang/fr_fr.json", french)


TEXTS = {
    f"itemGroup.{ID}": ("Lucky Blocks", "Blocs chanceux"),
    f"{ID}.item.sword": ("Lucky Blade", "Lame chanceuse"),
    f"{ID}.item.pickaxe": ("Lucky Pick", "Pioche chanceuse"),
    f"{ID}.item.bow": ("Lucky Bow", "Arc chanceux"),
    f"{ID}.item.mace": ("Lucky Hammer", "Marteau chanceux"),
    f"{ID}.item.trident": ("Lucky Trident", "Trident chanceux"),
    f"{ID}.item.rod": ("Lucky Rod", "Canne chanceuse"),
    f"{ID}.item.boots": ("Lucky Boots", "Bottes chanceuses"),
    f"{ID}.item.dirt": ("Better luck next time", "Plus de chance la prochaine fois"),
    f"{ID}.mob.trader": ("Generous Gerald", "Gérald le Généreux"),
    f"{ID}.mob.guardian": ("Treasure Guardian", "Gardien du trésor"),
    f"{ID}.mob.piggy": ("Piggy Bank", "Tirelire"),
    f"{ID}.mob.duelist": ("Sir Lucky", "Sire Chanceux"),
    f"{ID}.command.unknown": ("No such surprise: /luckyblock list names them all", "Surprise inconnue : /luckyblock list les donne toutes"),
    f"gamerule.category.{ID}.{ID}": ("Lucky Blocks", "Blocs chanceux"),
    f"gamerule.{ID}.surprises_change_blocks": ("Surprises may change blocks", "Les surprises peuvent modifier les blocs"),
    f"gamerule.{ID}.surprises_change_blocks.description": ("Off: no explosion, no trap and no building", "Désactivé : ni explosion, ni piège, ni construction"),
    f"gamerule.{ID}.bad_surprises_percent": ("Bad surprises (%)", "Mauvaises surprises (%)"),
    f"gamerule.{ID}.bad_surprises_percent.description": ("0 for none, 100 for the usual share, more for a harder game", "0 pour aucune, 100 pour la part normale, plus pour un jeu plus dur"),
    f"advancements.{ID}.root.title": ("Feeling Lucky?", "La chance du débutant"),
    f"advancements.{ID}.root.description": ("Break a Lucky Block", "Casser un bloc chanceux"),
    f"advancements.{ID}.rainbow.title": ("Three at Once", "Trois d'un coup"),
    f"advancements.{ID}.rainbow.description": ("Break a Rainbow Block", "Casser un bloc arc-en-ciel"),
    f"advancements.{ID}.jackpot.title": ("Jackpot", "Jackpot"),
    f"advancements.{ID}.jackpot.description": ("Get one of the best surprises", "Tomber sur une des meilleures surprises"),
    f"advancements.{ID}.doom.title": ("You Asked for It", "Tu l'as cherché"),
    f"advancements.{ID}.doom.description": ("Get one of the worst surprises", "Tomber sur une des pires surprises"),
}

if __name__ == "__main__":
    main()
