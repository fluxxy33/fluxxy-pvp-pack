#!/usr/bin/env python3
"""Draws Letter Drop's icon, voxel by voxel: python3 tools/draw_letter_icon.py"""

import math
import pathlib
import random

from PIL import Image, ImageChops, ImageDraw, ImageFilter


def icon(size=512):
    K = 2
    W = size * K
    rng = random.Random(7)
    im = Image.new("RGBA", (W, W))
    px = im.load()
    top, mid, low = (74, 170, 236), (58, 60, 150), (12, 8, 28)
    bg = Image.new("RGB", (1, 64))
    for y in range(64):
        t = y / 63
        a, b, u = (top, mid, t / 0.55) if t < 0.55 else (mid, low, (t - 0.55) / 0.45)
        bg.putpixel((0, y), tuple(int(p + (q - p) * u) for p, q in zip(a, b)))
    im.paste(bg.resize((W, W), Image.BICUBIC))

    def light(shape, color, blur, a):
        m = Image.new("L", (W, W), 0)
        shape(ImageDraw.Draw(m))
        m = m.filter(ImageFilter.GaussianBlur(blur * K)).point(lambda v: int(v * a))
        l = Image.new("RGBA", (W, W), color + (0,))
        l.putalpha(m)
        im.alpha_composite(l)

    cx = W / 2
    light(lambda d: d.ellipse((cx - 150 * K, 20 * K, cx + 150 * K, 320 * K), fill=255), (255, 214, 110), 46, 0.62)
    C, Sn = math.cos(math.pi / 6), 0.5

    def scene(vox, u, ox, oy, dim=1.0):
        """vox: {(x,y,z):(top,side)}; x to the right front, z to the left front, y up."""
        dr = ImageDraw.Draw(im)
        P = lambda x, y, z: (ox + (x - z) * C * u, oy + (x + z) * Sn * u - y * u)
        for x, y, z in sorted(vox, key=lambda v: (v[0] + v[2] + v[1], v[1])):
            t, sd = vox[x, y, z]
            f = lambda c, k: tuple(min(255, int(v * k * dim)) for v in c) + (255,)
            if (x, y + 1, z) not in vox:
                dr.polygon(
                    [P(x, y + 1, z), P(x + 1, y + 1, z), P(x + 1, y + 1, z + 1), P(x, y + 1, z + 1)],
                    fill=f(t, 1.12),
                    outline=f(t, 1.12),
                )
            if (x, y, z + 1) not in vox:
                dr.polygon(
                    [P(x, y, z + 1), P(x + 1, y, z + 1), P(x + 1, y + 1, z + 1), P(x, y + 1, z + 1)],
                    fill=f(sd, 0.92),
                    outline=f(sd, 0.92),
                )
            if (x + 1, y, z) not in vox:
                dr.polygon(
                    [P(x + 1, y, z), P(x + 1, y, z + 1), P(x + 1, y + 1, z + 1), P(x + 1, y + 1, z)],
                    fill=f(sd, 0.66),
                    outline=f(sd, 0.66),
                )

    def var(c, k=0.14):
        m = 1 + rng.uniform(-k, k)
        return tuple(min(255, int(v * m)) for v in c)

    def block(n, kind):
        o = {}
        for x in range(n):
            for y in range(n):
                for z in range(n):
                    if max(x, z) < n - 1 and y < n - 1:
                        continue
                    if kind == "grass":
                        edge = n - 2 - (rng.random() < 0.5)
                        side = var((104, 186, 62)) if y >= edge else var((138, 96, 62), 0.2)
                        o[x, y, z] = (var((112, 204, 66)), side)
                    elif kind == "dirt":
                        c = var((138, 96, 62), 0.2)
                        o[x, y, z] = (c, c)
                    else:
                        c = var((132, 132, 142), 0.12)
                        o[x, y, z] = (c, c)
        return o

    # Blocks that fall, small and dark below.
    for kind, n, u, x, y, dim in (
        ("stone", 6, 5, 96, 436, 0.42),
        ("dirt", 6, 5, 420, 452, 0.4),
        ("stone", 6, 4, 256, 486, 0.3),
        ("grass", 7, 7, 78, 330, 0.78),
        ("dirt", 7, 6.5, 440, 352, 0.72),
    ):
        scene(block(n, kind), u * K, x * K, (y - n * u / 2) * K, dim)
    # The one that holds.
    n = 10
    u = 14 * K
    scene(block(n, "grass"), u, cx, W * 0.60)
    # Its letter, thick and gold, standing on it.
    rows = ["011110", "111111", "110011", "110011", "111111", "111111", "110011", "110011", "110011"]
    v = {}
    L = len(rows)
    for r, row in enumerate(rows):
        for i, c in enumerate(row):
            if c == "1":
                for z in range(2):
                    y = L - 1 - r
                    g = 1 - 0.35 * (r / L)
                    face = (255, int(214 * g + 20), int(74 * g))
                    v[i, y, z] = ((255, 244, 170), face)
    lu = 19 * K
    # centre of the block's top is (cx, oy): the letter's foot is centred there
    ox = cx - (3 - 1) * C * lu
    oy = W * 0.60 + n * Sn * u * 1.0 - n * u + (n * Sn * u) - (3 + 1) * Sn * lu - 0
    oy = (W * 0.60 + n * Sn * u - n * u) - (3 + 1) * Sn * lu
    light(
        lambda d: d.ellipse(
            (
                cx - 90 * K,
                (W * 0.60 + n * Sn * u - n * u) - 34 * K,
                cx + 90 * K,
                (W * 0.60 + n * Sn * u - n * u) + 34 * K,
            ),
            fill=255,
        ),
        (255, 210, 80),
        12,
        0.8,
    )
    # a dark rim so that it reads when small
    before = im.copy()
    scene(v, lu, ox, oy)
    diff = ImageChops.difference(before.convert("RGB"), im.convert("RGB")).convert("L").point(lambda q: 255 if q else 0)
    rim = diff.filter(ImageFilter.MaxFilter(4 * K + 1))
    front = im.copy()
    im.paste((70, 34, 6, 255), (0, 0), rim)
    im.paste(front, (0, 0), diff)
    # sparks
    dr = ImageDraw.Draw(im)
    for x, y, s in ((110, 120, 9), (400, 96, 11), (424, 214, 7), (92, 226, 7), (150, 60, 6), (360, 44, 6)):
        dr.rectangle((x * K, y * K, (x + s) * K, (y + s) * K), fill=(255, 236, 150, 255))
    mask = Image.new("L", (W, W), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, W - 1, W - 1), 70 * K, fill=255)
    im.putalpha(mask)
    return im.resize((size, size), Image.LANCZOS)


if __name__ == "__main__":
    icon().save(pathlib.Path(__file__).parent.parent / "letter_drop/icon.png")
