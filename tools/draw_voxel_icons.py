#!/usr/bin/env python3
"""Draws the icons of the newest mods, voxel by voxel: python3 tools/draw_voxel_icons.py [mod…]"""

import math
import pathlib
import random
import sys

from PIL import Image, ImageChops, ImageDraw, ImageFilter

K = 2
W = 512 * K
C, SN = math.cos(math.pi / 6), 0.5


class Icon:
    def __init__(self, top, mid, low, glow, at=(256, 200), seed=7):
        self.rng = random.Random(seed)
        self.im = Image.new("RGBA", (W, W))
        bg = Image.new("RGB", (1, 64))
        for y in range(64):
            t = y / 63
            a, b, u = (top, mid, t / 0.55) if t < 0.55 else (mid, low, (t - 0.55) / 0.45)
            bg.putpixel((0, y), tuple(int(p + (q - p) * u) for p, q in zip(a, b)))
        self.im.paste(bg.resize((W, W), Image.BICUBIC))
        self.light(at, 170, 170, glow, 46, 0.6)

    def light(self, at, rx, ry, color, blur, a):
        m = Image.new("L", (W, W), 0)
        x, y = at
        ImageDraw.Draw(m).ellipse([v * K for v in (x - rx, y - ry, x + rx, y + ry)], fill=255)
        m = m.filter(ImageFilter.GaussianBlur(blur * K)).point(lambda v: int(v * a))
        layer = Image.new("RGBA", (W, W), color + (0,))
        layer.putalpha(m)
        self.im.alpha_composite(layer)

    def var(self, c, k=0.13):
        m = 1 + self.rng.uniform(-k, k)
        return tuple(min(255, int(v * m)) for v in c)

    def draw(self, vox, u, at, dim=1.0, rim=None, alpha=1.0):
        """vox: {(x, y, z): color or (top, side)}; x to the right front, z to the left front, y up.
        `at` is where the middle of its foot stands."""
        xs, _, zs = zip(*vox)
        mx, mz = (min(xs) + max(xs) + 1) / 2, (min(zs) + max(zs) + 1) / 2
        u, ox, oy = u * K, at[0] * K, at[1] * K
        layer = Image.new("RGBA", (W, W), (0, 0, 0, 0))
        dr = ImageDraw.Draw(layer)

        def p(x, y, z):
            x, z = x - mx, z - mz
            return (ox + (x - z) * C * u, oy + (x + z) * SN * u - y * u)

        for x, y, z in sorted(vox, key=lambda v: (v[0] + v[2] + v[1], v[1])):
            c = vox[x, y, z]
            top, side = c if isinstance(c[0], tuple) else (c, c)

            def face(color, k, *corners):
                fill = tuple(min(255, int(v * k * dim)) for v in color) + (255,)
                dr.polygon([p(*q) for q in corners], fill=fill, outline=fill)

            if (x, y + 1, z) not in vox:
                face(top, 1.14, (x, y + 1, z), (x + 1, y + 1, z), (x + 1, y + 1, z + 1), (x, y + 1, z + 1))
            if (x, y, z + 1) not in vox:
                face(side, 0.94, (x, y, z + 1), (x + 1, y, z + 1), (x + 1, y + 1, z + 1), (x, y + 1, z + 1))
            if (x + 1, y, z) not in vox:
                face(side, 0.68, (x + 1, y, z), (x + 1, y, z + 1), (x + 1, y + 1, z + 1), (x + 1, y + 1, z))
        if alpha < 1:
            layer.putalpha(layer.getchannel("A").point(lambda v: int(v * alpha)))
        if rim:
            edge = layer.getchannel("A").filter(ImageFilter.MaxFilter(4 * K + 1))
            self.im.paste(rim + (255,), (0, 0), edge)
        self.im.alpha_composite(layer)
        return layer

    def block(self, n, kind):
        o = {}
        for x in range(n):
            for y in range(n):
                for z in range(n):
                    if max(x, z) < n - 1 and y < n - 1:
                        continue
                    if kind == "grass":
                        edge = n - 2 - (self.rng.random() < 0.5)
                        side = self.var((104, 186, 62)) if y >= edge else self.var((138, 96, 62), 0.2)
                        o[x, y, z] = (self.var((112, 204, 66)), side)
                    else:
                        base = {"dirt": (138, 96, 62), "stone": (132, 132, 142), "brick": (170, 88, 70)}[kind]
                        o[x, y, z] = self.var(base, 0.18)
        return o

    def sparks(self, color, spots):
        dr = ImageDraw.Draw(self.im)
        for x, y, s in spots:
            dr.rectangle([v * K for v in (x, y, x + s, y + s)], fill=color + (255,))

    def save(self, path, size=512):
        mask = Image.new("L", (W, W), 0)
        ImageDraw.Draw(mask).rounded_rectangle((0, 0, W - 1, W - 1), 70 * K, fill=255)
        self.im.putalpha(mask)
        self.im.resize((size, size), Image.LANCZOS).save(path)


def box(o, lo, hi, color):
    """Fills lo..hi (hi left out) with a color, or what color(x, y, z) says."""
    for x in range(lo[0], hi[0]):
        for y in range(lo[1], hi[1]):
            for z in range(lo[2], hi[2]):
                o[x, y, z] = color(x, y, z) if callable(color) else color


def picture(rows, colors, depth=1):
    """Pixels standing up, seen from the left front."""
    o = {}
    for r, row in enumerate(rows):
        for x, c in enumerate(row):
            if c != ".":
                for z in range(depth):
                    o[x, len(rows) - 1 - r, z] = colors[c]
    return o


SKIN, HAIR = (232, 176, 134), (92, 58, 36)


def head(icon, left, right=None):
    """A head of 8, whose face looks to the left front (z = 7)."""
    face = {
        "human": (["hhhhhhhh", "hhhhhhhh", "hssssssh", "ssssssss", "swbssbws", "sssnnsss", "ssmmmmss", "ssssssss"],
                  {"h": HAIR, "s": SKIN, "w": (250, 250, 250), "b": (54, 96, 200), "n": (206, 140, 102), "m": (150, 78, 66)}),
        "beast": (["dggdggdg", "gdgggdgg", "ggdgggdg", "grrggrrg", "gryggyrg", "ggggdggg", "gwkkkkwg", "ggkwwkgg"],
                  {"g": (84, 176, 82), "d": (58, 138, 62), "r": (120, 14, 20), "y": (255, 214, 60), "k": (30, 24, 34), "w": (244, 240, 222)}),
    }
    o = {}
    for x in range(8):
        rows, colors = face[left if right is None or x < 4 else right]
        for y in range(8):
            for z in range(8):
                c = colors[rows[7 - y][x]] if z == 7 else None
                if c is None:
                    human = rows[0][0] == "h"
                    c = (HAIR if y > 3 or z < 3 else SKIN) if human else (84, 176, 82)
                o[x, y, z] = icon.var(c, 0.05 if z == 7 else 0.1)
    return o


def become_mobs():
    i = Icon((120, 70, 210), (62, 28, 122), (14, 6, 34), (150, 255, 140))
    i.draw(i.block(9, "stone"), 7, (92, 440), 0.45)
    i.draw(i.block(9, "dirt"), 7, (428, 452), 0.42)
    i.light((256, 408), 130, 44, (130, 255, 120), 14, 0.75)
    i.draw(head(i, "human", "beast"), 25, (256, 396), rim=(24, 8, 44))
    i.sparks((170, 255, 150), [(84, 150, 12), (410, 126, 13), (440, 236, 8), (62, 262, 9), (128, 70, 8), (372, 58, 9), (404, 336, 9), (96, 344, 8)])
    i.sparks((206, 150, 255), [(112, 206, 8), (384, 190, 8), (330, 40, 6), (190, 44, 7)])
    return i


def random_drops():
    i = Icon((255, 176, 66), (226, 92, 54), (58, 14, 40), (255, 240, 150), seed=3)
    n = 12
    b = i.block(n, "dirt")
    mark = ["..####..", ".######.", ".##..##.", "....###.", "...###..", "...##...", "........", "...##..."]
    for r, row in enumerate(mark):
        for x, c in enumerate(row):
            if c == "#":
                b[x + 2, n - 3 - r, n - 1] = (255, 226, 92)
                b[n - 1, n - 3 - r, n - 3 - x] = (255, 226, 92)
    gem = picture(["..####..", ".#wwaa#.", "#wwaaab#", "#waaabb#", ".#aabb#.", "..#ab#..", "...##..."],
                  {"#": (26, 128, 136), "w": (226, 255, 252), "a": (92, 232, 224), "b": (50, 184, 190)}, 2)
    apple = picture(["....g.", "...b..", ".####.", "#wyyy#", "#yyyy#", "#yyyo#", ".#oo#."],
                    {"#": (170, 104, 14), "y": (255, 206, 52), "w": (255, 250, 196), "o": (240, 160, 32), "b": (96, 62, 34), "g": (96, 190, 70)}, 2)
    egg = picture([".###.", "#wss#", "#sds#", "#dss#", ".###."],
                  {"#": (96, 40, 132), "w": (246, 226, 255), "s": (196, 128, 238), "d": (134, 70, 190)}, 2)
    i.light((256, 250), 110, 60, (255, 246, 180), 20, 0.9)
    i.draw(gem, 17, (262, 172), rim=(12, 60, 74))
    i.draw(apple, 13, (122, 226), rim=(90, 44, 8))
    i.draw(egg, 14, (398, 222), rim=(48, 16, 74))
    i.draw(b, 12.5, (256, 412), rim=(62, 26, 24))
    i.sparks((255, 246, 176), [(72, 96, 10), (430, 92, 11), (170, 60, 8), (354, 56, 8), (60, 300, 8), (446, 306, 9), (186, 232, 8), (330, 236, 8)])
    return i


def manhunt():
    i = Icon((236, 78, 58), (138, 22, 42), (24, 4, 18), (255, 176, 90), seed=5)
    i.draw(i.block(9, "stone"), 7, (84, 452), 0.42)
    i.draw(i.block(9, "brick"), 7, (432, 446), 0.45)
    rows = 17
    o = {}
    mid = (rows - 1) / 2
    for x in range(rows):
        for y in range(rows):
            far = math.hypot(x - mid, y - mid)
            if far > 8.5:
                continue
            ring = far > 6.7
            for z in range(4):
                if ring:
                    o[x, y, z] = i.var((222, 170, 64) if (x - mid) * -1 + y - mid > 0 else (184, 126, 44), 0.06)
                elif z == 1:
                    o[x, y, z] = i.var((40, 38, 58), 0.1)
    for x, y in ((8, 14), (8, 2), (14, 8), (2, 8)):
        o[x, y, 1] = (232, 226, 206)
    # The needle: red toward the one who runs, white behind.
    for up in range(-6, 7):
        half = 0 if abs(up) > 4 else 1 if abs(up) > 1 else 2
        for across in range(-half, half + 1):
            spot = (int(mid) + across + round(up * 0.35), int(mid) + up, 2)
            o[spot] = i.var((255, 58, 48) if up >= 0 else (238, 238, 246), 0.05)
    i.light((256, 424), 130, 36, (255, 150, 70), 16, 0.7)
    i.draw(o, 18, (256, 392), rim=(46, 10, 14))
    i.sparks((255, 214, 130), [(76, 120, 11), (420, 90, 12), (446, 210, 8), (56, 240, 8), (150, 50, 8), (356, 40, 7)])
    return i


def runner(i, shirt=(40, 178, 190), legs=(62, 70, 150)):
    """Leaps to the right front, arms and legs thrown out."""
    o = {}
    noise = lambda c, k=0.07: lambda *_: i.var(c, k)
    box(o, (4, 9, 2), (8, 17, 8), noise(shirt))
    box(o, (4, 17, 2), (10, 23, 8), noise(SKIN))
    box(o, (3, 21, 2), (10, 24, 8), noise(HAIR))
    box(o, (3, 18, 2), (5, 23, 8), noise(HAIR))
    for z in (3, 6):
        o[9, 19, z] = (44, 60, 120)
    # One arm ahead, the other behind.
    box(o, (7, 14, 8), (14, 17, 10), lambda x, *_: i.var(shirt if x < 10 else SKIN, 0.07))
    box(o, (-2, 13, 0), (5, 16, 2), lambda x, *_: i.var(shirt if x > 1 else SKIN, 0.07))
    # The front leg up, the back one stretched.
    box(o, (6, 7, 5), (13, 10, 8), noise(legs))
    box(o, (11, 3, 5), (14, 8, 8), lambda x, y, z: i.var(legs if y > 4 else (70, 70, 80), 0.07))
    box(o, (-1, 6, 2), (6, 9, 5), noise(legs))
    box(o, (-5, 5, 2), (0, 8, 5), lambda x, *_: i.var(legs if x > -3 else (70, 70, 80), 0.07))
    return o


def parkour_moves():
    i = Icon((92, 226, 196), (24, 118, 150), (8, 20, 52), (220, 255, 230), seed=9)
    i.draw(i.block(12, "grass"), 9.5, (104, 408), rim=(12, 40, 48))
    i.draw(i.block(12, "grass"), 9.5, (410, 478), rim=(12, 40, 48))
    r = runner(i)
    for k, (x, y, a) in enumerate(((130, 262, 0.16), (168, 262, 0.26), (208, 268, 0.42))):
        i.draw(r, 10.5, (x, y + 28 - k * 4), alpha=a)
    i.draw(r, 10.5, (268, 302), rim=(10, 30, 50))
    dr = ImageDraw.Draw(i.im, "RGBA")
    for x, y, long in ((36, 150, 90), (60, 196, 62), (30, 236, 74), (338, 96, 60), (380, 130, 84)):
        dr.polygon([v * K for v in (x, y, x + long, y + long * 0.56, x + long, y + long * 0.56 + 7, x, y + 5)], fill=(255, 255, 255, 120))
    i.sparks((255, 255, 210), [(420, 214, 11), (446, 300, 8), (196, 56, 9), (90, 84, 8), (330, 420, 8)])
    return i


def cinematic_motion_blur():
    i = Icon((70, 116, 255), (40, 44, 170), (10, 8, 44), (140, 230, 255), at=(300, 230), seed=11)
    b = i.block(12, "grass")
    # It flies to the right: the picture it leaves is smeared behind it.
    trail = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    base = i.draw(b, 13, (322, 372), alpha=0)
    base = Icon.draw(i, b, 13, (322, 372), rim=None)
    i.im = Icon((70, 116, 255), (40, 44, 170), (10, 8, 44), (140, 230, 255), at=(300, 230)).im
    for step in range(46, 0, -1):
        ghost = ImageChops.offset(base, -step * 6 * K, step * 0 * K)
        # What wraps around the edge is cut off.
        ghost.paste((0, 0, 0, 0), (W - step * 6 * K, 0, W, W))
        ghost.putalpha(ghost.getchannel("A").point(lambda v, s=step: int(v * 0.16 * (1 - s / 48))))
        trail.alpha_composite(ghost)
    i.im.alpha_composite(trail.filter(ImageFilter.GaussianBlur(3 * K)))
    i.im.paste((14, 18, 66, 255), (0, 0), base.getchannel("A").filter(ImageFilter.MaxFilter(4 * K + 1)))
    i.im.alpha_composite(base)
    dr = ImageDraw.Draw(i.im, "RGBA")
    for x, y, long, a in ((24, 128, 190, 150), (60, 164, 120, 110), (20, 400, 170, 130), (90, 432, 130, 100), (300, 96, 120, 90), (330, 440, 110, 90)):
        dr.rounded_rectangle([v * K for v in (x, y, x + long, y + 8)], 4 * K, fill=(210, 244, 255, a))
    i.sparks((230, 250, 255), [(446, 150, 11), (458, 330, 8), (400, 60, 8), (236, 60, 7)])
    return i


ICONS = {f.__name__: f for f in (cinematic_motion_blur, parkour_moves, become_mobs, random_drops, manhunt)}

if __name__ == "__main__":
    for name in sys.argv[1:] or ICONS:
        ICONS[name]().save(pathlib.Path(__file__).parent.parent / name / "icon.png")
