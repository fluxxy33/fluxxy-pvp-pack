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


def texture(path, box=None):
    im = Image.open(ROOT / path).convert("RGBA")
    return im.crop(box) if box else im


def lucky():
    im = ground((92, 60, 190), (26, 14, 70))
    for i in range(16):
        a, b = math.tau * i / 16, math.tau * (i + 0.5) / 16
        ray = [(32, 33)] + [(32 + math.cos(t) * 60, 33 + math.sin(t) * 60) for t in (a, b)]
        glow(im, lambda d: d.polygon(ray, fill=70), (190, 160, 255), 1)
    glow(im, lambda d: d.ellipse((12, 13, 52, 53), fill=255), (255, 214, 90), 6, 0.8)
    face = texture("lucky_blocks/assets/lucky_blocks/textures/block/lucky_block.png", (0, 0, 16, 16))
    big = face.resize((38, 38), Image.NEAREST)
    ImageDraw.Draw(im).rectangle((12, 13, 51, 52), fill=(60, 30, 6, 255))
    im.alpha_composite(big, (13, 14))
    draw = ImageDraw.Draw(im)
    for x, y, s in ((6, 10, 2), (56, 8, 2), (57, 44, 1), (5, 47, 2), (30, 5, 1), (45, 57, 2), (20, 58, 1)):
        draw.rectangle((x, y - s, x, y + s), fill=(255, 246, 200, 255))
        draw.rectangle((x - s, y, x + s, y), fill=(255, 246, 200, 255))
    return im


def tornado():
    im = ground((88, 104, 128), (30, 36, 52))
    draw = ImageDraw.Draw(im)
    dice = random.Random(7)
    draw.rectangle((0, 54, 63, 63), fill=(58, 104, 44, 255))
    draw.rectangle((0, 54, 63, 55), fill=(98, 158, 66, 255))
    for y in range(4, 57):
        t = (57 - y) / 53
        half = 3 + 23 * t ** 1.6
        middle = 32 + math.sin(y / 7) * 2.6 * (1 - t)
        for x in range(64):
            at = (x - middle) / half
            if abs(at) <= 1:
                light = 0.62 + 0.38 * math.sin(at * 2.4 + y * 0.8) - 0.28 * abs(at)
                base = (226, 214, 190)
                im.putpixel((x, y), tuple(int(max(40, min(255, c * light + 40))) for c in base) + (255,))
    for x, y in ((8, 36), (13, 25), (50, 40), (55, 29), (20, 46), (46, 49)):
        x, y = x + dice.randint(-1, 1), y + dice.randint(-1, 1)
        draw.rectangle((x, y, x + 4, y + 4), fill=(121, 85, 58, 255))
        draw.rectangle((x, y, x + 4, y + 1), fill=(110, 170, 74, 255))
    bolt = [(9, 4), (13, 4), (10, 11), (14, 11), (6, 21), (8, 14), (5, 14)]
    draw.polygon(bolt, fill=(255, 236, 130, 255))
    return im


def hook():
    im = ground((44, 122, 150), (12, 40, 62))
    draw = ImageDraw.Draw(im)
    for i in range(60):
        t = i / 59
        x, y = 4 + 22 * t, 62 - 26 * t ** 0.7
        c = (214, 172, 110) if i // 3 % 2 else (150, 108, 62)
        draw.rectangle((x, y, x + 3, y + 3), fill=c + (255,))
    glow(im, lambda d: d.ellipse((16, 6, 58, 48), fill=255), (120, 255, 240), 7, 0.55)
    item = texture("grappling_hooks/assets/grappling_hooks/textures/item/diamond_hook.png")
    big = item.resize((48, 48), Image.NEAREST)
    shade = Image.new("RGBA", big.size, (4, 16, 26, 255))
    shade.putalpha(big.getchannel("A"))
    for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 2)):
        im.alpha_composite(shade, (10 + dx, 5 + dy))
    im.alpha_composite(big, (10, 5))
    return im


def quests():
    im = ground((74, 132, 74), (22, 52, 34))
    draw = ImageDraw.Draw(im)
    skin, hair, dark = (222, 172, 128), (112, 66, 34), (30, 22, 18)
    draw.rectangle((13, 45, 50, 63), fill=(150, 54, 46, 255), outline=dark + (255,))
    draw.rectangle((28, 45, 35, 63), fill=(232, 220, 190, 255))
    draw.rectangle((18, 20, 45, 47), fill=dark + (255,))
    draw.rectangle((19, 21, 44, 46), fill=skin + (255,))
    draw.rectangle((19, 21, 44, 27), fill=hair + (255,))
    draw.rectangle((19, 28, 21, 33), fill=hair + (255,))
    draw.rectangle((42, 28, 44, 33), fill=hair + (255,))
    for x in (24, 36):
        draw.rectangle((x, 32, x + 3, 35), fill=(255, 255, 255, 255))
        draw.rectangle((x + (2 if x == 24 else 0), 32, x + (3 if x == 24 else 1), 35), fill=(52, 92, 160, 255))
    draw.rectangle((30, 36, 33, 39), fill=(196, 142, 100, 255))
    draw.rectangle((27, 42, 36, 43), fill=(150, 84, 70, 255))
    glow(im, lambda d: d.rectangle((28, 1, 35, 18), fill=255), (255, 200, 60), 4, 0.9)
    for grow, c in ((1, dark), (0, (255, 206, 62))):
        draw.rectangle((29 - grow, 2 - grow, 34 + grow, 11 + grow), fill=c + (255,))
        draw.rectangle((29 - grow, 14 - grow, 34 + grow, 17 + grow), fill=c + (255,))
    draw.rectangle((29, 2, 30, 11), fill=(255, 238, 160, 255))
    return im


def dark():
    im = ground((26, 22, 30), (4, 3, 6))
    glow(im, lambda d: d.ellipse((8, 8, 56, 60), fill=255), (110, 12, 14), 8, 0.5)
    draw = ImageDraw.Draw(im)
    bone, low = (188, 170, 138), (128, 112, 90)
    for y in range(9, 58):
        half = 17 - max(0, (y - 40) // 4)
        for x in range(32 - half, 32 + half):
            c = low if (x * 7 + y * 13) % 11 == 0 or x < 32 - half + 3 else bone
            dim = 1 - 0.5 * max(0, abs(x - 32) - 8) / 10
            im.putpixel((x, y), tuple(int(v * dim) for v in c) + (255,))
    for x in (20, 35):
        draw.rectangle((x, 21, x + 9, 31), fill=(6, 3, 4, 255))
        draw.rectangle((x + 2, 32, x + 3, 38), fill=(20, 8, 8, 255))
        draw.rectangle((x + 6, 32, x + 6, 35), fill=(20, 8, 8, 255))
        draw.rectangle((x + 3, 24, x + 6, 27), fill=(255, 255, 255, 255))
    draw.rectangle((19, 41, 45, 53), fill=(10, 3, 4, 255))
    draw.rectangle((23, 46, 41, 50), fill=(118, 10, 14, 255))
    for i, x in enumerate(range(20, 44, 4)):
        draw.polygon([(x, 41), (x + 3, 41), (x + 1, 46 + i % 2)], fill=(226, 214, 186, 255))
        draw.polygon([(x + 2, 53), (x + 5, 53), (x + 3, 49 - i % 2)], fill=(206, 192, 162, 255))
    return im


def letter():
    """A gold letter on the last block over a hole."""
    im = ground((44, 72, 128), (8, 8, 20))
    draw = ImageDraw.Draw(im)
    rng = random.Random(4)
    # The hole: rings of earth and stone, darker and darker.
    for i, c in enumerate([(92, 156, 62), (116, 82, 56), (96, 68, 46), (92, 92, 98), (70, 70, 78), (46, 46, 54), (24, 24, 32), (8, 8, 14)]):
        draw.rectangle((3 + i * 2, 36 + i, 60 - i * 2, 60 - i), fill=c + (255,))
    # The block that holds, seen from its front.
    for y in range(37, 53):
        for x in range(20, 44):
            top = y < 42 or (y < 44 and rng.random() < 0.5)
            r, g, b = (104, 176, 70) if top else (134, 96, 66)
            dim = rng.choice((0.86, 1.0, 1.0, 1.12)) * (0.8 if x > 40 else 1)
            im.putpixel((x, y), tuple(min(255, int(v * dim)) for v in (r, g, b)) + (255,))
    draw.rectangle((19, 36, 44, 53), outline=(20, 14, 20, 255))
    strokes = [((25, 11), (29, 35)), ((25, 11), (38, 15)), ((25, 21), (38, 25)), ((34, 11), (38, 35))]
    glow(im, lambda d: [d.rectangle(a + b, fill=255) for a, b in strokes], (255, 196, 60), 4, 1.6)
    for grow, c in ((2, (40, 22, 10)), (1, (150, 84, 14)), (0, (255, 190, 46))):
        for (a, b), (x, y) in strokes:
            draw.rectangle((a - grow, b - grow, x + grow, y + grow), fill=c + (255,))
    for (a, b), (x, y) in strokes:
        draw.line((a, b, x, b), fill=(255, 238, 160, 255))
    for (a, b), (x, y) in strokes[:1] + strokes[3:]:
        draw.line((a, 12, a, y), fill=(255, 224, 120, 255))
    return im


save("loot_beams_glow/icon.png", loot_beams())
save("rarity_tooltips/icon.png", tooltips())
save("realistic_drops/icon.png", drops())
save("bushy_leaves/icon.png", leaves())
save("advancement_banners/icon.png", banners())
save("lucky_blocks/icon.png", lucky())
save("natural_disasters/icon.png", tornado())
save("grappling_hooks/icon.png", hook())
save("npcs_and_quests/icon.png", quests())
save("something_in_the_dark/icon.png", dark())
save("letter_drop/icon.png", letter())
