"""Draws the aircraft and their parts: textures, 3D models, items and recipes. Run from the mod's folder: python3 tools/draw_art.py

Each is boxes in 16ths of a block around the pilot's feet, nose to +z. A model file reaches 3
blocks at most, so the files are SHRUNK times smaller and `src/pose.rs` draws them that much bigger.
"""
import json
import random
from pathlib import Path

from PIL import Image, ImageDraw

SHRUNK = 4
MOD = "papillon_aircraft"
ASSETS = Path(__file__).parent.parent / "assets" / MOD

BLUE = [(18, 60, 150), (27, 86, 190), (43, 118, 222), (84, 160, 244), (150, 205, 255)]
RAMPS = {
    "biplane": BLUE,
    "racer": [(110, 18, 22), (158, 28, 30), (200, 44, 38), (232, 86, 62), (255, 196, 150)],
    "jet": [(44, 50, 62), (66, 74, 90), (92, 102, 120), (130, 142, 162), (120, 220, 255)],
    "seaplane": [(150, 96, 14), (196, 134, 22), (232, 172, 40), (250, 204, 88), (255, 244, 196)],
    "gyrocopter": [(22, 84, 52), (32, 116, 70), (50, 150, 92), (94, 190, 128), (196, 245, 208)],
    "airship": [(66, 30, 110), (92, 46, 146), (122, 70, 182), (158, 108, 214), (224, 196, 255)],
}
DARK = [(14, 16, 28), (24, 28, 46), (38, 44, 68)]
WOOD = [(96, 62, 34), (120, 80, 46), (142, 98, 58), (164, 118, 74)]
IRON = [(92, 96, 104), (128, 133, 142), (164, 170, 178), (204, 209, 215)]
LEATHER = [(88, 44, 26), (112, 58, 34), (138, 76, 46)]
RUBBER = [(26, 26, 30), (38, 38, 43), (54, 54, 60)]


def noise(ramp, seed, low=0, high=None):
    rnd = random.Random(seed)
    image = Image.new("RGBA", (16, 16))
    ramp = ramp[low:high]
    for x in range(16):
        for y in range(16):
            image.putpixel((x, y), (*rnd.choice(ramp), 255))
    return image


def cloth(ramp, seed):
    """Doped cloth over ribs: smooth, a rib every 4 texels."""
    image = noise(ramp[1:3], seed)
    pen = ImageDraw.Draw(image)
    for x in range(0, 16, 4):
        pen.line([(x, 0), (x, 15)], ramp[3])
        pen.line([(x + 1, 0), (x + 1, 15)], ramp[1])
    return image


def paint(art, craft, ramp):
    """The cloth, boards and fin of one aircraft, in its colours."""
    # The wings' cloth, seen from above: black edges with pale spots, as the butterfly's.
    wing = cloth(ramp, 1)
    pen = ImageDraw.Draw(wing)
    pen.rectangle([0, 0, 15, 1], DARK[1])
    pen.rectangle([0, 13, 15, 15], DARK[1])
    for x in range(1, 16, 4):
        wing.putpixel((x + 1, 14), ramp[4])
    art[f"wing_{craft}"] = wing
    tip = noise(DARK[0:2], 2)
    pen = ImageDraw.Draw(tip)
    for x, y in [(2, 3), (5, 7), (2, 11), (10, 5), (11, 10)]:
        pen.rectangle([x, y, x + 1, y + 1], ramp[4])
    art[f"wing_tip_{craft}"] = tip
    # The hull: blue boards, a pale stripe, a dark belly.
    hull = noise(ramp[1:3], 3)
    pen = ImageDraw.Draw(hull)
    for y in range(3, 16, 4):
        pen.line([(0, y), (15, y)], ramp[0])
    pen.rectangle([0, 4, 15, 5], ramp[4])
    pen.rectangle([0, 11, 15, 15], DARK[1])
    art[f"hull_{craft}"] = hull
    # The butterfly on the fin.
    fin = cloth(ramp, 10)
    rows = ["aa......aa", "abba..abba", "abbba.abbba"[:10], ".abbkkbba.", "..abkkba..", ".abbkkbba.", ".aba..aba.", "..a....a.."]
    colours = {"a": DARK[1], "b": ramp[4], "k": DARK[0]}
    for y, row in enumerate(rows):
        for x, key in enumerate(row):
            if key in colours:
                fin.putpixel((x, y + 2), (*colours[key], 255))
    art[f"fin_{craft}"] = fin


def draw_textures():
    art = {}
    for craft, ramp in RAMPS.items():
        paint(art, craft, ramp)
    wood = noise(WOOD[1:3], 4)
    pen = ImageDraw.Draw(wood)
    for y in range(0, 16, 4):
        pen.line([(0, y), (15, y)], WOOD[0])
        pen.line([(0, y + 1), (15, y + 1)], WOOD[3])
    art["wood"] = wood
    metal = noise(IRON[1:3], 5)
    pen = ImageDraw.Draw(metal)
    pen.line([(0, 0), (15, 0)], IRON[3])
    pen.line([(0, 15), (15, 15)], IRON[0])
    for x in (2, 13):
        for y in (3, 12):
            metal.putpixel((x, y), (*IRON[0], 255))
    art["metal"] = metal
    grille = noise(DARK[0:2], 6)
    pen = ImageDraw.Draw(grille)
    pen.rectangle([0, 0, 15, 15], outline=IRON[2])
    pen.rectangle([1, 1, 14, 14], outline=IRON[1])
    for x in range(3, 14, 3):
        pen.line([(x, 2), (x, 13)], IRON[1])
    art["grille"] = grille
    glass = Image.new("RGBA", (16, 16), (196, 232, 244, 255))
    ImageDraw.Draw(glass).line([(2, 13), (13, 2)], (240, 252, 255), 2)
    art["glass"] = glass
    seat = noise(LEATHER[0:2], 7)
    pen = ImageDraw.Draw(seat)
    for x in range(3, 16, 4):
        pen.line([(x, 0), (x, 15)], LEATHER[2])
    pen.rectangle([0, 0, 15, 1], LEATHER[2])
    art["seat"] = seat
    wheel = noise(RUBBER, 8)
    pen = ImageDraw.Draw(wheel)
    pen.rectangle([5, 5, 10, 10], IRON[1])
    pen.rectangle([7, 7, 8, 8], IRON[3])
    art["wheel"] = wheel
    dials = noise(WOOD[0:2], 9)
    pen = ImageDraw.Draw(dials)
    for x in (1, 6, 11):
        pen.rectangle([x, 2, x + 3, 5], IRON[3])
        pen.rectangle([x + 1, 3, x + 2, 4], DARK[0])
        dials.putpixel((x + 2, 3), (220, 60, 50, 255))
    art["dials"] = dials
    for name, image in art.items():
        image.save(ASSETS / "textures/block" / f"{name}.png")


# from, to, texture; a dict gives some faces another one. "wing", "wing_tip", "hull" and "fin" are in
# the aircraft's own colours.
COCKPIT = [
    ([-8, 7, -10], [8, 9, 10], "wood"),
    ([-7, 9, -10], [7, 22, -8], "seat"),
    ([-7, 9, 10], [7, 20, 12], {"": "wood", "north": "dials"}),
    ([-7, 20, 11], [7, 21, 12], "metal"),
    ([-1, 9, 5], [1, 15, 6], "metal"),
]
COCKPIT_SIDE = [([-9, 8, -10], [-7, 20, 12], "hull")]
WHEELS = [([-12, 0, 7], [-10, 6, 13], "wheel"), ([-9, 3, 9], [-7.5, 8, 11], "metal")]
TAIL = [
    ([-6, 8, -24], [6, 19, -10], "hull"),
    ([-4, 10, -38], [4, 18, -24], "hull"),
    ([-2, 12, -48], [2, 17, -38], "hull"),
    ([-0.5, 17, -48], [0.5, 31, -38], "fin"),
]
TAIL_SIDE = [([-17, 15, -48], [-2, 16, -39], "wing")]
AXLE = [([-0.5, 4, -45], [0.5, 12, -43], "metal"), ([-10, 2.5, 9.5], [10, 3.5, 10.5], "metal")]
NOSE = [
    ([-7, 8, 12], [7, 19, 26], "hull"),
    ([-8, 7, 26], [8, 20, 32], {"": "metal", "south": "grille"}),
    ([-2, 11, 32], [2, 15, 34], "metal"),
]


def long(a, b, texture, step=28):
    """A box too long for one picture, in pieces."""
    cuts = [*range(int(a[2]), int(b[2]), step), b[2]]
    return [([a[0], a[1], z], [b[0], b[1], to], texture) for z, to in zip(cuts, cuts[1:])]


# Each aircraft: the boxes in its middle, those of its right side, which the left mirrors, and what
# turns. `src/pose.rs` knows what that turns about.
CRAFTS = {
    "biplane": (
        COCKPIT + NOSE + TAIL + AXLE,
        COCKPIT_SIDE
        + WHEELS
        + TAIL_SIDE
        + [
            ([-25, 9, -4], [-9, 10.5, 10], "wing"),
            ([-41, 9, -4], [-25, 10.5, 10], "wing"),
            ([-49, 9, -2], [-41, 10.5, 8], "wing_tip"),
            ([-16, 40, -4], [0, 41.5, 12], "wing"),
            ([-32, 40, -4], [-16, 41.5, 12], "wing"),
            ([-46, 40, -4], [-32, 41.5, 12], "wing"),
            ([-54, 40, -2], [-46, 41.5, 10], "wing_tip"),
            ([-34, 10.5, 7], [-33, 40, 8], "wood"),
            ([-34, 10.5, -2], [-33, 40, -1], "wood"),
            ([-16, 10.5, 7], [-15, 40, 8], "wood"),
            ([-16, 10.5, -2], [-15, 40, -1], "wood"),
        ],
        [([-1.5, 0.5, 34], [1.5, 25.5, 35], "wood")],
    ),
    # One low wing, a long nose and spats on its wheels.
    "racer": (
        COCKPIT
        + TAIL
        + AXLE
        + [
            ([-7, 8, 12], [7, 19, 28], "hull"),
            ([-6, 9, 28], [6, 18, 40], "hull"),
            ([-5, 8, 40], [5, 18, 44], {"": "metal", "south": "grille"}),
            ([-2, 11, 44], [2, 15, 47], "metal"),
            ([-5, 21, 11.5], [5, 25, 12], "glass"),
            ([-4, 19, -26], [4, 23, -8], "hull"),
        ],
        COCKPIT_SIDE
        + TAIL_SIDE
        + [
            ([-24, 7.5, -4], [-8, 9, 12], "wing"),
            ([-38, 8, -2], [-24, 9.5, 10], "wing"),
            ([-46, 8.5, 0], [-38, 10, 8], "wing_tip"),
            ([-13, 0, 6], [-10, 5, 12], "wheel"),
            ([-13.5, 3, 4], [-9.5, 8, 14], "hull"),
            ([-8, 14, 28], [-6, 16, 38], "metal"),
        ],
        [
            ([-1.5, 1, 47], [1.5, 25, 48], "metal"),
            ([-12, 11.5, 47], [12, 14.5, 48], "metal"),
        ],
    ),
    # Swept wings, an intake each side, a fan in its tail.
    "jet": (
        COCKPIT
        + [
            ([-7, 8, 12], [7, 19, 30], "hull"),
            ([-5, 9, 30], [5, 17, 44], "hull"),
            ([-3, 10, 44], [3, 15, 54], "hull"),
            ([-0.5, 12, 54], [0.5, 13, 62], "metal"),
            ([-5, 21, 11], [5, 27, 12], "glass"),
            ([-8, 7, -36], [8, 20, -10], "hull"),
            ([-7, 6.5, -46], [7, 19.5, -36], {"": "metal", "north": "grille"}),
            ([-1, 0, 28], [1, 5, 33], "wheel"),
            ([-0.5, 4, 30], [0.5, 9, 31], "metal"),
        ],
        COCKPIT_SIDE
        + [
            ([-14, 9, -20], [-8, 18, 12], {"": "hull", "south": "grille"}),
            ([-24, 11, -22], [-14, 12.5, 4], "wing"),
            ([-34, 11, -28], [-24, 12.5, -6], "wing"),
            ([-44, 11, -34], [-34, 12.5, -16], "wing"),
            ([-46, 10.5, -38], [-44, 13, -16], "wing_tip"),
            ([-9, 20, -42], [-7.5, 36, -28], "fin"),
            ([-22, 13, -46], [-8, 14.5, -34], "wing"),
            ([-12, 0, -12], [-10, 6, -6], "wheel"),
            ([-11, 4, -10], [-10, 9, -8], "metal"),
        ],
        [
            ([-1, 7.5, -48], [1, 18.5, -46], "metal"),
            ([-5.5, 12, -48], [5.5, 14, -46], "metal"),
        ],
    ),
    # One high wing and two floats.
    "seaplane": (
        COCKPIT + NOSE + TAIL + [([-16, 34, -4], [16, 35.5, 12], "wing")],
        COCKPIT_SIDE
        + TAIL_SIDE
        + [
            ([-32, 34, -4], [-16, 35.5, 12], "wing"),
            ([-46, 34, -4], [-32, 35.5, 12], "wing"),
            ([-54, 34, -2], [-46, 35.5, 10], "wing_tip"),
            ([-8, 20, 9], [-7, 34, 10], "metal"),
            ([-8, 20, -6], [-7, 34, -5], "metal"),
            ([-30, 20, 2], [-29, 34, 3], "wood"),
            ([-30, 19, 2], [-8, 20, 3], "wood"),
            *long([-20, 0, -26], [-12, 5, 26], "hull"),
            ([-19, 1, 26], [-13, 5, 32], "hull"),
            ([-18, 3, 32], [-14, 5, 35], "wing_tip"),
            ([-19, 2, -32], [-13, 5, -26], "hull"),
            ([-17, 5, -16], [-15, 9, -14], "metal"),
            ([-17, 5, 14], [-15, 9, 16], "metal"),
            ([-16, 8, 14], [-6, 9, 16], "metal"),
            ([-16, 8, -16], [-5, 9, -14], "metal"),
        ],
        [([-1.5, 0.5, 34], [1.5, 25.5, 35], "wood")],
    ),
    # A pod on skids under a rotor.
    "gyrocopter": (
        COCKPIT
        + [
            ([-7, 8, 12], [7, 17, 20], "hull"),
            ([-5, 9, 20], [5, 15, 25], "hull"),
            ([-6, 21, 11], [6, 30, 12], "glass"),
            ([-6, 8, -18], [6, 22, -10], {"": "metal", "north": "grille"}),
            ([-1.5, 22, -13], [1.5, 46, -10], "metal"),
            ([-1.5, 12, -52], [1.5, 15, -18], "metal"),
            ([-0.5, 15, -54], [0.5, 30, -42], "fin"),
            ([-12, 16, -50], [12, 17, -43], "wing"),
        ],
        COCKPIT_SIDE
        + [
            ([-13, 0, -14], [-11, 1.5, 20], "metal"),
            ([-12.5, 1, 10], [-11.5, 8, 11], "metal"),
            ([-12.5, 1, -8], [-11.5, 8, -7], "metal"),
            ([-12, 7, 10], [-8, 8, 11], "metal"),
            ([-12, 7, -8], [-8, 8, -7], "metal"),
        ],
        [
            ([-2, 46, -13.5], [2, 48, -9.5], "metal"),
            ([-30, 47, -13.5], [30, 47.75, -9.5], "wood"),
            ([-56, 47, -13.5], [-30, 47.75, -9.5], "wing_tip"),
            ([30, 47, -13.5], [56, 47.75, -9.5], "wing_tip"),
        ],
    ),
    # A wooden gondola under a long balloon.
    "airship": (
        COCKPIT
        + [
            ([-10, 5, -26], [10, 7, 24], "wood"),
            ([-10, 7, 22], [10, 15, 24], "wood"),
            ([-10, 7, -26], [10, 15, -24], "wood"),
            ([-5, 7, -23], [5, 18, -13], {"": "metal", "south": "grille"}),
            ([-1, 12, -30], [1, 14, -23], "metal"),
            *long([-14, 50, -56], [14, 102, 56], "wing"),
            *long([-24, 56, -56], [24, 96, 56], "hull"),
            *long([-30, 64, -56], [30, 88, 56], "wing"),
            *long([-20, 60, -76], [20, 92, 76], "wing_tip", 38),
            *long([-10, 68, -88], [10, 84, 88], "metal", 44),
            ([-0.5, 92, -86], [0.5, 112, -62], "fin"),
            ([-0.5, 40, -86], [0.5, 60, -62], "fin"),
        ],
        [
            ([-10, 7, -26], [-9, 15, 24], "wood"),
            ([-10, 14, 20], [-9, 58, 21], "metal"),
            ([-10, 14, -22], [-9, 58, -21], "metal"),
            ([-42, 75, -86], [-20, 76.5, -62], "wing"),
        ],
        [
            ([-1.5, 1, -31], [1.5, 25, -30], "wood"),
            ([-12, 11.5, -31], [12, 14.5, -30], "wood"),
        ],
    ),
}
OWN = ("wing", "wing_tip", "hull", "fin")

# What a plane can be fitted with: its picture, and the recipe's rows and what they stand for.
PARTS = {
    "engine": (["IRI", "IFI", "IRI"], {"I": "minecraft:iron_ingot", "R": "minecraft:redstone", "F": "minecraft:furnace"}),
    "propeller": ([" P ", "PIP", " P "], {"P": "#minecraft:planks", "I": "minecraft:iron_ingot"}),
    "hull": (["CIC", "ICI", "CIC"], {"C": "minecraft:copper_ingot", "I": "minecraft:iron_ingot"}),
    "wings": (["LLL", "SSS"], {"L": "minecraft:leather", "S": "minecraft:stick"}),
    "gyroscope": ([" G ", "GCG", " G "], {"G": "minecraft:gold_ingot", "C": "minecraft:compass"}),
    "gear": (["III", "L L"], {"I": "minecraft:iron_ingot", "L": "minecraft:leather"}),
}
IRON_IS, WOOL, PLANKS = "minecraft:iron_ingot", "#minecraft:wool", "#minecraft:planks"
RECIPES = {
    "biplane": (["WWW", "IFI", "PPP"], {"W": WOOL, "I": IRON_IS, "F": "minecraft:furnace", "P": PLANKS}),
    "racer": (["III", "WFW", "IPI"], {"W": WOOL, "I": IRON_IS, "F": "minecraft:blast_furnace", "P": PLANKS}),
    "jet": (["DGD", "IFI", "IFI"], {"D": "minecraft:diamond", "G": "minecraft:glass", "I": IRON_IS, "F": "minecraft:blast_furnace"}),
    "seaplane": (["WWW", "IFI", "B B"], {"W": WOOL, "I": IRON_IS, "F": "minecraft:furnace", "B": "#minecraft:boats"}),
    "gyrocopter": (["III", " F ", "IPI"], {"I": IRON_IS, "F": "minecraft:furnace", "P": PLANKS}),
    "airship": (["WWW", "LFL", "PPP"], {"W": WOOL, "L": "minecraft:lead", "F": "minecraft:furnace", "P": PLANKS}),
}


def boxes(craft):
    middle, side, turns = CRAFTS[craft]

    def own(texture):
        if isinstance(texture, dict):
            return {face: own(name) for face, name in texture.items()}
        return f"{texture}_{craft}" if texture in OWN else texture

    left = [([-b[0], a[1], a[2]], [-a[0], b[1], b[2]], t) for a, b, t in side]
    paint = lambda parts: [(a, b, own(t)) for a, b, t in parts]
    return paint(middle + side + left), paint(turns)


def element(a, b, texture):
    small = lambda p: [round(p[0] / SHRUNK + 8, 4), round(p[1] / SHRUNK, 4), round(p[2] / SHRUNK + 8, 4)]
    w, h, d = (min(b[i] - a[i], 16) for i in range(3))
    sizes = {"down": (w, d), "up": (w, d), "north": (w, h), "south": (w, h), "west": (d, h), "east": (d, h)}
    named = texture if isinstance(texture, dict) else {"": texture}
    faces = {}
    for side, (u, v) in sizes.items():
        name = named.get(side, named[""])
        # The picture whole where it is one.
        u, v = (16, 16) if name.startswith(("wheel", "grille", "wing_tip")) else (u, v)
        faces[side] = {"uv": [0, 0, u, v], "texture": f"#{name}"}
    return {"from": small(a), "to": small(b), "faces": faces}


def model(craft, parts, **more):
    elements = [element(*part) for part in parts]
    names = sorted({f["texture"][1:] for e in elements for f in e["faces"].values()})
    textures = {name: f"{MOD}:block/{name}" for name in names}
    return {**more, "textures": {"particle": f"{MOD}:block/hull_{craft}", **textures}, "elements": elements}


def draw_models():
    def write(name, value):
        (ASSETS / "models" / f"{name}.json").write_text(json.dumps(value) + "\n")

    held = {"rotation": [20, 40, 0], "translation": [0, 3, 0], "scale": [0.55] * 3}
    for craft in CRAFTS:
        still, turns = boxes(craft)
        write(f"block/{craft}", model(craft, still))
        write(f"block/{craft}_turns", model(craft, turns))
        small = 0.4 if craft == "airship" else 0.62
        down = -3 if craft == "airship" else 1.5
        display = {
            "gui": {"rotation": [28, 215, 0], "translation": [0.5, down, 0], "scale": [small] * 3},
            "ground": {"translation": [0, 3, 0], "scale": [0.5] * 3},
            "fixed": {"rotation": [0, 180, 0], "translation": [0, 3, 0], "scale": [0.6] * 3},
            "thirdperson_righthand": held,
            "thirdperson_lefthand": held,
            "firstperson_righthand": held,
            "firstperson_lefthand": held,
        }
        write(f"item/{craft}", model(craft, still + turns, gui_light="side", display=display))
    for part in PARTS:
        write(f"item/{part}", {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/{part}"}})
    for name in [*CRAFTS, *PARTS]:
        item = {"model": {"type": "minecraft:model", "model": f"{MOD}:item/{name}"}}
        (ASSETS / f"items/{name}.json").write_text(json.dumps(item, indent=2) + "\n")


def draw_parts():
    """The parts' pictures: a material each, shaped by a drawing."""
    keys = {"d": DARK[1], "i": IRON[1], "I": IRON[2], "w": IRON[3], "o": WOOD[1], "O": WOOD[3], "b": BLUE[2],
            "B": BLUE[4], "g": (196, 142, 30), "G": (250, 214, 92), "r": (200, 50, 40), "k": RUBBER[1], "c": (190, 104, 72),
            "C": (232, 150, 112)}
    art = {
        "engine": ["................", "...dd..dd..dd...", "...dIddwIddIwd..", "...diddiiddiid..", "..dddddddddddd..", ".dIwwwwwwwwwwId.",
                   ".diIIIIIIIIIIid.", ".dirIIIIIIIIrid.", ".diIIddddddIIid.", ".diIdIwwwwIdIid.", ".diIdIwddwIdIid.", ".diIdIwwwwIdIid.",
                   ".diiIddddddIiid.", ".dddddddddddddd.", "...dd......dd...", "................"],
        "propeller": ["................", "..........ddd...", ".........dOod...", ".........dOod...", "........dOood...", "........dOod....",
                      ".......dddod....", "..ddddddwIddddd.", ".dOOOOOdIidoood.", ".dooooddddddddd.", "..dddddOd.......", "......dOod......",
                      ".....dOod.......", ".....dood.......", ".....ddd........", "................"],
        "hull": ["................", ".dddddddddddddd.", ".dCCCCCCCCCCCcd.", ".dCdcccIIcccdcd.", ".dCcccIIIIccccd.", ".dCccIIwwIIcccd.",
                 ".dCcIIwwwwIIccd.", ".dCcIIwwwwIIccd.", ".dCccIIwwIIcccd.", ".dCcccIIIIccccd.", ".dCccccIIcccccd.", ".dCdccccccccdcd.",
                 "..dCccccccccd...", "...ddccccccd....", ".....dddddd.....", "................"],
        "wings": ["................", "................", ".............dd.", "..........dddBd.", ".......dddbbBBd.", "....dddbbbbbBbd.",
                  ".dddBbbbbbbbbbd.", ".dBBbbbbbbbbbdd.", ".dbbbbbbbbbbdd..", ".dbbbbbbbdddoo..", ".dbbbbdddoo.....", ".dbdddoo........",
                  ".ddoo...........", "................", "................", "................"],
        "gyroscope": ["......dddd......", "....ddGGGGdd....", "...dGGddddGGd...", "..dGdd.dd.ddGd..", "..dGd.dIId.dgd..", ".dGd..dIId..dgd.",
                      ".dGddddIIddddgd.", ".dGIIwwwwwwIIgd.", ".dGdiiiiiiiidgd.", ".dGddddIIddddgd.", ".dGd..dIId..dgd.", "..dGd.dIId.dgd..",
                      "..dGdd.dd.ddgd..", "...dggddddggd...", "....ddggggdd....", "......dddd......"],
        "gear": ["................", "......dddd......", "......dwId......", "......dwId......", "......dwId......", "...ddddIidddd...",
                 "...dIIIIIIIId...", "...dddddddddd...", "..dkkd....dkkd..", ".dkkkkd..dkkkkd.", ".dkIIkd..dkIIkd.", ".dkIwkd..dkIwkd.",
                 ".dkkkkd..dkkkkd.", "..dkkd....dkkd..", "...dd......dd...", "................"],
    }
    for name, rows in art.items():
        image = Image.new("RGBA", (16, 16))
        for y, row in enumerate(rows):
            for x, key in enumerate(row[:16]):
                if key in keys:
                    image.putpixel((x, y), (*keys[key], 255))
        (ASSETS / "textures/item").mkdir(parents=True, exist_ok=True)
        image.save(ASSETS / f"textures/item/{name}.png")


def write_recipes():
    names = {"biplane": "Papillon Biplane", "racer": "Papillon Racer", "jet": "Papillon Jet", "seaplane": "Papillon Seaplane",
             "gyrocopter": "Papillon Gyrocopter", "airship": "Papillon Airship", "engine": "Big Engine", "propeller": "Fine Propeller",
             "hull": "Reinforced Hull", "wings": "Wide Wings", "gyroscope": "Gyroscope", "gear": "Strong Landing Gear"}
    for name, (rows, key) in {**RECIPES, **PARTS}.items():
        what = {"part": name} if name in PARTS else {} if name == "biplane" else {"craft": name}
        title = "papillon_aircraft.item" + ("" if name == "biplane" else f".{name}")
        result = {"id": "minecraft:minecart", "count": 1, "components": {
            "minecraft:custom_data": {MOD: what},
            "minecraft:custom_name": {"translate": title, "fallback": names[name], "italic": False},
            "minecraft:item_model": f"{MOD}:{name}"}}
        recipe = {"type": "minecraft:crafting_shaped", "category": "misc", "key": key, "pattern": rows, "result": result}
        folder = ASSETS.parent.parent / "data" / MOD / "recipe"
        (folder / f"{name}.json").write_text(json.dumps(recipe, indent=2) + "\n")


if __name__ == "__main__":
    draw_textures()
    draw_models()
    draw_parts()
    write_recipes()
