"""The creatures' models: writes src/models.rs (read by src/client.rs) and draws the skins that fit them.

    python3 tools/models.py <end-awakening checkout>      (after tools/textures.py)

Texels, 16 to a block; y goes down and the feet are at 24; the front is towards -z. The bosses' boxes and
skins are the author's own, from End Awakening; the other creatures are drawn here from scratch.
"""
import json, shutil, sys
from pathlib import Path
import numpy as np
from textures import P, noise, ramp, rgb, save

ROOT = Path(__file__).resolve().parent.parent
MODELS = {}


class Model:
    """`scale` enlarges it. `material` names a palette of textures.py."""

    def __init__(self, name, scale=1.0, size=None):
        self.name, self.scale, self.size, self.parts, self.boxes = name, scale, size, [], []

    def part(self, name, parent=None, at=(0, 0, 0), turn=(0, 0, 0), move=(), look=False, boxes=()):
        """A box is (material, x, y, z, w, h, d, {marks}); a boss's is (u, v, x, y, z, w, h, d, mirror)."""
        part = {"name": name, "parent": parent, "at": at, "turn": turn, "boxes": []}
        if move:
            part["move"] = move
        if look:
            part["look"] = True
        self.parts.append(part)
        for box in boxes:
            if isinstance(box[0], str):
                self.boxes.append((part, box))
            else:
                part["boxes"].append(list(box[:8]) + [bool(box[8]) if len(box) > 8 else False])
        return self

    def pair(self, name, parent=None, at=(0, 0, 0), turn=(0, 0, 0), move=(), boxes=()):
        """The left part as given, and the right one, its mirror image with the same skin."""
        flip = [(c, -a if c in ("yRot", "zRot") else a, s, p + (np.pi if d == "walk" else 0), d) for c, a, s, p, d in move]
        self.part(f"left_{name}", parent, at, turn, move, boxes=boxes)
        self.part(f"right_{name}", parent, (-at[0], *at[1:]), (turn[0], -turn[1], -turn[2]), flip,
                  boxes=[(m, -x - w, y, z, w, h, d, {**(rest[0] if rest else {}), "mirror": f"left_{name}"})
                         for m, x, y, z, w, h, d, *rest in boxes])
        return self

    def finish(self):
        if self.boxes:
            self.paint()
        MODELS[self.name] = {"scale": self.scale, "texture": self.size, "parts": self.parts}

    def paint(self):
        """Packs the boxes' unfolded faces in rows and paints them."""
        width, x, y, row, places, todo = 128, 0, 0, 0, {}, []
        for part, (material, bx, by, bz, w, h, d, *rest) in self.boxes:
            marks = rest[0] if rest else {}
            twin = marks.get("mirror")
            key = (twin or part["name"], len(part["boxes"]))
            if twin is None:
                if x + 2 * (w + d) > width:
                    x, y, row = 0, y + row, 0
                places[key] = (x, y)
                todo.append((x, y, material, w, h, d, marks))
                x, row = x + 2 * (w + d), max(row, d + h)
            part["boxes"].append([*places[key], bx, by, bz, w, h, d, twin is not None])
        height = 32
        while height < y + row:
            height *= 2
        self.size = [width, height]
        pixels, alpha = np.zeros((height, width, 3)), np.zeros((height, width))
        for i, (u, v, material, w, h, d, marks) in enumerate(todo):
            faces = {"up": (u + d, v, w, d, .22), "down": (u + d + w, v, w, d, -.25), "right": (u, v + d, d, h, -.04),
                     "front": (u + d, v + d, w, h, .06), "left": (u + d + w, v + d, d, h, -.04), "back": (u + 2 * d + w, v + d, w, h, -.08)}
            for face, (fx, fy, fw, fh, light) in faces.items():
                grain = noise(f"{self.name}{i}{face}", (max(1, fh // 3), max(1, fw // 3)), (fh, fw), grain=.4) * .5 + .25 + light
                if face not in ("up", "down"):
                    grain -= np.linspace(-.08, .14, fh)[:, None]
                if fw > 3 and fh > 3:   # a darker rim keeps boxes of one colour apart
                    grain[[0, -1]] -= .12; grain[:, [0, -1]] -= .12
                pixels[fy:fy + fh, fx:fx + fw] = ramp(grain.clip(0, .999), P[material])
                alpha[fy:fy + fh, fx:fx + fw] = 255
                for mx, my, mw, mh, colour in marks.get(face, ()):
                    pixels[fy + my:fy + min(my + mh, fh), fx + mx:fx + min(mx + mw, fw)] = rgb(colour)
        save(f"entity/{self.name}", pixels, alpha)


WALK = lambda amount, phase=0.0: [("xRot", amount, 0.6662, phase + np.pi / 2, "walk")]
SWAY = lambda channel, amount, speed, phase=0.0: (channel, amount, speed, phase, "age")


def golems():
    def golem(name, scale, body, plate, glow, crown):
        m = Model(name, scale)
        m.part("body", at=(0, 13, 0), boxes=[
            (body, -9, -14, -5, 18, 10, 10, {"front": [(7, 3, 4, 4, glow), (8, 2, 2, 6, glow)]}), (plate, -6, -4, -4, 12, 5, 8)])
        m.part("head", "body", at=(0, -14, -2), look=True, boxes=[
            (plate, -4, -9, -5, 8, 9, 8, {"front": [(1, 4, 2, 1, glow), (5, 4, 2, 1, glow), (3, 5, 2, 4, "1a1020")]})])
        if crown:
            for i, x in enumerate((-3, 0, 3)):
                m.part(f"crown{i}", "head", at=(x, -9, -4), turn=(0.15, 0, x * 0.06), boxes=[("sun", -1, -5 if i == 1 else -3, -1, 2, 5 if i == 1 else 3, 2)])
        else:
            m.part("crest", "head", at=(0, -9, 0), turn=(-0.2, 0, 0), boxes=[(plate, -1, -3, -4, 2, 4, 7)])
        m.pair("arm", "body", at=(9, -12, 0), move=[("xRot", 0.7, 0.6662, -np.pi / 2, "walk"), SWAY("zRot", 0.03, 0.05)], boxes=[
            (plate, 0, -3, -4, 6, 7, 8), (body, 0, 4, -3, 5, 15, 6, {"front": [(1, 11, 3, 1, glow)]})])
        m.pair("spike", "body", at=(6, -13, 3), turn=(-0.5, 0, 0.4), boxes=[(plate if not crown else "sun", -1, -7, -1, 3, 8, 3)])
        m.pair("leg", at=(4, 14, 0), move=WALK(0.6), boxes=[(body, -3, 0, -3, 6, 10, 6)])
        m.finish()
    golem("amber_golem", 1.0, "amber_stone", "amber", "ffdc7a", False)
    golem("builder_sentinel", 1.18, "purpur", "builder", "6be8f0", False)
    golem("builder_colossus", 1.75, "builder", "purpur", "ffdf85", True)


def fliers():
    m = Model("void_ray", 1.9)
    m.part("body", at=(0, 19, 0), move=[SWAY("y", 0.8, 0.2)], boxes=[
        ("voidite", -4, -2, -7, 8, 4, 13, {"front": [(0, 1, 2, 1, "a5f2ff"), (6, 1, 2, 1, "a5f2ff")], "down": [(2, 3, 4, 7, "6a5cee")]})])
    m.pair("horn", "body", at=(3, 0, -7), turn=(0, -0.25, 0), boxes=[("dark", -1, -1, -5, 2, 2, 5)])
    m.pair("wing", "body", at=(4, -1, -1), move=[SWAY("zRot", 0.45, 0.2)], boxes=[("voidite", 0, 0, -5, 9, 2, 11)])
    m.pair("tip", "left_wing", at=(9, 0, 0), move=[SWAY("zRot", 0.4, 0.2, -0.8)], boxes=[("mushroom", 0, 0, -3, 8, 1, 7)])
    # The mirrored tip belongs to the other wing.
    m.parts[-1]["parent"], m.parts[-1]["at"] = "right_wing", (-9, 0, 0)
    m.part("tail", "body", at=(0, 0, 6), move=[SWAY("yRot", 0.2, 0.12)], boxes=[("voidite", -1, -1, 0, 3, 2, 9)])
    m.part("sting", "tail", at=(0, 0, 9), move=[SWAY("yRot", 0.3, 0.12, -0.7)], boxes=[("dark", -1, -1, 0, 2, 1, 9)])
    m.finish()

    m = Model("builder_specter", 0.9)
    m.part("body", at=(0, 16, 0), move=[SWAY("y", 0.8, 0.15)], boxes=[("basalt", -2, -1, -1, 5, 6, 3)])
    m.part("veil", "body", at=(0, 5, 0), turn=(0.3, 0, 0), move=[SWAY("xRot", 0.15, 0.18)], boxes=[("moonstone", -2, 0, -1, 4, 4, 2)])
    m.part("head", "body", at=(0, -1, 0), look=True, boxes=[
        ("builder", -3, -6, -3, 6, 6, 6, {"front": [(1, 3, 1, 1, "a5f2ff"), (4, 3, 1, 1, "a5f2ff"), (0, 0, 6, 1, "f0bd4c")]})])
    m.pair("arm", "body", at=(3, 0, 0), turn=(-0.9, 0, 0), move=[SWAY("xRot", 0.2, 0.2)], boxes=[("basalt", 0, 0, -1, 2, 5, 2)])
    m.pair("wing", "body", at=(1, 1, 2), turn=(0.3, -0.5, 0), move=[SWAY("yRot", 0.45, 0.9)], boxes=[("moonstone", 0, -3, 0, 7, 6, 1)])
    m.finish()

    m = Model("dawn_sprite", 0.8)
    m.part("body", at=(0, 17, 0), move=[SWAY("y", 0.8, 0.15)], boxes=[("dawn_grass", -2, 0, -1, 4, 5, 3)])
    m.part("skirt", "body", at=(0, 4, 0), boxes=[("pink", -3, 0, -2, 6, 3, 5)])
    m.part("head", "body", look=True, boxes=[
        ("opal", -3, -6, -3, 6, 6, 6, {"front": [(1, 3, 1, 2, "2a8576"), (4, 3, 1, 2, "2a8576"), (2, 5, 2, 1, "f59ae4")]}), ("pink", -4, -8, -4, 8, 2, 8)])
    m.pair("antenna", "head", at=(1, -8, -1), turn=(-0.3, 0, 0.4), boxes=[("sun", 0, -4, 0, 1, 4, 1)])
    m.pair("wing", "body", at=(1, 1, 2), turn=(0.2, -0.6, 0), move=[SWAY("yRot", 0.6, 1.4)], boxes=[("opal", 0, -5, 0, 8, 9, 1)])
    m.pair("arm", "body", at=(2, 1, 0), turn=(-0.4, 0, -0.2), move=[SWAY("xRot", 0.2, 0.2)], boxes=[("dawn_grass", 0, 0, -1, 1, 4, 2)])
    m.finish()

    m = Model("cinder_wraith")
    m.part("head", at=(0, 2, 0), look=True, move=[SWAY("y", 0.8, 0.12)], boxes=[
        ("cinder", -4, -5, -4, 8, 8, 8, {"front": [(1, 3, 2, 2, "ffd27a"), (5, 3, 2, 2, "ffd27a"), (2, 6, 4, 1, "ff8a3d")]}), ("ash", -5, -6, -5, 10, 2, 10)])
    m.part("heart", at=(0, 13, 0), move=[SWAY("y", 1.0, 0.15), ("yRot", 0, 0.1, 0, "spin")], boxes=[("ember", -2, -5, -2, 4, 10, 4, {"front": [(1, 3, 2, 4, "ffc04d")], "back": [(1, 3, 2, 4, "ffc04d")]})])
    for ring, (count, radius, y, speed) in enumerate(((4, 9, 8, 0.09), (4, 6, 16, -0.13))):
        m.part(f"ring{ring}", at=(0, y, 0), move=[("yRot", 0, speed, 0, "spin"), SWAY("y", 1.2, 0.1, ring * 2)])
        for i in range(count):
            a = 2 * np.pi * i / count
            m.part(f"ring{ring}_{i}", f"ring{ring}", at=(np.cos(a) * radius, 0, np.sin(a) * radius), turn=(0, -a, 0.15),
                   boxes=[("cinder" if i % 2 else "ash", -1, -4, -1, 2, 8, 2)])
    m.finish()


def walkers():
    m = Model("crystal_enderman")
    m.part("body", at=(0, -4, 0), boxes=[("dark", -4, -14, -2, 8, 13, 4, {"front": [(3, 4, 2, 5, "52cdb6")]})])
    m.part("head", "body", at=(0, -14, 0), look=True, boxes=[
        ("dark", -4, -8, -4, 8, 8, 8, {"front": [(0, 4, 3, 1, "a6f0dc"), (5, 4, 3, 1, "a6f0dc"), (1, 4, 1, 1, "ffffff"), (6, 4, 1, 1, "ffffff")]})])
    for i, (x, y, z, rx, rz, tall) in enumerate(((3, 1, 0, 0, 0.5, 7), (-3, 1, 1, -0.2, -0.45, 9), (0, 2, 2, -0.6, 0, 8), (2, 5, 2, -0.8, 0.3, 6), (-2, 7, 2, -0.9, -0.2, 5))):
        m.part(f"crystal{i}", "body", at=(x, y - 14, z), turn=(rx, 0, rz), boxes=[("aurorite", -1, -tall, -1, 2, tall, 2)])
    m.part("horn", "head", at=(0, -8, 0), turn=(-0.3, 0, 0.2), boxes=[("aurorite", -1, -5, -1, 2, 6, 2)])
    m.pair("arm", "body", at=(5, -12, 0), move=[("xRot", 0.35, 0.6662, -np.pi / 2, "walk"), SWAY("zRot", 0.03, 0.07)], boxes=[("dark", -1, -1, -1, 2, 27, 2), ("aurorite", -2, 24, -2, 4, 5, 4)])
    m.pair("leg", at=(2, -5, 0), move=WALK(0.5), boxes=[("dark", -1, 0, -1, 2, 29, 2)])
    m.finish()

    m = Model("frost_stalker")
    m.part("body", boxes=[("star_snow", -4, 0, -2, 8, 11, 4, {"front": [(1, 2, 6, 1, "2c5cb3"), (1, 5, 6, 1, "2c5cb3"), (2, 8, 4, 1, "2c5cb3")]}), ("star_ice", -5, 9, -3, 10, 5, 6)])
    m.part("head", look=True, boxes=[
        ("star_snow", -4, -8, -4, 8, 8, 8, {"front": [(1, 3, 2, 2, "1d3f8a"), (5, 3, 2, 2, "1d3f8a"), (2, 6, 4, 1, "4380d6"), (1, 4, 1, 1, "aed4ff"), (6, 4, 1, 1, "aed4ff")]}),
        ("star_ice", -5, -9, -4, 10, 4, 9)])
    for i, (x, z, r, tall) in enumerate(((-3, 0, -0.35, 5), (0, 1, 0, 7), (3, 0, 0.35, 5))):
        m.part(f"icicle{i}", "head", at=(x, -9, z), turn=(-0.2, 0, r), boxes=[("ice", -1, -tall, -1, 2, tall, 2)])
    m.part("left_arm", at=(5, 2, 0), turn=(-1.35, 0.35, 0), move=[SWAY("zRot", 0.04, 0.07)], boxes=[("star_snow", -1, -1, -1, 2, 12, 2)])
    m.part("right_arm", at=(-5, 2, 0), turn=(-1.35, -0.1, 0), move=[SWAY("zRot", -0.04, 0.07)], boxes=[("star_snow", -1, -1, -1, 2, 12, 2)])
    m.part("bow", "left_arm", at=(0, 11, 0), boxes=[("ice", -1, -1, -6, 1, 2, 12)])
    for i, z in enumerate((-6, 6)):
        m.part(f"limb{i}", "bow", at=(0, 0, z), turn=(-0.6 if i else 0.6, 0, 0), boxes=[("ice", -1, -5, -1, 1, 5, 2)])
    m.pair("leg", at=(2, 12, 0), move=WALK(1.1), boxes=[("star_snow", -1, 0, -1, 2, 12, 2)])
    m.finish()

    for name, cloth, trim, tool in (("errant", "star_ice", "f0bd4c", "opal"), ("errant_smith", "crimson", "ffc04d", "voidite"), ("errant_gardener", "dawn_grass", "ffcbe6", "mushroom")):
        m = Model(name, 1.02)
        m.part("body", at=(0, -2, 0), boxes=[("dark", -4, 0, -3, 8, 12, 6), (cloth, -5, 0, -4, 10, 22, 8, {
            "front": [(4, 0, 2, 22, trim), (0, 20, 10, 1, trim), (0, 9, 10, 2, "3b2410")], "back": [(0, 20, 10, 1, trim)], "left": [(0, 20, 8, 1, trim)], "right": [(0, 20, 8, 1, trim)]})])
        m.part("pack", "body", at=(0, 1, 4), boxes=[("brown", -4, 0, 0, 8, 10, 4, {"back": [(3, 4, 2, 2, trim)]}), (tool, -5, -3, 0, 10, 3, 3)])
        m.part("head", "body", look=True, boxes=[
            ("basalt", -4, -10, -4, 8, 10, 8, {"front": [(1, 4, 2, 2, "e25cff"), (5, 4, 2, 2, "e25cff"), (3, 6, 2, 3, "2f2848")]}),
            (cloth, -5, -11, -4, 10, 5, 9, {"front": [(0, 4, 10, 1, trim)]})])
        m.part("hood", "head", at=(0, -10, 4), turn=(-0.7, 0, 0), boxes=[(cloth, -3, -1, 0, 6, 5, 6)])
        m.pair("arm", "body", at=(5, 1, 0), turn=(-0.75, 0, -0.12), move=[SWAY("xRot", 0.05, 0.06)], boxes=[(cloth, 0, 0, -2, 4, 11, 4, {"front": [(0, 9, 4, 1, trim)]})])
        m.part("staff", "right_arm", at=(-2, 11, 0), turn=(0.75, 0, 0), boxes=[("brown", -1, -16, -1, 2, 27, 2), (tool, -2, -20, -2, 4, 4, 4)])
        m.pair("leg", at=(2, 18, 0), move=WALK(0.5), boxes=[("dark", -2, 0, -2, 4, 6, 4)])
        m.finish()


def beasts():
    m = Model("aurochs", 1.1)
    m.part("body", at=(0, 6, 1), boxes=[("bone", -6, -6, -10, 12, 12, 20), ("dawn_soil", -7, -8, -11, 14, 11, 10)])
    m.part("tail", "body", at=(0, -4, 10), turn=(0.3, 0, 0), move=[SWAY("zRot", 0.15, 0.09)], boxes=[("dawn_soil", -1, 0, 0, 2, 10, 2)])
    m.part("head", at=(0, 3, -10), look=True, boxes=[
        ("bone", -4, -4, -7, 8, 8, 7, {"front": [(0, 2, 1, 2, "2a1f33"), (7, 2, 1, 2, "2a1f33")]}), ("dawnstone", -3, 0, -9, 6, 4, 2, {"front": [(1, 1, 1, 1, "593a4c"), (4, 1, 1, 1, "593a4c")]}), ("dawn_soil", -4, -6, -5, 8, 2, 5)])
    m.pair("horn", "head", at=(4, -3, -3), turn=(0, 0, -0.25), boxes=[("sun", 0, -1, -1, 6, 2, 2)])
    m.pair("tip", "left_horn", at=(5, 0, 0), turn=(-0.3, 0, 0.2), boxes=[("sun", 0, -6, -1, 2, 7, 2)])
    m.parts[-1]["parent"], m.parts[-1]["at"] = "right_horn", (-5, 0, 0)
    m.pair("ear", "head", at=(4, -1, -2), turn=(0, 0, 0.3), boxes=[("dawn_soil", 0, 0, -1, 4, 2, 1)])
    for i, z in enumerate((-6, 8)):
        m.pair(f"leg{i}", at=(4, 12, z), move=WALK(1.0, i * np.pi), boxes=[("bone", -2, 0, -2, 4, 12, 4, {f: [(0, 10, 4, 2, "4b3e38")] for f in ("front", "back", "left", "right")})])
    m.finish()

    m = Model("void_creeper", 1.25)
    parent, sizes = None, ((8, 6, 6), (10, 7, 5), (8, 6, 5), (6, 4, 5), (3, 2, 5))
    for i, (w, h, d) in enumerate(sizes):
        marks = {"up": [(w // 2 - 1, 1, 2, d - 2, "24b7c6")]}
        if i == 0:
            marks["front"] = [(1, 1, 1, 1, "66e0e2"), (6, 1, 1, 1, "66e0e2"), (2, 2, 1, 1, "66e0e2"), (5, 2, 1, 1, "66e0e2")]
        m.part(f"ring{i}", at=(0, 24 - h, -9 + sum(s[2] for s in sizes[:i])), move=[SWAY("yRot", 0.12 + 0.03 * i, 0.5, -i * 0.9), SWAY("x", 0.4 + 0.2 * i, 0.5, -i * 0.9 + 1)],
               boxes=[("void_soil" if i % 2 else "voidite", -w // 2, 0, 0, w, h, d, marks)])
    m.pair("fang", "ring0", at=(3, 4, 0), turn=(0, 0.3, 0), move=[SWAY("yRot", 0.2, 0.4)], boxes=[("bone", -1, -1, -5, 2, 2, 5)])
    m.pair("feeler", "ring0", at=(2, 0, 1), turn=(-0.4, 0, 0.4), move=[SWAY("xRot", 0.15, 0.25)], boxes=[("mushroom", 0, -6, 0, 1, 6, 1)])
    m.finish()

    m = Model("obsidian_beetle", 0.95)
    m.part("body", at=(0, 17, 1), boxes=[("dark", -4, -1, -6, 8, 4, 13)])
    m.pair("shell", "body", at=(0, -1, -4), move=[SWAY("zRot", 0.02, 0.15)], boxes=[("obsidian", 0, -5, 0, 7, 7, 13, {"up": [(1, 3, 2, 1, "8f5cff"), (4, 6, 1, 3, "8f5cff"), (2, 10, 3, 1, "8f5cff")]})])
    m.part("head", "body", at=(0, 0, -6), look=True, boxes=[("obsidian", -4, -3, -5, 8, 6, 5, {"front": [(1, 2, 2, 1, "b48bff"), (5, 2, 2, 1, "b48bff")]}), ("plum", -1, -8, -7, 2, 6, 3)])
    m.pair("jaw", "head", at=(2, 2, -5), turn=(0, 0.25, 0), move=[SWAY("yRot", 0.15, 0.3)], boxes=[("bone", -1, -1, -4, 2, 2, 4)])
    for i, (z, turn) in enumerate(((-3, 0.5), (1, 0), (5, -0.5))):
        m.pair(f"leg{i}", "body", at=(4, 1, z), turn=(0, turn, 0.55), move=[("yRot", 0.45, 1.3, i * 2.1, "walk"), ("zRot", 0.25, 1.3, i * 2.1 + 1.5, "walk")], boxes=[("plum", 0, -1, -1, 10, 2, 2)])
    m.finish()

    m = Model("dawn_jelly", 1.0)
    m.part("bell", at=(0, 12, 0), move=[SWAY("y", 1.2, 0.1), SWAY("yRot", 0.1, 0.05)], boxes=[
        ("pink", -6, -6, -6, 12, 8, 12, {f: [(1, 6, 10, 1, "ffffff")] for f in ("front", "back", "left", "right")}), ("opal", -4, -8, -4, 8, 2, 8)])
    m.part("core", "bell", at=(0, 2, 0), move=[SWAY("y", 0.5, 0.2)], boxes=[("sun", -2, 0, -2, 4, 5, 4)])
    for i in range(8):
        a = 2 * np.pi * i / 8
        m.part(f"arm{i}", "bell", at=(np.cos(a) * 5, 2, np.sin(a) * 5), turn=(0, np.pi / 2 - a, 0), move=[SWAY("xRot", 0.3, 0.12, i * 0.8)], boxes=[("opal" if i % 2 else "pink", -1, 0, -1, 2, 11, 1)])
    m.finish()


def bosses(source):
    skins = Path(source) / "src/main/resources/assets/endawakening/textures/entity"
    for name in ("shulker_queen", "void_worm", "void_guardian", "void_shade", "aurora_dragon", "void_dragon", "obsidian_dragon"):
        shutil.copyfile(skins / f"{name}.png", ROOT / f"assets/papillon_end/textures/entity/{name}.png")

    m = Model("dragon", 2.6, [256, 256])
    m.part("body", at=(0, 8, 0), boxes=[(0, 0, -8, -6, -16, 16, 12, 32)] + [(100, 0, -1, -10, z, 2, 4, 4) for z in (-12, -4, 4)])
    m.part("neck", "body", at=(0, -2, -16), boxes=[(0, 44, -4, -4, -12, 8, 8, 12)])
    m.part("neck2", "neck", at=(0, 0, -12), boxes=[(40, 44, -3.5, -3.5, -10, 7, 7, 10)])
    m.part("head", "neck2", at=(0, 0, -10), boxes=[(0, 64, -6, -5, -14, 12, 10, 14), (52, 64, -4, -2, -22, 8, 5, 8), (84, 64, -6, -9, -4, 2, 5, 8), (84, 64, 4, -9, -4, 2, 5, 8, True)])
    m.part("jaw", "head", at=(0, 3, -6), boxes=[(0, 88, -4, 0, -16, 8, 3, 16)])
    m.part("tail", "body", at=(0, -1, 16), turn=(-0.05, 0, 0), move=[SWAY("yRot", 0.18, 0.12)], boxes=[(0, 108, -5, -4, 0, 10, 8, 14)])
    m.part("tail2", "tail", at=(0, 0, 14), move=[SWAY("yRot", 0.22, 0.12, -0.6)], boxes=[(48, 108, -4, -3, 0, 8, 6, 14)])
    m.part("tail3", "tail2", at=(0, 0, 14), move=[SWAY("yRot", 0.26, 0.12, -1.2)], boxes=[(92, 108, -3, -2, 0, 6, 4, 14), (132, 108, -5, -0.5, 8, 10, 1, 8)])
    for side, name in ((1, "left"), (-1, "right")):
        far, mirror = lambda w: 0 if side > 0 else -w, side < 0
        m.part(f"{name}_wing", "body", at=(side * 8, -5, -6), turn=(0, 0, side * -0.1), move=[SWAY("zRot", side * 0.55, 0.22)], boxes=[(0, 132, far(30), -2, -2, 30, 4, 4, mirror), (0, 140, far(30), 0, 2, 30, 1, 26, mirror)])
        m.part(f"{name}_wing_tip", f"{name}_wing", at=(side * 30, 0, 0), move=[SWAY("zRot", side * 0.5, 0.22, -0.7)], boxes=[(0, 168, far(26), -1.5, -1.5, 26, 3, 3, mirror), (0, 175, far(26), 0, 1.5, 26, 1, 22, mirror)])
        m.part(f"{name}_front_leg", "body", at=(side * 6, 4, -10), turn=(0.9, 0, 0), boxes=[(160, 0, -2, 0, -2, 4, 10, 4, mirror), (160, 16, -2.5, 10, -4, 5, 2, 5, mirror)])
        m.part(f"{name}_hind_leg", "body", at=(side * 6, 4, 10), turn=(0.9, 0, 0), boxes=[(184, 0, -3, 0, -3, 6, 12, 6, mirror), (184, 20, -3.5, 12, -5, 7, 2, 7, mirror)])
    m.finish()

    m = Model("shulker_queen", 2.0, [256, 256])
    m.part("shell", at=(0, 24, 0), boxes=[(0, 0, -12, -10, -12, 24, 10, 24), (0, 34, -13, -11, -13, 26, 2, 26)])
    m.part("lid", "shell", at=(0, -11, 12), boxes=[(96, 0, -12, -10, -24, 24, 10, 24), (224, 34, -2, -14, -25, 4, 4, 4)])
    for i, (x, z, r) in enumerate(((0, -12, 0), (-7, -6, 0.35), (7, -6, -0.35), (-7, -18, 0.35), (7, -18, -0.35))):
        m.part(f"spike{i}", "lid", at=(x, -10, z), turn=(0 if i == 0 else 0.25 if i < 3 else -0.25, 0, r), boxes=[(216, 34, -1, -6, -1, 2, 6, 2)])
    m.part("core", "shell", at=(0, -6, 0), boxes=[(104, 34, -6, -12, -6, 12, 12, 12)])
    m.part("collar", "core", boxes=[(152, 34, -8, -1, -8, 16, 3, 16)])
    for i, (x, z) in enumerate(((8, 8), (-8, 8), (8, -8), (-8, -8))):
        m.part(f"tentacle{i}", at=(x, 23, z), boxes=[(240, 34, -1.5, 0, -1.5, 3, 9, 3)])
        m.part(f"tip{i}", f"tentacle{i}", at=(0, 8.5, 0), move=[SWAY("xRot", 0.45, 0.09, i * 1.7 - 0.8), SWAY("zRot", 0.3, 0.09, i * 1.7 - 0.8 + np.pi / 2)], boxes=[(0, 62, -1, 0, -1, 2, 8, 2)])
    for i in range(3):
        m.part(f"shard{i}", boxes=[(8, 62, -3, -5, -0.5, 6, 10, 1)])
    m.finish()

    m = Model("void_guardian", 1.0, [128, 128])
    m.part("body", at=(0, 6, 0), boxes=[(0, 0, -7, -16, -4, 14, 16, 8), (44, 0, -7.5, -3, -4.5, 15, 3, 9)])
    m.part("head", "body", at=(0, -16, 0), look=True, boxes=[(92, 0, -4, -9, -4, 8, 9, 8)])
    m.part("halo", "head", at=(0, -5, 6), boxes=[(80, 24, -7, -7, 0, 14, 1, 1), (80, 24, -7, 6, 0, 14, 1, 1), (110, 24, -7, -7, 0, 1, 14, 1), (110, 24, 6, -7, 0, 1, 14, 1)])
    for side, name in ((1, "left"), (-1, "right")):
        m.part(f"{name}_horn", "head", at=(side * 3.5, -7, 0), turn=(-0.25, 0, side * 0.4), boxes=[(0, 24, -1, -7, -1, 2, 7, 2, side < 0)])
        m.part(f"{name}_pauldron", "body", at=(side * 7, -15, 0), turn=(0, 0, side * -0.15), boxes=[(8, 24, -1 if side > 0 else -6, -3, -4.5, 7, 5, 9, side < 0)])
        m.part(f"{name}_arm", "body", at=(side * 9.5, -14, 0), boxes=[(40, 24, -2.5, -1, -2.5, 5, 18, 5, side > 0)])
        m.part(f"{name}_leg", at=(side * 3.5, 6, 0), move=WALK(1.1, np.pi if side > 0 else 0), boxes=[(60, 24, -2.5, 0, -2.5, 5, 18, 5, side > 0)])
    m.part("sword", "right_arm", at=(0, 16, 0), boxes=[(26, 47, -1, -3, -1, 2, 6, 2), (34, 47, -4, -1, -4, 8, 2, 3), (56, 47, -0.5, -1.5, -30, 1, 3, 26)])
    m.part("cape", "body", at=(0, -15, 4), boxes=[(0, 47, -6, 0, 0, 12, 22, 1)])
    m.finish()

    m = Model("void_worm", 2.0, [256, 256])
    m.part("head", at=(0, 16, 0), boxes=[(0, 0, -8, -7, -9, 16, 14, 18)])
    m.part("jaw", "head", at=(0, 5, 6), boxes=[(68, 0, -7, 0, -16, 14, 4, 16)])
    for side, name in ((1, "left"), (-1, "right")):
        m.part(f"{name}_mandible", "head", at=(side * 7, 2, -8), boxes=[(128, 0, -1.5, -1.5, -12, 3, 3, 12, side < 0)])
        m.part(f"{name}_horn", "head", at=(side * 5, -7, 2), turn=(0.5, 0, side * 0.35), boxes=[(158, 0, -1, -7, -1, 2, 7, 2, side < 0)])
    rings = ((14, 12, 166, 0), (13, 11, 0, 32), (12, 11, 50, 32), (12, 10, 98, 32), (11, 10, 146, 32), (10, 9, 192, 32), (9, 8, 0, 55), (8, 7, 42, 55), (7, 6, 82, 55), (6, 5, 120, 55))
    for i, (w, h, u, v) in enumerate(rings):
        m.part(f"segment{i}", boxes=[(u, v, -w / 2, -h / 2, 0, w, h, 12), (184, 55, -1, -h / 2 - 5, 4, 2, 5, 2)])
    m.part("segment10", boxes=[(156, 55, -2, -1.5, 0, 4, 3, 10)])
    m.finish()


if __name__ == "__main__":
    golems(); fliers(); walkers(); beasts()
    bosses(sys.argv[1])
    lines = ",\n".join(f'"{name}": {json.dumps(model, default=lambda v: v.item())}' for name, model in MODELS.items())
    (ROOT / "src/models.rs").write_text(
        "//! Data written by the tools, in a `.rs` file: a .hmod carries only the .rs and .toml files of src/.\n"
        'pub const MODELS: &str = r#"{\n' + lines + '\n}\n"#;\n')
    print(len(MODELS), "models")
