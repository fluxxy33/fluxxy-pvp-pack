#!/usr/bin/env python3
"""Draws the icons of the mods without a butterfly, from nothing: python3 tools/draw_mod_icons.py"""
import math
import pathlib
import random

from PIL import Image, ImageDraw, ImageFilter

ROOT = pathlib.Path(__file__).parent.parent
N, SCALE = 64, 8


def ground(top, bottom):
    """A rounded square, lighter in its middle."""
    im = Image.new("RGBA", (N, N))
    for y in range(N):
        for x in range(N):
            t = y / N
            near = max(0, 1 - math.hypot(x - 32, y - 30) / 40) * 0.5
            im.putpixel((x, y), tuple(int(min(255, (a + (b - a) * t) * (1 + near))) for a, b in zip(top, bottom)) + (255,))
    return im


def glow(im, shape, color, radius, strength=1.0):
    light = Image.new("RGBA", im.size, color + (0,))
    mask = Image.new("L", im.size, 0)
    shape(ImageDraw.Draw(mask))
    mask = mask.filter(ImageFilter.GaussianBlur(radius)).point(lambda v: min(255, int(v * strength)))
    light.putalpha(mask)
    im.alpha_composite(light)


def art(im, rows, palette, at):
    """Pixels written as text: a letter is a colour of `palette`, a dot is nothing."""
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c != ".":
                im.putpixel((at[0] + x, at[1] + y), palette[c] + (255,))


GEM = [
    "....kkkkkkkk....",
    "...kwwllllmmk...",
    "..kwwllllmmmdk..",
    ".kwwllllmmmmddk.",
    "kwllllllmmmmmddk",
    "kkkkkkkkkkkkkkkk",
    "klllmmmmmmmddddk",
    ".klllmmmmmmdddk.",
    "..kllmmmmmmddk..",
    "...kllmmmmddk...",
    "....klmmmddk....",
    ".....klmmdk.....",
    "......kmdk......",
    ".......kk.......",
]


def gem(im, at, light, mid, dark):
    art(im, GEM, {"k": (18, 14, 30), "w": (255, 255, 255), "l": light, "m": mid, "d": dark}, at)


def loot_beams():
    im = ground((22, 26, 58), (10, 10, 26))
    gold = (255, 190, 60)
    glow(im, lambda d: d.rectangle((26, 0, 37, 50), fill=255), gold, 5)
    glow(im, lambda d: d.rectangle((29, 0, 34, 50), fill=255), (255, 240, 190), 1.5, 1.2)
    glow(im, lambda d: d.ellipse((10, 42, 53, 60), outline=255, width=2), gold, 1.2, 1.8)
    glow(im, lambda d: d.ellipse((18, 45, 45, 57), fill=255), gold, 3)
    draw = ImageDraw.Draw(im)
    for x, y, s in ((17, 30, 2), (45, 22, 2), (42, 38, 1), (21, 14, 1), (48, 9, 1), (14, 42, 1), (39, 12, 1)):
        draw.rectangle((x, y, x + s, y + s), fill=(255, 226, 140, 255))
    gem(im, (24, 38), (255, 226, 130), (250, 176, 50), (196, 110, 24))
    return im


def tooltips():
    im = ground((44, 24, 72), (16, 10, 32))
    violet = (206, 110, 255)
    glow(im, lambda d: d.rectangle((7, 11, 56, 52), fill=255), violet, 4, 0.9)
    draw = ImageDraw.Draw(im)
    draw.rectangle((7, 11, 56, 52), fill=(20, 8, 32, 255))
    for i in range(42):
        t = i / 41
        c = tuple(int(a + (b - a) * t) for a, b in zip((240, 170, 255), (120, 50, 190))) + (255,)
        for x in (8, 9, 54, 55):
            im.putpixel((x, 11 + i), c)
    draw.rectangle((8, 11, 55, 12), fill=(240, 170, 255, 255))
    draw.rectangle((8, 51, 55, 52), fill=(120, 50, 190, 255))
    for x, y in ((8, 12), (55, 12), (8, 51), (55, 51), (32, 11), (32, 52)):
        draw.polygon(((x - 3, y), (x, y - 3), (x + 3, y), (x, y + 3)), fill=(255, 236, 255, 255), outline=(120, 50, 190, 255))
    gem(im, (13, 18), (255, 190, 255), violet, (120, 40, 180))
    for y, a, b, c in ((19, 33, 49, violet), (24, 33, 45, violet), (37, 14, 49, (170, 170, 190)), (42, 14, 41, (90, 220, 130)), (47, 14, 34, (90, 160, 255))):
        draw.rectangle((a, y, b, y + 1), fill=c + (255,))
    return im


def cube(draw, x, y, s, top, left, right):
    """A block seen from a corner, `x`,`y` its top corner."""
    h, line = s // 2, (18, 16, 24, 255)
    a, b, c, d = (x, y), (x + s, y + h), (x, y + s), (x - s, y + h)
    draw.polygon((a, b, c, d), fill=top, outline=line)
    draw.polygon((d, c, (x, y + s * 2), (x - s, y + h + s)), fill=left, outline=line)
    draw.polygon((c, b, (x + s, y + h + s), (x, y + s * 2)), fill=right, outline=line)


def drops():
    im = ground((70, 120, 170), (40, 70, 100))
    draw = ImageDraw.Draw(im)
    draw.polygon(((0, 44), (32, 32), (63, 44), (63, 63), (0, 63)), fill=(74, 132, 58, 255))
    rng = random.Random(4)
    for _ in range(150):
        x, y = rng.randrange(N), rng.randrange(36, N)
        if im.getpixel((x, y))[1] == 132:
            im.putpixel((x, y), rng.choice([(90, 152, 68, 255), (60, 112, 48, 255)]))
    stone = ((172, 172, 178, 255), (120, 120, 128, 255), (92, 92, 100, 255))
    wood = ((206, 166, 104, 255), (122, 88, 50, 255), (94, 66, 38, 255))
    cube(draw, 19, 32, 10, *stone)
    cube(draw, 37, 36, 10, *wood)
    cube(draw, 27, 18, 10, *stone)
    # One is still falling, turning.
    glow(im, lambda d: d.line((46, 1, 46, 12), fill=255, width=3), (255, 255, 255), 1.5, 0.7)
    turned = Image.new("RGBA", (N, N))
    gem(turned, (24, 25), (170, 255, 250), (74, 222, 214), (28, 140, 150))
    im.alpha_composite(turned.rotate(28, resample=Image.NEAREST).crop((20, 20, 44, 44)), (36, 6))
    return im


def leaves():
    im = ground((120, 196, 240), (70, 140, 200))
    draw = ImageDraw.Draw(im)
    draw.ellipse((-20, 50, 84, 90), fill=(84, 150, 62, 255))
    draw.rectangle((28, 38, 35, 56), fill=(110, 78, 46, 255), outline=(52, 36, 22, 255))
    draw.line((31, 40, 31, 54), fill=(84, 58, 34, 255))
    rng = random.Random(11)
    # Back to front and dark to light, small leaves pile up into a round crown.
    for shade, puffs in enumerate((
        ((32, 24, 23), (17, 30, 12), (47, 30, 12)),
        ((30, 21, 19), (17, 27, 9), (46, 27, 9)),
        ((26, 17, 13), (43, 22, 7), (15, 24, 5)),
        ((23, 13, 7), (41, 19, 3)),
    )):
        base = ((26, 74, 30), (44, 112, 40), (72, 152, 52), (122, 198, 78))[shade]
        for cx, cy, r in puffs:
            for _ in range(r * r * 2):
                a, d = rng.random() * math.tau, r * math.sqrt(rng.random())
                x, y = int(cx + d * math.cos(a)), int(cy + d * math.sin(a) * 0.86)
                c = tuple(max(0, min(255, v + rng.randrange(-14, 15))) for v in base) + (255,)
                for px, py in ((x, y), (x + 1, y), (x, y + 1)):
                    if 0 <= px < N and 0 <= py < N:
                        im.putpixel((px, py), c)
    return im


def banners():
    im = ground((40, 34, 84), (14, 12, 34))
    gold = (255, 206, 84)
    draw = ImageDraw.Draw(im)
    for x in range(N):
        a = min(1, min(x, 63 - x) / 12)
        for y in range(20, 44):
            old = im.getpixel((x, y))
            new = gold if y in (20, 43) else (10, 8, 22)
            im.putpixel((x, y), tuple(int(o + (n - o) * a * 0.9) for o, n in zip(old, new)) + (255,))
    glow(im, lambda d: d.ellipse((12, 12, 51, 51), fill=255), gold, 6, 0.7)
    draw.rectangle((16, 16, 47, 47), fill=(172, 118, 24, 255), outline=(30, 20, 8, 255))
    draw.rectangle((17, 17, 46, 18), fill=(255, 226, 130, 255))
    draw.rectangle((17, 17, 18, 46), fill=(255, 206, 84, 255))
    draw.rectangle((17, 45, 46, 46), fill=(116, 74, 14, 255))
    draw.rectangle((45, 17, 46, 46), fill=(130, 84, 16, 255))
    draw.rectangle((21, 21, 42, 42), fill=(120, 78, 16, 255))
    star = [(32 + math.cos(math.tau * i / 10 - math.pi / 2) * (11 if i % 2 == 0 else 4.8),
             32.5 + math.sin(math.tau * i / 10 - math.pi / 2) * (11 if i % 2 == 0 else 4.8)) for i in range(10)]
    draw.polygon(star, fill=(255, 250, 220, 255), outline=(60, 38, 10, 255))
    for x, y, s in ((7, 11, 2), (54, 14, 1), (57, 50, 2), (9, 53, 1), (30, 6, 1), (40, 55, 1), (22, 57, 2)):
        draw.rectangle((x, y, x + s, y + s), fill=(255, 236, 170, 255))
    return im


def save(path, im):
    mask = Image.new("L", (N, N), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, N - 1, N - 1), radius=9, fill=255)
    im.putalpha(mask)
    im.resize((N * SCALE, N * SCALE), Image.NEAREST).save(ROOT / path, optimize=True)


save("loot_beams_glow/icon.png", loot_beams())
save("rarity_tooltips/icon.png", tooltips())
save("realistic_drops/icon.png", drops())
save("bushy_leaves/icon.png", leaves())
save("advancement_banners/icon.png", banners())
