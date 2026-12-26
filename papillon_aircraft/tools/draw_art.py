"""Draws the biplane: its textures and its 3D models. Run from the mod's folder: python3 tools/draw_art.py

The plane is boxes in 16ths of a block around the pilot's feet, nose to +z. A model file reaches 3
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


def draw_textures():
    art = {}
    # The wings' cloth, seen from above: black edges with pale spots, as the butterfly's.
    wing = cloth(BLUE, 1)
    pen = ImageDraw.Draw(wing)
    pen.rectangle([0, 0, 15, 1], DARK[1])
    pen.rectangle([0, 13, 15, 15], DARK[1])
    for x in range(1, 16, 4):
        wing.putpixel((x + 1, 14), BLUE[4])
    art["wing"] = wing
    tip = noise(DARK[0:2], 2)
    pen = ImageDraw.Draw(tip)
    for x, y in [(2, 3), (5, 7), (2, 11), (10, 5), (11, 10)]:
        pen.rectangle([x, y, x + 1, y + 1], BLUE[4])
    art["wing_tip"] = tip
    # The hull: blue boards, a pale stripe, a dark belly.
    hull = noise(BLUE[1:3], 3)
    pen = ImageDraw.Draw(hull)
    for y in range(3, 16, 4):
        pen.line([(0, y), (15, y)], BLUE[0])
    pen.rectangle([0, 4, 15, 5], BLUE[4])
    pen.rectangle([0, 11, 15, 15], DARK[1])
    art["hull"] = hull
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
    # The butterfly on the fin.
    fin = cloth(BLUE, 10)
    rows = ["aa......aa", "abba..abba", "abbba.abbba"[:10], ".abbkkbba.", "..abkkba..", ".abbkkbba.", ".aba..aba.", "..a....a.."]
    colours = {"a": DARK[1], "b": BLUE[4], "k": DARK[0]}
    for y, row in enumerate(rows):
        for x, key in enumerate(row):
            if key in colours:
                fin.putpixel((x, y + 2), (*colours[key], 255))
    art["fin"] = fin
    for name, image in art.items():
        image.save(ASSETS / "textures/block" / f"{name}.png")


# from, to, texture; a dict gives some faces another one.
MIDDLE = [
    ([-8, 7, -10], [8, 9, 10], "wood"),
    ([-7, 9, -10], [7, 22, -8], "seat"),
    ([-7, 9, 10], [7, 20, 12], {"": "wood", "north": "dials"}),
    ([-7, 8, 12], [7, 19, 26], "hull"),
    ([-8, 7, 26], [8, 20, 32], {"": "metal", "south": "grille"}),
    ([-2, 11, 32], [2, 15, 34], "metal"),
    ([-6, 8, -24], [6, 19, -10], "hull"),
    ([-4, 10, -38], [4, 18, -24], "hull"),
    ([-2, 12, -48], [2, 17, -38], "hull"),
    ([-0.5, 17, -48], [0.5, 31, -38], "fin"),
    ([-0.5, 4, -45], [0.5, 12, -43], "metal"),
    ([-10, 2.5, 9.5], [10, 3.5, 10.5], "metal"),
    ([-7, 20, 11], [7, 21, 12], "metal"),
    ([-1, 9, 5], [1, 15, 6], "metal"),
]
# The right side; the left mirrors it.
SIDE = [
    ([-9, 8, -10], [-7, 20, 12], "hull"),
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
    ([-12, 0, 7], [-10, 6, 13], "wheel"),
    ([-9, 3, 9], [-7.5, 8, 11], "metal"),
    ([-17, 15, -48], [-2, 16, -39], "wing"),
]
PROPELLER = [([-1.5, 0.5, 34], [1.5, 25.5, 35], "wood")]


def boxes():
    left = [([-b[0], a[1], a[2]], [-a[0], b[1], b[2]], t) for a, b, t in SIDE]
    return MIDDLE + SIDE + left


def element(a, b, texture):
    small = lambda p: [round(p[0] / SHRUNK + 8, 4), round(p[1] / SHRUNK, 4), round(p[2] / SHRUNK + 8, 4)]
    w, h, d = (min(b[i] - a[i], 16) for i in range(3))
    sizes = {"down": (w, d), "up": (w, d), "north": (w, h), "south": (w, h), "west": (d, h), "east": (d, h)}
    named = texture if isinstance(texture, dict) else {"": texture}
    faces = {}
    for side, (u, v) in sizes.items():
        name = named.get(side, named[""])
        # The picture whole where it is one.
        u, v = (16, 16) if name in ("wheel", "grille", "wing_tip") else (u, v)
        faces[side] = {"uv": [0, 0, u, v], "texture": f"#{name}"}
    return {"from": small(a), "to": small(b), "faces": faces}


def model(parts, **more):
    elements = [element(*part) for part in parts]
    names = sorted({f["texture"][1:] for e in elements for f in e["faces"].values()})
    textures = {name: f"{MOD}:block/{name}" for name in names}
    return {**more, "textures": {"particle": f"{MOD}:block/hull", **textures}, "elements": elements}


def draw_models():
    def write(name, value):
        (ASSETS / "models" / f"{name}.json").write_text(json.dumps(value) + "\n")

    write("block/biplane", model(boxes()))
    write("block/propeller", model(PROPELLER))
    held = {"rotation": [20, 40, 0], "translation": [0, 3, 0], "scale": [0.55] * 3}
    display = {
        "gui": {"rotation": [28, 215, 0], "translation": [0.5, 1.5, 0], "scale": [0.62] * 3},
        "ground": {"translation": [0, 3, 0], "scale": [0.5] * 3},
        "fixed": {"rotation": [0, 180, 0], "translation": [0, 3, 0], "scale": [0.6] * 3},
        "thirdperson_righthand": held,
        "thirdperson_lefthand": held,
        "firstperson_righthand": held,
        "firstperson_lefthand": held,
    }
    write("item/biplane", model(boxes() + PROPELLER, gui_light="side", display=display))
    item = {"model": {"type": "minecraft:model", "model": f"{MOD}:item/biplane"}}
    (ASSETS / "items/biplane.json").write_text(json.dumps(item, indent=2) + "\n")


if __name__ == "__main__":
    draw_textures()
    draw_models()
