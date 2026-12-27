"""Draws every block and item texture of Papillon End Update from scratch, from palettes and simple shapes.

    python3 tools/textures.py            (after tools/convert.py, which clears assets/)

Everything is procedural and seeded by the texture's name, so running it twice gives the same files.
"""
import json, zlib
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw

from sprites import all_items, egg

OUT = Path(__file__).resolve().parent.parent / "assets/papillon_end/textures"


def rgb(h):
    return np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)], float)


def ramp(values, palette):
    """Maps 0..1 to the palette's colours, dark to light, without blending (pixel art)."""
    colours = np.array([rgb(c) for c in palette.split()])
    return colours[np.clip((values * len(colours)).astype(int), 0, len(colours) - 1)]


def seeded(name):
    return np.random.default_rng(zlib.crc32(name.encode()))


def noise(name, cells=(4, 4), size=(16, 16), grain=0.25):
    """Tileable value noise in 0..1; `cells` stretches it into streaks."""
    r = seeded(name)
    grid = r.random(cells)
    ys, xs = np.mgrid[0:size[0], 0:size[1]]
    fy, fx = ys * cells[0] / size[0], xs * cells[1] / size[1]
    y0, x0 = fy.astype(int), fx.astype(int)
    ty, tx = fy - y0, fx - x0
    ty, tx = ty * ty * (3 - 2 * ty), tx * tx * (3 - 2 * tx)
    g = lambda y, x: grid[y % cells[0], x % cells[1]]
    v = (g(y0, x0) * (1 - tx) + g(y0, x0 + 1) * tx) * (1 - ty) + (g(y0 + 1, x0) * (1 - tx) + g(y0 + 1, x0 + 1) * tx) * ty
    v = v * (1 - grain) + r.random(size) * grain
    return (v - v.min()) / (np.ptp(v) + 1e-9) * 0.999


def save(name, pixels, alpha=None, meta=None):
    path = OUT / f"{name}.png"
    path.parent.mkdir(parents=True, exist_ok=True)
    if isinstance(pixels, Image.Image):
        pixels.save(path)
    else:
        a = np.full(pixels.shape[:2], 255.0) if alpha is None else np.asarray(alpha, float)
        Image.fromarray(np.dstack([pixels, a]).clip(0, 255).astype("uint8"), "RGBA").save(path)
    if meta:
        Path(f"{path}.mcmeta").write_text(json.dumps(meta) + "\n")


CUTOUT = {"texture": {"mipmap_strategy": "strict_cutout"}}
LEAVES = {"texture": {"mipmap_strategy": "dark_cutout"}}

# Dark to light.
P = dict(
    amber="6b3408 a5560f d9831a f5b13a ffdc7a", amber_wood="5a2c0c 7a3f12 9b5718 b8701f d08a2e",
    amber_stone="5e3a14 7a4d1a 94612a ab7636", amber_moss="7d5410 a87a18 d0a22a edc850",
    aurorite="0f4a4c 17706c 27a093 52cdb6 a6f0dc", builder="120e26 1d1838 2b2450 3d356c 574c91",
    chorus="3c2247 553263 704784 8f63a3 b48bc6", chorus_plank="6f4f80 8a679b a682b5 c3a3cf dcc3e3",
    voidite="1a1658 2b2590 4438c4 6a5cee a89dff", dragon="4a0f45 7a1a70 ab2f9c d956c4 f59ae4",
    ember="1c0909 341010 4d1716 6b211c 8a3026", ash="2a211e 3a2f2b 4b3e38 5e5048",
    star_ice="1d3f8a 2c5cb3 4380d6 6fa9ee aed4ff", star_snow="b9cdf0 d3e2fa e8f1ff ffffff",
    moonstone="8793b0 a2aec8 bbc6db d3dcea e8eef6", dawnstone="a98f9b c3abb4 dac6cc ecdde0 f9f0f0",
    dawn_soil="593a4c 704a5f 875d72 9c7086", dawn_grass="2a8576 3ba58d 57c3a4 86dfc1",
    opal="a9a5bd c4c1d4 dddbe8 f1f0f7 ffffff", sun="a86a14 d3952a f0bd4c ffdf85 fff5c8",
    end="b3b57c c8ca8e d9dba0 e7e8b4", end_moss="3b1d55 56297a 7638a3 9b57c9 c08be2",
    void_rock="090c18 10152a 18203c 232d50", void_soil="07080f 0d101c 141829 1d2338",
    mushroom="0f5f74 158ba0 24b7c6 66e0e2", basalt="2f2848 41385f 544a78 6b6092 8478ab",
    plum="2b1531 41204a 582d63 703d7c", weathered="7b7b80 929296 a9a9ab bebebd",
    frosted="86a3a8 a0bcbf bad3d3 d3e7e5", sand="3a2f58 47396a 54467c 62538d",
    sandstone="4a3d6c 5d4f84 72639b 8a7bb3", obsidian="0d0716 170d26 23153a 322050",
    purpur="7d557d 946a94 a97ea9 bd95bd", bone="6d6488 958cb0 bdb5d2 e2dcf0 ffffff",
    brown="3b2410 5a391b 7a5128 97693a", grey="3a3a46 5a5a68 80808e a8a8b4 d5d5de")


def rock(name, pal, cells=(4, 4), grain=0.35, slant=0):
    v = noise(name, cells, grain=grain)
    if slant:
        v = np.array([np.roll(row, slant * y) for y, row in enumerate(v)])
    save(f"block/{name}", ramp(v, P[pal]))
    return v


def bricks(name, pal, rows=2, cracked=False):
    v = noise(name + "b", (4, 8), grain=0.4) * 0.45 + 0.35
    h = 16 // rows
    for y in range(16):
        for x in range(16):
            row = y // h
            offset = (x + (4 if row % 2 else 0)) % 8 if rows > 2 else (x + (8 if row % 2 else 3)) % 16
            if y % h == h - 1 or offset == 0:
                v[y, x] = 0.05
            elif y % h == 0 or offset == 1:
                v[y, x] = 0.95
    if cracked:
        r, x = seeded(name + "c"), 4
        for start in (3, 11):
            x = start
            for y in range(1 + start % 3, 14):
                x = (x + r.integers(-1, 2)) % 16
                v[y, x] = 0.0
    save(f"block/{name}", ramp(v, P[pal]))


def planks(pal, name, size=(16, 16), keep=False):
    v = noise(f"{name}p", (size[0] // 2, 2), size, 0.3) * 0.6 + 0.3
    v[3::4] = 0.02
    v[::4] = np.minimum(v[::4] + 0.2, 0.99)
    for row in range(size[0] // 4):
        x = (row * 7 + 3) % size[1]
        v[row * 4:row * 4 + 3, x] = 0.1
    out = ramp(v, P[pal])
    if keep:
        save(f"block/{name}", out)
    return out


def log(name, pal, top_pal=None):
    save(f"block/{name}", ramp(noise(name, (3, 8), grain=0.3), P[pal]))
    log_top(f"{name}_top", pal, top_pal or pal)


def log_top(name, rim, wood):
    ys, xs = np.mgrid[0:16, 0:16]
    d = np.maximum(abs(xs - 7.5), abs(ys - 7.5))
    v = np.where(d.astype(int) % 2 == 0, 0.75, 0.45) + noise(name, grain=0.8) * 0.15
    out = ramp(v, P[wood])
    out[d > 7] = ramp(noise(name + "r", (8, 8)), P[rim])[d > 7] * 0.85
    save(f"block/{name}", out)


def pillar_top(name, pal):
    ys, xs = np.mgrid[0:16, 0:16]
    d = np.maximum(abs(xs - 7.5), abs(ys - 7.5)).astype(int)
    save(f"block/{name}", ramp(np.choose(d % 4, [0.9, 0.55, 0.15, 0.55]) + noise(name) * 0.08, P[pal]))


def ore(name, base_pal, gem_pal, spots=7):
    out = ramp(noise(name + "base", grain=0.4), P[base_pal])
    r = seeded(name)
    gem = [rgb(c) for c in P[gem_pal].split()]
    for i in range(spots):
        y, x = (int(i * 16 / spots + r.integers(0, 2)) % 15, (i * 6 + r.integers(0, 4)) % 15)
        out[y, x], out[y, x + 1], out[y + 1, x], out[y + 1, x + 1] = gem[4], gem[2], gem[2], gem[1]
        out[min(y + 2, 15), x + 1] = out[min(y + 2, 15), x + 1] * 0.6
    save(f"block/{name}", out)


def metal(name, pal):
    v = noise(name, (3, 3), grain=0.15) * 0.3 + 0.45
    v += np.add.outer(-np.arange(16), -np.arange(16)) * 0.008
    v[0], v[:, 0], v[15], v[:, 15] = 0.7, 0.7, 0.05, 0.05
    v[1, 1:15], v[1:15, 1], v[14, 1:15], v[1:15, 14] = 0.99, 0.99, 0.3, 0.3
    save(f"block/{name}", ramp(v, P[pal]))


def grass_side(name, soil, moss):
    out = ramp(noise(name + "s", grain=0.4), P[soil])
    top = ramp(noise(name + "t", grain=0.7), P[moss])
    r = seeded(name)
    for x in range(16):
        d = r.integers(2, 6)
        out[:d, x] = top[:d, x]
        out[d, x] = out[d, x] * 0.7
    save(f"block/{name}", out)


def scatter(name, pal, holes=0.0, meta=None, cells=(5, 5), extra=None):
    """Leaves and blooms: clumps lit from above."""
    r, v = seeded(name), np.zeros((16, 16))
    for i in range(26):
        cy, cx, big = r.integers(0, 16), r.integers(0, 16), r.integers(2, 4)
        for dy in range(-big, big + 1):
            for dx in range(-big, big + 1):
                if dx * dx + dy * dy <= big * big:
                    v[(cy + dy) % 16, (cx + dx) % 16] = 0.55 - (dy + dx) * 0.11 + r.random() * 0.08
    out = ramp(v, P[pal])
    if extra:
        spots = r.random((16, 16)) < 0.16
        out[spots] = rgb(extra)
    alpha = None
    if holes:
        alpha = np.where(noise(name + "h", (8, 8), grain=0.4) < holes, 0, 255)
    save(f"block/{name}", out, alpha, meta)


def blades(name, pal, count=13, low=5, high=14, curl=2.0, meta=None, tips=None, size=16):
    out, alpha, r = np.zeros((16, 16, 3)), np.zeros((16, 16)), seeded(name)
    c = [rgb(x) for x in P[pal].split()]
    for i in range(count):
        x0, h, bend = 1 + i * 14 / count, r.integers(low, high + 1), (r.random() - 0.5) * 2 * curl
        for k in range(h):
            x = int(np.clip(round(x0 + bend * (k / high) ** 2 * 2), 0, 15))
            out[15 - k, x] = c[min(len(c) - 1, int(k / h * len(c)))]
            alpha[15 - k, x] = 255
        if tips:
            out[16 - h, x] = rgb(tips)
    save(f"block/{name}", out, alpha, meta)


# ---- shapes with a light from the top left and a dark outline; used by items and cross plants ----

def shaded(mask, pal, name="", flat=False):
    c = [rgb(x) for x in P[pal].split()]
    m = np.pad(mask, 1)
    v = np.full(mask.shape, 0.55) + (noise(name or pal, grain=0.5) - 0.5) * (0 if flat else 0.3)
    up, left = m[:-2, 1:-1], m[1:-1, :-2]
    down, right = m[2:, 1:-1], m[1:-1, 2:]
    v = np.where(~down | ~right, 0.05, v)
    v = np.where((~up | ~left) & down & right, 0.95, v)
    return np.array(c)[np.clip((v * len(c)).astype(int), 0, len(c) - 1)]


class Sprite:
    def __init__(self, name):
        self.name, self.px, self.a = name, np.zeros((16, 16, 3)), np.zeros((16, 16), bool)

    def _mask(self, draw):
        # Four times supersampled, then a pixel is on when half of it is covered.
        im = Image.new("L", (64, 64))
        draw(ImageDraw.Draw(im))
        return np.asarray(im, float).reshape(16, 4, 16, 4).mean((1, 3)) > 127

    def add(self, mask, pal):
        self.px[mask] = shaded(mask, pal, self.name + str(self.a.sum()))[mask]
        self.a |= mask
        return self

    def poly(self, pal, *pts):
        return self.add(self._mask(lambda d: d.polygon([(x * 4, y * 4) for x, y in pts], fill=255)), pal)

    def oval(self, pal, x0, y0, x1, y1):
        return self.add(self._mask(lambda d: d.ellipse([x0 * 4, y0 * 4, x1 * 4 - 1, y1 * 4 - 1], fill=255)), pal)

    def line(self, pal, x0, y0, x1, y1, w=2):
        return self.add(self._mask(lambda d: d.line([x0 * 4, y0 * 4, x1 * 4, y1 * 4], fill=255, width=int(w * 4))), pal)

    def cut(self, x0, y0, x1, y1):
        self.a &= ~self._mask(lambda d: d.ellipse([x0 * 4, y0 * 4, x1 * 4 - 1, y1 * 4 - 1], fill=255))
        return self

    def dots(self, colour, *pts):
        for x, y in pts:
            self.px[y, x], self.a[y, x] = rgb(colour), True
        return self

    def save(self, folder="item", meta=None):
        # A one pixel dark rim inside the silhouette's lower right already comes from `shaded`.
        save(f"{folder}/{self.name}", self.px, self.a * 255.0, meta)


def cluster(name, height, spread):
    s = Sprite(name)
    for dx, h in ((-spread, 0.6), (spread, 0.65), (-spread / 2, 0.8), (0, 1.0)):
        x, top = 8 + dx, 16 - height * h
        s.poly("aurorite", (x - 1.8, 16), (x - 1.6, top + 2), (x + dx * 0.2, top), (x + 1.8, top + 2), (x + 1.8, 16))
    s.dots("ffc6ee", (8, int(17 - height)), (int(8 - spread / 2), int(17 - height * 0.8)))
    s.save("block", CUTOUT)


def blocks():
    metal("amber_block", "amber"); metal("aurorite_block", "aurorite"); metal("voidite_block", "voidite")
    metal("dragon_scale_block", "dragon"); metal("solarite_block", "sun")
    for name, pal in dict(amber_stone="amber_stone", dawnstone="dawnstone", ember_stone="ember", moonstone="moonstone",
                          plum_stone="plum", void_slate="void_rock", smooth_violet_basalt="basalt", sunstone="sun",
                          star_ice="star_ice", weathered_end_stone="weathered", frosted_end_stone="frosted").items():
        rock(name, pal, slant=1 if name in ("star_ice", "moonstone", "plum_stone") else 0)
    for name, pal in dict(dawn_soil="dawn_soil", ember_ash="ash", end_sand="sand", void_soil="void_soil",
                          star_snow="star_snow", dawn_grass_top="dawn_grass", end_moss_top="end_moss",
                          amber_moss_top="amber_moss", veiled_obsidian="obsidian",
                          polished_veiled_obsidian="obsidian", void_mushroom_block="mushroom").items():
        rock(name, pal, (8, 8), 0.6)
    grass_side("dawn_grass_side", "dawn_soil", "dawn_grass"); grass_side("end_moss_side", "end", "end_moss")
    grass_side("amber_moss_side", "amber_stone", "amber_moss")
    for name, pal in dict(aurorite_bricks="aurorite", builder_bricks="builder", dawnstone_bricks="dawnstone",
                          ember_bricks="ember", moonstone_bricks="moonstone").items():
        bricks(name, pal)
    bricks("cracked_builder_bricks", "builder", cracked=True); bricks("cracked_end_stone_bricks", "end", cracked=True)
    bricks("cracked_purpur_block", "purpur", cracked=True)
    for name, pal in dict(chiseled_end_stone_bricks="end", chiseled_purpur="purpur", polished_violet_basalt_top="basalt").items():
        pillar_top(name, pal)
    metal("polished_end_stone", "end")
    log("amber_log", "amber_wood"); log("opal_log", "opal")
    log_top("charred_log_top", "ember", "ash"); log_top("stripped_chorus_log_top", "chorus_plank", "chorus_plank")
    save("block/stripped_chorus_log", ramp(noise("stripped", (2, 8), grain=0.2), P["chorus_plank"]))
    # Charred bark still glows between its plates.
    v = noise("charred", (3, 8), grain=0.2); out = ramp(v, P["ash"]) * 0.75
    out[v < 0.17] = rgb("e2561b"); out[v < 0.07] = rgb("ffb347"); save("block/charred_log", out)
    # The living log pulses: five frames of a vein brightening and fading.
    bark, frames = noise("chorus_log", (3, 8), grain=0.3), []
    for glow in (0.0, 0.35, 0.8, 1.0, 0.5):
        f = ramp(bark, P["chorus"]); vein = bark < 0.18
        f[vein] = f[vein] * (1 - glow) + rgb("e58cff") * glow; frames.append(f)
    save("block/chorus_log", np.vstack(frames), meta={"animation": {"interpolate": True, "frametime": 10}})
    log_top("chorus_log_top", "chorus", "chorus_plank")
    save("block/violet_basalt_side", ramp(noise("vb", (2, 8), grain=0.3), P["basalt"]))
    save("block/polished_violet_basalt_side", ramp(np.tile(noise("pvb", (2, 4), grain=0.1)[:1], (16, 1)) * 0.9 + noise("x") * 0.09, P["basalt"]))
    pillar_top("violet_basalt_top", "basalt")
    save("block/void_mushroom_stem", ramp(noise("stem", (2, 8), grain=0.3), P["bone"]))
    for w, pal in (("amber_planks", "amber_wood"), ("opal_planks", "opal"), ("chorus_planks", "chorus_plank")):
        planks(pal, w, keep=True)
    ore("aurorite_ore", "end", "aurorite"); ore("ender_shard_ore", "end", "mushroom5")
    ore("solarite_ore", "dawnstone", "sun"); ore("voidite_ore", "obsidian", "voidite")
    # Sandstone: layers on the side, smooth top, rough bottom.
    v = noise("ss", (8, 2), grain=0.2) * 0.6 + 0.2; v[:3] = 0.9; v[3] = 0.1; v[12:] -= 0.15
    save("block/end_sandstone", ramp(v, P["sandstone"])); rock("end_sandstone_top", "sandstone", grain=0.2)
    rock("end_sandstone_bottom", "sandstone", (8, 8), 0.5)
    for name, pal in dict(chorus_bloom="bloom", azure_chorus_bloom="star_ice", crimson_chorus_bloom="crimson",
                          golden_chorus_bloom="sun", white_chorus_bloom="bone").items():
        scatter(name, pal)
    scatter("amber_leaves", "amber", 0.32, LEAVES); scatter("opal_leaves", "pink", 0.32, LEAVES, extra="8fe6d6")
    blades("chorus_grass", "end_moss"); blades("dawn_tallgrass", "dawn_grass", tips="ffd9ef")
    blades("cinder_grass", "cinder", 9, 6, 13, 3.0, tips="ffd27a")
    blades("shadow_reed", "basalt", 6, 13, 16, 0.4, tips="b9a5ff")
    s = Sprite("frost_fern")
    s.line("star_snow", 8, 16, 8, 1, 1.4)
    for y in (4, 7, 10, 13):
        reach = 2 + (y - 2) * 0.4
        s.line("ice", 8, y, 8 - reach, y - 2.5, 1.6); s.line("ice", 8, y, 8 + reach, y - 2.5, 1.6)
    s.save("block")
    s = Sprite("dawn_flower").line("dawn_grass", 8, 16, 8, 7, 1.2)
    for x, y in ((5, 5), (11, 5), (8, 2.5), (6, 8), (10, 8)):
        s.oval("pink", x - 2, y - 2, x + 2, y + 2)
    s.oval("sun", 6.5, 4, 9.5, 7).save("block", CUTOUT)
    s = Sprite("amber_bloom")
    for x in (2, 5, 11, 14):
        s.line("amber", 8, 15.5, x, 6 if x in (5, 11) else 10, 2)
    s.poly("sun", (6.5, 15), (8, 2), (9.5, 15)).save("block", CUTOUT)
    Sprite("void_mushroom").poly("bone", (7, 16), (7, 9), (9, 9), (9, 16)).add(
        Sprite("x")._mask(lambda d: d.pieslice([12, 16, 51, 60], 180, 360, fill=255)), "mushroom").dots("d6ffff", (6, 6), (9, 7)).save("block", CUTOUT)
    cluster("aurorite_cluster", 14, 4); cluster("large_aurorite_bud", 10, 4)
    cluster("medium_aurorite_bud", 7, 3); cluster("small_aurorite_bud", 5, 2.5)
    # Glass: a thin frame and two glints.
    out, a = ramp(noise("glass"), P["aurorite"]), np.zeros((16, 16)); a[[0, 15]] = 255; a[:, [0, 15]] = 255
    for i in range(4):
        out[5 - i, 2 + i] = rgb("ffd3f1"); a[5 - i, 2 + i] = 255
    for i in range(3):
        out[13 - i, 11 + i] = rgb("ffd3f1"); a[13 - i, 11 + i] = 255
    save("block/aurorite_glass", out, a, {"texture": {"mipmap_strategy": "mean"}})
    ys, xs = np.mgrid[0:16, 0:16]; diamond = abs(xs - 7.5) + abs(ys - 7.5); square = np.maximum(abs(xs - 7.5), abs(ys - 7.5))
    save("block/aurorite_lamp", ramp(np.where(square > 7, 0.05, np.where(diamond < 5, 0.99, np.where(diamond < 7, 0.65, 0.3))), P["aurorite"]))
    frames = []
    for k in (0.0, 0.5, 1.0, 0.7, 0.3):
        f = ramp(np.clip(1.05 - square / 9 + noise("lantern") * 0.12, 0, 0.99), "7a3f8f a963bd d596e4 f3cdfa ffffff")
        f[square < 6] = f[square < 6] * (0.86 + 0.14 * k); frames.append(f)
    save("block/purpur_lantern", np.vstack(frames), meta={"animation": {"frametime": 5}})
    v, frames = noise("magma", (5, 5), grain=0.15), []
    for shift in (0, 0.05, 0.1):
        f = ramp(v, P["ember"]); crack = abs(v - 0.5) < 0.07 + shift / 2
        f[crack] = rgb("e4531a"); f[abs(v - 0.5) < 0.03 + shift / 2] = rgb("ffc04d"); frames.append(f)
    save("block/smoldering_stone", np.vstack(frames), meta={"animation": {"frametime": 8, "interpolate": True}})
    save("block/frozen_star", ramp(np.clip(1.15 - square / 10 + noise("star") * 0.1, 0, 0.99), "4c8be0 7fb5f5 b9dcff e6f5ff ffffff"))
    v = noise("goo", (3, 6), grain=0.2); out = ramp(v, "05030b 0a0616 130b26 1f1240"); out[v > 0.93] = rgb("8f5cff")
    save("block/void_goo", out)
    # The portal: a wave that turns through sixteen frames and comes back to its start.
    frames = []
    for k in range(16):
        t = k / 16 * 2 * np.pi
        w = np.sin(xs * np.pi / 8 + t) + np.sin(ys * np.pi / 8 - t) + np.sin((xs + ys) * np.pi / 8 + 2 * t)
        frames.append(ramp((w + 3) / 6.01, "2f9d95 52bfb0 86dfcb c3f4e2 ffe3f4"))
    save("block/dawn_portal", np.vstack(frames), np.full((256, 16), 190), {"animation": {"frametime": 2, "interpolate": True}})
    # Builders' stones carry teal runes.
    def runes(name, base, marks, colour="6be8f0"):
        out = ramp(base, P["builder"])
        for x, y in marks:
            out[y, x] = rgb(colour)
        save(f"block/{name}", out)
    frame = np.where(square > 7, 0.1, np.where(square > 6, 0.9, 0.45)) + noise("rune") * 0.08
    runes("chiseled_builder_bricks", frame, [(4, 5), (4, 6), (5, 6), (11, 5), (11, 6), (10, 6), (7, 9), (8, 9), (6, 11), (7, 12), (8, 12), (9, 11), (7, 3), (8, 3)])
    runes("builder_altar_top", np.where(square < 4, 0.02, frame), [(x, y) for x in range(16) for y in range(16) if 4 <= max(abs(x - 7.5), abs(y - 7.5)) < 5])
    runes("builder_altar_side", np.where(ys < 4, 0.85, np.where(ys == 4, 0.05, frame)), [(x, 9 + (x // 2) % 3) for x in range(2, 14)] + [(x, 14) for x in range(16)])
    doors()


P.update(bloom="8a4fa3 b06fcb d096e6 ebc0f8 fce6ff", crimson="6f1024 a01c37 cf3450 ee6a7c ffb3ba",
         pink="b04f8c d678b0 f0a3cf ffcbe6 ffe9f5", cinder="4a0d08 86200e c7431a f0782a",
         mushroom5="0a3a38 126353 1f9478 48c9a0 a5f2d2", queen="3d1050 6b2380 9a48ab c98a3c f0c56a",
         ice="2f63c0 4f8ce6 7db4f8 b4dbff ffffff", dark="05040c 0c0a1a 15122b 221d42 3a3368")


def doors():
    wood = planks("chorus_plank", "door", (32, 16)).copy()
    edge = [rgb(c) for c in P["chorus"].split()]
    wood[:, [0, 15]] = edge[1]; wood[[0, 15, 16, 31]] = edge[1]; wood[:, [1]] = edge[4]
    wood[4:11, 4:12] = edge[1]; wood[5:10, 5:11] = rgb("5fd9c4"); wood[5:10, 8] = edge[1]
    wood[18:21, 12:14] = rgb("ffd98a")
    save("block/chorus_door_top", wood[:16]); save("block/chorus_door_bottom", wood[16:])
    trap = planks("chorus_plank", "trap").copy(); a = np.full((16, 16), 255)
    trap[[0, 15]] = edge[1]; trap[:, [0, 15]] = edge[1]
    for y in (4, 10):
        a[y:y + 2, 4:12] = 0; trap[y - 1, 3:13] = edge[1]; trap[y + 2, 3:13] = edge[1]
    save("block/chorus_trapdoor", trap, a)
    shelf = planks("chorus_plank", "shelf", (32, 32)).copy(); shelf[[0, 7, 8, 15, 16, 31]] = edge[1]; shelf[:, [0, 15, 16, 31]] = edge[2]
    save("block/chorus_shelf", shelf)
    a = np.full((32, 32), 255); a[14:16] = 0; a[30:32, :28] = 0; a[:30, 26:28] = 0; a[[0, 1, 28, 29], 24:28] = 0; a[30:32, 30:] = 0
    save("block/chorus_sign", planks("chorus_plank", "sign", (32, 32)), a)
    a = np.zeros((32, 32)); a[:6, :16] = 255; a[4:6, :23] = 255; a[7:13, :16] = 255; a[7:9, :20] = 255
    a[14:16, 2:16] = 255; a[16:26] = 255; a[26:28, 2:16] = 255
    board = planks("chorus_plank", "hanging", (32, 32)).copy()
    for y in range(13):
        for x in range(16, 32):
            if y != 6 and (x + y) % 3 and (x - 16) % 6 < 3:   # chain links
                a[y, x], board[y, x] = 255, edge[1 + (x + y) % 2 * 2]
    save("block/chorus_hanging_sign", board, a)
    gui = planks("chorus_plank", "gui", (26, 24)).copy(); a = np.full((26, 24), 255); a[12:, :11] = 0; a[12:, 13:] = 0
    save("gui/signs/chorus", gui, a)
    save("gui/hanging_signs/chorus", planks("chorus_plank", "guih"))


EGGS = dict(amber_golem=("amber", "8a4a10"), aurochs=("bone", "5b4b86"), aurora_dragon=("aurorite", "ffc6ee"),
            builder_sentinel=("builder", "6be8f0"), builder_specter=("basalt", "e2dcf0"), cinder_wraith=("cinder", "ffd27a"),
            crystal_enderman=("aurorite", "16122b"), dawn_jelly=("pink", "ffffff"), dawn_sprite=("dawn_grass", "ffcbe6"),
            errant=("star_ice", "1a1440"), errant_smith=("crimson", "ffc04d"), errant_gardener=("dawn_grass", "ffcbe6"),
            builder_colossus=("builder", "ffdf85"), frost_stalker=("ice", "1d3f8a"), obsidian_beetle=("obsidian", "8f5cff"),
            obsidian_dragon=("obsidian", "ff9a3d"), shulker_queen=("queen", "f0c56a"), void_creeper=("basalt", "0a0616"),
            void_dragon=("voidite", "0c0a1a"), void_guardian=("dark", "a5f2ff"), void_ray=("voidite", "6be8f0"),
            void_worm=("dark", "a89dff"))


def items():
    for sprite in all_items():
        save(f"item/{sprite.name}", sprite.image())
    for name, (pal, spot) in EGGS.items():
        save(f"item/{name}_spawn_egg", egg(name, [rgb(c) for c in P[pal].split()], rgb(spot)))


def armor():
    """Worn layers: panels with a lit edge, over the parts of the standard humanoid layout."""
    def panel(img, x, y, w, h, pal, name):
        v = noise(name, (3, 3), (h, w), 0.2) * 0.35 + 0.4
        v[0] = 0.95; v[-1] = 0.05; v[:, 0] = np.maximum(v[:, 0], 0.7)
        img[y:y + h, x:x + w] = np.dstack([ramp(v, P[pal]), np.full((h, w), 255)])
    def box(img, u, v, w, h, d, pal, name, skirt=0, cap=True):
        if cap:
            panel(img, u + d, v, w, d, pal, name + "t")
        for i, (x, ww) in enumerate(((u, d), (u + d, w), (u + d + w, d), (u + 2 * d + w, w))):
            panel(img, x, v + d + skirt, ww, h - skirt, pal, name + str(i))
    for name, pal in (("voidite", "voidite"), ("dragon_scale", "dragon")):
        img = np.zeros((32, 64, 4))
        box(img, 0, 0, 8, 6, 8, pal, name + "h"); img[10:14, 10:14] = 0       # helmet with an open face
        box(img, 16, 16, 8, 12, 4, pal, name + "b")
        box(img, 40, 16, 4, 6, 4, pal, name + "a")
        box(img, 0, 16, 4, 12, 4, pal, name + "l", 7, False)
        save(f"entity/equipment/humanoid/{name}", Image.fromarray(img.astype("uint8"), "RGBA"))
        img = np.zeros((32, 64, 4))
        box(img, 16, 16, 8, 12, 4, pal, name + "w", 7, False)
        box(img, 0, 16, 4, 9, 4, pal, name + "g")
        save(f"entity/equipment/humanoid_leggings/{name}", Image.fromarray(img.astype("uint8"), "RGBA"))
        # shortcut: the baby layout is a plain metal sheet, draw it properly if babies ever wear this armour.
        save(f"entity/equipment/humanoid_baby/{name}", ramp(noise(name, (8, 8), (64, 64)) * 0.5 + 0.3, P[pal]))


if __name__ == "__main__":
    blocks(); items(); armor()
    print(len(list(OUT.rglob("*.png"))), "textures")
