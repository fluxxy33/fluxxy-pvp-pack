#!/usr/bin/env python3
"""Paints the textures and writes the data files and texts. Run after a change here."""
import json
import pathlib
import random

from PIL import Image

from sounds import SOUNDS

ROOT = pathlib.Path(__file__).resolve().parent.parent
ID = "something_in_the_dark"
random.seed(1209)


def write(path, data):
    path = ROOT / path
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def save(image, path):
    path = ROOT / f"assets/{ID}/textures/{path}.png"
    path.parent.mkdir(parents=True, exist_ok=True)
    image.save(path, optimize=True)


def skin():
    """The creature: grey, dry skin, a pale face and a dark mouth. Boxes are laid out as the game's."""
    image = Image.new("RGBA", (64, 64))
    pixel = image.load()

    def fill(x, y, w, h, base, spread=7, dark_to=0.0):
        for j in range(h):
            for i in range(w):
                shade = random.randint(-spread, spread) - int(dark_to * j / max(h - 1, 1) * 34)
                if random.random() < 0.08:
                    shade -= 12
                pixel[x + i, y + j] = tuple(max(0, min(255, c + shade)) for c in base) + (255,)

    hide, pale = (74, 70, 72), (188, 180, 166)
    # Every box of the body, then the face over it.
    for box in ((0, 16, 24, 17), (24, 16, 8, 15), (32, 16, 8, 7), (0, 40, 18, 6), (0, 0, 28, 15), (28, 0, 24, 9)):
        fill(*box, hide)
    for x in (40, 48):
        fill(x, 16, 8, 16, hide, dark_to=1.0)
    for x in (20, 28):
        fill(x, 40, 8, 14, hide, dark_to=0.8)
    fill(36, 40, 12, 5, (44, 40, 42))
    fill(56, 16, 4, 7, (30, 26, 26), 4, 0.5)
    # The spine's knots.
    for j in range(16, 31, 2):
        for i in range(24, 32):
            pixel[i, j] = (112, 106, 102, 255)
    # The face: x 7 to 14, y 7 to 15.
    fill(7, 7, 7, 8, pale, 9)
    for x, y in ((8, 9), (9, 9), (8, 10), (9, 10), (12, 9), (12, 10), (11, 9), (11, 10), (9, 11), (12, 11)):
        pixel[x, y] = (12, 8, 9, 255)
    for x, y in ((8, 11), (12, 12), (8, 12)):
        pixel[x, y] = (96, 60, 56, 255)
    for x in range(7, 14):
        pixel[x, 13] = (24, 10, 10, 255)
        pixel[x, 14] = (222, 212, 190, 255) if x % 2 else (30, 12, 12, 255)
    # The jaw's front: teeth up, a dark inside on top.
    for x in range(34, 40):
        pixel[x, 6] = (222, 212, 190, 255) if x % 2 else (30, 12, 12, 255)
        for y in (7, 8):
            pixel[x, y] = tuple(c + random.randint(-9, 9) for c in pale) + (255,)
        for y in range(0, 6):
            pixel[x, y] = (60, 14, 16, 255)
    # The eyes' own light.
    for x in range(28, 32):
        for y in range(10, 12):
            pixel[x, y] = (255, 250, 232, 255)
    # Ribs over the chest: see-through between them.
    for j in range(9):
        for i in range(7):
            if j % 2 == 0 and i != 3 and not (j == 8 and i in (0, 6)):
                pixel[i, 52 + j] = (128, 120, 112, 255)
            elif i == 3:
                pixel[i, 52 + j] = (104, 98, 92, 255)
    save(image, "entity/it")


def drawn(rows, colors):
    image = Image.new("RGBA", (16, 16))
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c != ".":
                image.putpixel((x, y), tuple(int(colors[c][i : i + 2], 16) for i in (0, 2, 4)) + (255,))
    return image


CANDLE = {"w": "e9e3d2", "s": "cfc6ae", "d": "a99f86", "f": "fff3b0", "o": "ffb347", "b": "7fd9ff", "k": "2b2430", "g": "8a7340", "G": "c4a95e"}


def candle():
    """The ward candle: a thick white candle with a blue rune, on a brass dish."""
    side = Image.new("RGBA", (16, 16))
    for y in range(16):
        for x in range(16):
            tone = "s" if (x * 7 + y * 3) % 11 == 0 else "w"
            if x in (0, 5) or y == 9:
                tone = "d"
            if y < 10 and x < 6:
                side.putpixel((x, y), tuple(int(CANDLE[tone][i : i + 2], 16) for i in (0, 2, 4)) + (255,))
            elif y >= 12:
                gold = "G" if (x + y) % 3 else "g"
                side.putpixel((x, y), tuple(int(CANDLE[gold][i : i + 2], 16) for i in (0, 2, 4)) + (255,))
    for x, y in ((2, 2), (3, 3), (2, 4), (3, 5), (2, 6), (1, 4), (4, 4)):
        side.putpixel((x, y), (74, 168, 214, 255))
    # The wick at 8..9, the flame beside it.
    for y in range(2):
        side.putpixel((8, y), (43, 36, 48, 255))
    for y, row in enumerate(("..o.", ".of.", ".ffo", "offo", "obbo")):
        for x, c in enumerate(row):
            if c != ".":
                side.putpixel((12 + x, y), tuple(int(CANDLE[c][i : i + 2], 16) for i in (0, 2, 4)) + (255,))
    save(side, "block/ward_candle")

    def box(low, high, uv, texture="#all", faces=("north", "south", "east", "west", "up", "down")):
        return {"from": low, "to": high, "faces": {face: {"uv": uv[1] if face in ("up", "down") else uv[0], "texture": texture} for face in faces}}

    flame = {"from": [6, 13, 8], "to": [10, 18, 8], "rotation": {"origin": [8, 13, 8], "axis": "y", "angle": 45}, "shade": False,
             "faces": {face: {"uv": [12, 0, 16, 5], "texture": "#all"} for face in ("north", "south")}}
    other = {**flame, "from": [8, 13, 6], "to": [8, 18, 10], "faces": {face: {"uv": [12, 0, 16, 5], "texture": "#all"} for face in ("east", "west")}}
    write(f"assets/{ID}/models/block/ward_candle.json", {
        "parent": "minecraft:block/block",
        "ambientocclusion": False,
        "textures": {"all": f"{ID}:block/ward_candle", "particle": f"{ID}:block/ward_candle"},
        "elements": [
            box([3, 0, 3], [13, 1, 13], ([0, 12, 10, 13], [0, 12, 4, 16])),
            box([5, 1, 5], [11, 11, 11], ([0, 0, 6, 10], [0, 1, 6, 7])),
            box([7.5, 11, 7.5], [8.5, 13, 8.5], ([8, 0, 9, 2], [8, 0, 9, 1])),
            flame, other,
        ],
        "display": {
            "gui": {"rotation": [25, 45, 0], "translation": [0, 0, 0], "scale": [0.85, 0.85, 0.85]},
            "ground": {"translation": [0, 3, 0], "scale": [0.4, 0.4, 0.4]},
            "fixed": {"scale": [0.8, 0.8, 0.8]},
            "thirdperson_righthand": {"translation": [0, 2.5, 0], "scale": [0.45, 0.45, 0.45]},
            "firstperson_righthand": {"rotation": [0, 45, 0], "translation": [0, 3, 0], "scale": [0.5, 0.5, 0.5]},
        },
    })
    write(f"assets/{ID}/blockstates/ward_candle.json", {"variants": {"": {"model": f"{ID}:block/ward_candle"}}})
    write(f"assets/{ID}/items/ward_candle.json", {"model": {"type": "minecraft:model", "model": f"{ID}:block/ward_candle"}})


HEART = [
    "................",
    "................",
    "...kk....kk.....",
    "..kabk..kabk....",
    ".kabbbkkbbbbk...",
    ".kbbcbbbbcbbk...",
    ".kbbbcbbcbbbk...",
    ".kbbbbccbbbbk...",
    "..kbbbcbbbbk....",
    "..kkbbcbbbk.....",
    "....kbccbk......",
    ".....kbbk.......",
    "......kk........",
    ".......k........",
    "................",
    "................",
]
LANTERN = [
    ".......gg.......",
    "......g..g......",
    "......g..g......",
    ".....gGGGGg.....",
    "....gGGGGGGg....",
    "....ghwwwwhg....",
    "....gwhbbhwg....",
    "....gwbffbwg....",
    "....gwbffbwg....",
    "....gwhbbhwg....",
    "....ghwwwwhg....",
    "....gGGGGGGg....",
    ".....gggggg.....",
    "................",
    "................",
    "................",
]


def items():
    save(drawn(HEART, {"k": "0d0a10", "a": "6a5a78", "b": "2c2333", "c": "9b1f2f"}), "item/black_heart")
    save(drawn(LANTERN, {"g": "3a3340", "G": "5b5163", "h": "25303c", "w": "3f6f86", "b": "7fd9ff", "f": "eafcff"}), "item/quiet_lantern")
    for name in ("black_heart", "quiet_lantern"):
        write(f"assets/{ID}/models/item/{name}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"{ID}:item/{name}"}})
        write(f"assets/{ID}/items/{name}.json", {"model": {"type": "minecraft:model", "model": f"{ID}:item/{name}"}})
    write(f"data/{ID}/horizon/item/black_heart.json", {"template": "minecraft:stick", "rarity": "rare", "components": {"minecraft:lore": [{"translate": f"{ID}.lore.black_heart", "color": "gray", "italic": False}]}})
    write(f"data/{ID}/horizon/item/quiet_lantern.json", {"template": "minecraft:stick", "rarity": "epic", "max_stack_size": 1, "components": {"minecraft:lore": [{"translate": f"{ID}.lore.quiet_lantern", "color": "gray", "italic": False}]}})


def data():
    write(f"data/{ID}/horizon/block/ward_candle.json", {
        "template": "minecraft:flower_pot",
        "properties": {"hardness": 0.2, "explosion_resistance": 0.2, "light": 14, "requires_tool": False},
    })
    write(f"data/{ID}/horizon/creative_tab/dark.json", {
        "title": f"itemGroup.{ID}", "icon": f"{ID}:ward_candle",
        "items": [f"{ID}:{name}" for name in ("ward_candle", "quiet_lantern", "black_heart")],
    })
    write(f"data/{ID}/horizon/entity_type/it.json", {
        "template": "minecraft:zombie", "width": 0.6, "height": 1.95,
        "attributes": {
            "minecraft:max_health": 120.0, "minecraft:attack_damage": 7.0, "minecraft:movement_speed": 0.33,
            "minecraft:follow_range": 48.0, "minecraft:step_height": 1.0, "minecraft:knockback_resistance": 0.6,
            "minecraft:spawn_reinforcements": 0.0,
        },
        "allowed_in_peaceful": False, "experience_multiplier": 12.0,
        "sounds": {"ambient": "none", "hurt": f"{ID}:hurt", "death": f"{ID}:death", "step": f"{ID}:step"},
    })
    drop = lambda name: {"type": "minecraft:item", "name": f"{ID}:{name}"}
    write(f"data/{ID}/loot_table/entities/it.json", {"type": "minecraft:entity", "pools": [{"rolls": 1, "entries": [drop("black_heart")]}], "random_sequence": f"{ID}:entities/it"})
    write(f"data/{ID}/loot_table/blocks/ward_candle.json", {"type": "minecraft:block", "pools": [{"rolls": 1, "entries": [drop("ward_candle")]}], "random_sequence": f"{ID}:blocks/ward_candle"})
    write(f"data/{ID}/recipe/ward_candle.json", {
        "type": "minecraft:crafting_shaped", "category": "misc",
        "key": {"a": "minecraft:amethyst_shard", "c": "#minecraft:candles", "g": "minecraft:glow_berries", "i": "minecraft:copper_ingot"},
        "pattern": [" a ", "gcg", " i "], "result": {"id": f"{ID}:ward_candle", "count": 2},
    })
    write(f"data/{ID}/recipe/quiet_lantern.json", {
        "type": "minecraft:crafting_shaped", "category": "equipment",
        "key": {"h": f"{ID}:black_heart", "l": "minecraft:soul_lantern", "d": "minecraft:diamond"},
        "pattern": [" d ", "dld", " h "], "result": {"id": f"{ID}:quiet_lantern", "count": 1},
    })
    goals = {
        "root": (None, "minecraft:torch", "task", "Not Alone", "Hear something behind you, underground", "Pas seul", "Entends quelque chose derrière toi, sous terre"),
        "seen": ("root", "minecraft:ender_eye", "task", "There. No. There.", "See it stand at the edge of your light", "Là. Non. Là.", "Vois-le debout au bord de ta lumière"),
        "chased": ("seen", "minecraft:leather_boots", "goal", "Run", "It knows you saw it", "Cours", "Il sait que tu l'as vu"),
        "survived": ("chased", f"{ID}:ward_candle", "goal", "It Hates the Light", "Outlast a chase: light, a ward candle, the surface or a good sword", "Il déteste la lumière", "Survis à une poursuite : lumière, bougie de garde, surface ou bonne épée"),
        "killed": ("survived", f"{ID}:black_heart", "challenge", "Now It Knows Your Name", "Kill it. Another one comes", "Maintenant il connaît ton nom", "Tue-le. Un autre viendra"),
    }
    en = {
        f"itemGroup.{ID}": "Something in the Dark", f"entity.{ID}.it": "Something in the Dark",
        f"block.{ID}.ward_candle": "Ward Candle", f"item.{ID}.black_heart": "Black Heart", f"item.{ID}.quiet_lantern": "Quiet Lantern",
        f"{ID}.lore.black_heart": "It still beats, slowly", f"{ID}.lore.quiet_lantern": "In your hand, it never comes near",
        f"{ID}.command.no_place": "It finds no dark place to be near you",
        f"{ID}.setting.fog": "The dark comes closer", f"{ID}.setting.fog.tooltip": "Black fog as dread grows and in a chase",
        f"{ID}.setting.sounds": "Heartbeat and chase music", f"{ID}.setting.sounds.tooltip": "Your heart, faster as it nears, and the music when it runs",
        f"{ID}.setting.shake": "Camera shake (%)", f"{ID}.setting.shake.tooltip": "In a chase; 0 turns it off",
        f"gamerule.category.{ID}.{ID}": "Something in the Dark",
        f"gamerule.{ID}.hunger_percent": "How fast dread grows (%)", f"gamerule.{ID}.hunger_percent.description": "0: it never comes by itself",
        f"gamerule.{ID}.quiet_days": "Days before it wakes", f"gamerule.{ID}.quiet_days.description": "A new world is left alone at first",
        f"gamerule.{ID}.puts_out_torches": "It puts out torches", f"gamerule.{ID}.puts_out_torches.description": "They fall to the ground as items; lanterns stay lit",
    }
    fr = {
        f"itemGroup.{ID}": "Quelque chose dans le noir", f"entity.{ID}.it": "Quelque chose dans le noir",
        f"block.{ID}.ward_candle": "Bougie de garde", f"item.{ID}.black_heart": "Cœur noir", f"item.{ID}.quiet_lantern": "Lanterne muette",
        f"{ID}.lore.black_heart": "Il bat encore, lentement", f"{ID}.lore.quiet_lantern": "Dans ta main, il n'approche jamais",
        f"{ID}.command.no_place": "Il ne trouve pas d'endroit sombre près de toi",
        f"{ID}.setting.fog": "Le noir se rapproche", f"{ID}.setting.fog.tooltip": "Un brouillard noir quand l'angoisse monte et pendant une poursuite",
        f"{ID}.setting.sounds": "Battements de cœur et musique de poursuite", f"{ID}.setting.sounds.tooltip": "Ton cœur, plus vite quand il approche, et la musique quand il court",
        f"{ID}.setting.shake": "Tremblement de la caméra (%)", f"{ID}.setting.shake.tooltip": "Pendant une poursuite ; 0 le coupe",
        f"gamerule.category.{ID}.{ID}": "Quelque chose dans le noir",
        f"gamerule.{ID}.hunger_percent": "Vitesse de l'angoisse (%)", f"gamerule.{ID}.hunger_percent.description": "0 : il ne vient jamais de lui-même",
        f"gamerule.{ID}.quiet_days": "Jours avant son réveil", f"gamerule.{ID}.quiet_days.description": "Un nouveau monde est d'abord laissé tranquille",
        f"gamerule.{ID}.puts_out_torches": "Il éteint les torches", f"gamerule.{ID}.puts_out_torches.description": "Elles tombent au sol en objets ; les lanternes restent allumées",
    }
    for name, (parent, icon, frame, title, about, titre, propos) in goals.items():
        key = f"advancements.{ID}.{name}"
        en |= {f"{key}.title": title, f"{key}.description": about}
        fr |= {f"{key}.title": titre, f"{key}.description": propos}
        write(f"data/{ID}/advancement/{name}.json", {
            **({"parent": f"{ID}:{parent}"} if parent else {}),
            "display": {
                "icon": {"id": icon}, "title": {"translate": f"{key}.title"}, "description": {"translate": f"{key}.description"},
                # A toast would spoil the scare itself.
                **({"show_toast": False, "announce_to_chat": False} if name in ("root", "seen", "chased") else {}),
                "frame": frame, **({} if parent else {"background": "minecraft:gui/advancements/backgrounds/stone"}),
            },
            "criteria": {"done": {"trigger": "minecraft:impossible"}},
        })
    for name, (_, _, a, b) in SOUNDS.items():
        en[f"subtitles.{ID}.{name}"], fr[f"subtitles.{ID}.{name}"] = a, b
    write(f"assets/{ID}/lang/en_us.json", en)
    write(f"assets/{ID}/lang/fr_fr.json", fr)


if __name__ == "__main__":
    skin()
    candle()
    items()
    data()
