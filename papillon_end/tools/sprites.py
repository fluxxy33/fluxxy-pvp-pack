"""The item sprites, drawn from scratch: facets and hand placed pixels in six tones a material, lit from the top left."""
import math, zlib
import numpy as np
from PIL import Image, ImageDraw

# Outline, then dark to light; the hue drifts with the light.
RAMPS = dict(
    voidite="0c0930 231a73 3d2fc0 6552ee 9a8dff ddd8ff", dragon="2b0530 5b1066 9b2394 d946b4 ff86cb ffd3ec",
    aurorite="042b33 0b5a5e 139183 32cba4 8cf3c8 e6ffee", ender="041f24 0b4d47 14806a 27b88a 73e8b0 d8ffe6",
    ember="2a0510 6d0f1c b8262a ee5633 ffa04a ffe9a0", sun="4a2206 96500f d98a1c fbbf3c ffe27c fffbd6",
    amber="3d1503 853a08 c9690f f39a26 ffca5c fff0b0", ice="0d1c52 1f449c 3a7edb 6fb4ff b2defa f4fdff",
    dark="05040d 131022 231d3d 3a3160 5c4f8c 9486c9", stone="120f1f 2a2540 453d63 665c89 8f84b0 c7bedd",
    wood="1f0f0a 482616 6f4023 96602f bd8545 e0b272", gold="3f1d05 8a4b0e c98522 f0b93d ffe07a fffad0",
    bone="2f2740 6a5d80 a094b2 cdc3d6 ece6ee ffffff", queen="2a0a3c 58207a 8c3cae bc62d6 e29af0 fbdcff",
    pink="3d0f3f 7e2f7c b95cb0 e78fd4 ffbdec ffeafb", chorus="26142f 553263 80548f a87ab5 cda5d6 f0d8f4",
    cyan="06323f 0c6f80 18a9ba 4fdde6 a4f8f6 ffffff", grey="14141c 34343f 5a5a68 86869a b4b4c6 e8e8f2",
    leaf="06251d 0f5140 1f8763 45bd80 8ce8a6 d9ffd6", plum="1f0826 45164f 6f2a78 9b469f c56dc4 f0a9e6")
RAMPS = {k: np.array([[int(c[i:i + 2], 16) for i in (0, 2, 4)] for c in v.split()], float) for k, v in RAMPS.items()}


class Art:
    def __init__(self, name):
        self.name, self.px, self.a, self.edge = name, np.zeros((16, 16, 3)), np.zeros((16, 16), bool), np.zeros((16, 16, 3))

    def put(self, mask, pal, tone):
        ramp, tone = RAMPS[pal], np.broadcast_to(tone, (16, 16))
        self.px[mask], self.edge[mask] = ramp[np.clip(tone, 0, 5)][mask], ramp[0]
        self.a |= mask
        return self

    def mask(self, draw):
        im = Image.new("L", (128, 128))
        draw(ImageDraw.Draw(im))
        return np.asarray(im, float).reshape(16, 8, 16, 8).mean((1, 3)) > 120

    def poly(self, pal, tone, *pts):
        return self.put(self.mask(lambda d: d.polygon([(x * 8, y * 8) for x, y in pts], fill=255)), pal, tone)

    def orb(self, pal, cx, cy, r, low=1, high=5):
        ys, xs = np.mgrid[0:16, 0:16] + 0.5
        dx, dy = (xs - cx) / r, (ys - cy) / r
        d = dx * dx + dy * dy
        light = (-0.55 * dx - 0.6 * dy + 0.58 * np.sqrt(np.clip(1 - d, 0, 1)))
        return self.put(d <= 1, pal, np.round(low + (high - low) * np.clip(light * 0.62 + 0.4, 0, 1)).astype(int))

    def dots(self, pal, tone, *pts):
        for x, y in pts:
            m = np.zeros((16, 16), bool)
            m[y, x] = True
            self.put(m, pal, tone)
        return self

    def rows(self, y, text, mirror=False, **pals):
        """Pixels as letters: `V3` in `pals` maps a letter to a material and tone. A mirrored half is a tone darker."""
        for row in text.split():
            for x, c in enumerate(row):
                if c != ".":
                    pal, tone = pals[c][:-1], int(pals[c][-1])
                    self.dots(pal, tone, (x, y))
                    if mirror:
                        self.dots(pal, max(tone - 1, 1), (15 - x, y))
            y += 1
        return self

    def handle(self, x0, y0, x1, pal="wood"):
        """A stick two pixels wide up the diagonal, lit on its left."""
        for i in range(x1 - x0 + 1):
            self.dots(pal, 4 if i % 3 else 3, (x0 + i, y0 - i)).dots(pal, 2, (x0 + i + 1, y0 - i))
        return self

    def cut(self, *pts):
        for x, y in pts:
            self.a[y, x] = False
        return self

    def rim(self):
        """A dark line of the neighbour's own colour around everything."""
        a, px = self.a.copy(), self.px.copy()
        for y in range(16):
            for x in range(16):
                if not a[y, x]:
                    for dx, dy in ((-1, 0), (0, -1), (1, 0), (0, 1)):
                        if 0 <= x + dx < 16 and 0 <= y + dy < 16 and a[y + dy, x + dx]:
                            px[y, x], self.a[y, x] = self.edge[y + dy, x + dx], True
                            break
        self.px = px
        return self

    def image(self):
        return Image.fromarray(np.dstack([self.px, self.a * 255.0]).astype("uint8"), "RGBA")


def gear(n, p, trim, gem):
    """The nine pieces of a material. The dragon's have spikes and horns."""
    A, spiky, out = lambda k: Art(f"{n}_{k}"), n == "dragon_scale", []
    s = A("sword").handle(1, 14, 3, "dark" if spiky else "wood")
    s.poly(p, 3, (5, 9), (12, 2), (14.6, 1.4), (14, 4), (7, 11))
    for i in range(8):
        s.dots(p, 5 if i > 4 else 4, (5 + i, 8 - i) if i else (6, 8)).dots(p, 2, (7 + i, 10 - i) if i < 7 else (13, 4))
    s.dots(gem, 4, (7, 8), (9, 6), (11, 4)).dots(p, 5, (14, 1), (13, 1))
    if spiky:
        s.dots(p, 4, (6, 6), (9, 3)).dots(p, 2, (10, 9), (13, 6))
    s.dots(trim, 4, (2, 8), (3, 8), (4, 9), (5, 10)).dots(trim, 3, (3, 9), (5, 11), (6, 11)).dots(trim, 2, (4, 10), (6, 12), (7, 12), (7, 13)).dots(gem, 4, (5, 10))
    s.dots(trim, 3, (1, 14))
    out.append(s)
    s = A("pickaxe").handle(2, 13, 9)
    s.rows(1, """
        ....55444.......
        ...54433333.....
        .......222333...
        ..........2333..
        ...........2333.
        ............233.
        ............2332
        .............232
        .............232
        .............22.
        .............2..""", **{str(i): f"{p}{i}" for i in range(6)}).dots(trim, 4, (10, 4), (11, 4)).dots(trim, 2, (11, 5), (10, 5)).dots(gem, 4, (10, 4))
    if spiky:
        s.dots(p, 5, (8, 0), (15, 5)).dots(p, 4, (12, 2))
    out.append(s)
    s = A("axe").handle(2, 13, 10)
    s.poly(p, 3, (5, 4), (9, 1), (12, 3), (12, 5), (9.5, 8), (8, 8)).poly(p, 4, (5, 4), (9, 1), (10, 2), (6.5, 5.5))
    s.dots(p, 5, (5, 4), (6, 3), (7, 2), (8, 1)).dots(p, 2, (9, 7), (10, 6), (11, 5)).poly(p, 2, (11, 4), (14, 6), (13, 9), (11, 7)).dots(p, 3, (13, 6), (13, 7)).dots(gem, 4, (8, 4), (9, 3)).dots(trim, 4, (11, 3), (10, 4))
    if spiky:
        s.dots(p, 5, (4, 5), (8, 0)).dots(p, 3, (13, 9))
    out.append(s)
    s = A("shovel").handle(2, 13, 9)
    s.poly(p, 3, (8, 5), (10, 2), (13, 1), (15, 3), (14, 6), (11, 8)).poly(p, 4, (8, 5), (10, 2), (13, 1), (13, 2), (10, 5.5)).dots(p, 5, (10, 2), (11, 1), (12, 1), (9, 3)).dots(p, 2, (11, 7), (12, 6), (13, 6), (14, 4), (14, 5))
    s.dots(gem, 4, (12, 3), (11, 4)).dots(trim, 4, (8, 6), (9, 7)).dots(trim, 3, (9, 6))
    if spiky:
        s.dots(p, 5, (14, 0)).dots(p, 3, (15, 1))
    out.append(s)
    s = A("hoe").handle(2, 13, 10)
    s.rows(1, """
        .....55444......
        ....54433333....
        .........2333...
        ..........2333..
        ...........233..
        ............22..""", **{str(i): f"{p}{i}" for i in range(6)}).dots(gem, 4, (10, 3)).dots(trim, 3, (11, 5), (10, 5))
    if spiky:
        s.dots(p, 5, (3, 3), (12, 1))
    out.append(s)
    tones = {str(i): f"{p}{i}" for i in range(6)} | {"t": f"{trim}4", "u": f"{trim}2", "g": f"{gem}4", "k": "dark2"}
    s = A("helmet").rows(3, """
        .....554
        ...55443
        ..544333
        ..543333
        ..4333tt
        ..433tkk
        ..33tkkk
        ..32tkkk
        ..32t...
        ..22....""", mirror=True, **tones).dots(gem, 4, (7, 6), (8, 6)).dots(gem, 5, (7, 5))
    if spiky:
        s.dots("bone", 4, (1, 3), (2, 4), (1, 2)).dots("bone", 2, (14, 3), (13, 4), (14, 2))
    out.append(s)
    s = A("chestplate").rows(2, """
        ..55t...
        .5544t..
        .44333tt
        .4334333
        .3324433
        ...24333
        ...2433g
        ...tuttt
        ...24333
        ...23332
        ...22322
        ....2222""", mirror=True, **tones).dots(gem, 5, (7, 7))
    if spiky:
        s.dots(p, 5, (1, 2), (0, 3)).dots(p, 3, (14, 2), (15, 3))
    out.append(s)
    s = A("leggings").rows(2, """
        ...tttuu
        ...5443g
        ...54333
        ...54332
        ...5433.
        ...4332.
        ..5433..
        ..5tt3..
        ..4432..
        ..4332..
        ..4332..
        ..3322..""", mirror=True, **tones)
    out.append(s)
    s = A("boots").rows(3, """
        ...tttu.
        ...543..
        ...543..
        ...433..
        ..5433..
        .54433..
        .544332.
        .433322.
        .uuuuuu.""", mirror=True, **tones)
    if spiky:
        s.dots(p, 5, (1, 7), (2, 6)).dots(p, 3, (14, 7), (13, 6))
    out.append(s)
    return out


def shard(name, pal, gem=None):
    """One long crystal in three facets."""
    s = Art(name).poly(pal, 3, (2, 14), (3, 9), (9, 2), (13, 2), (13, 6), (6, 13))
    s.poly(pal, 4, (2, 14), (3, 9), (9, 2), (10, 4.5), (5, 10)).poly(pal, 5, (9, 2), (13, 2), (10, 4.5)).poly(pal, 2, (2, 14), (6, 13), (13, 6), (10.5, 6.5), (5.5, 11.5))
    return s.dots(pal, 5, (4, 8), (5, 7)).dots(gem or pal, 5, (8, 7), (7, 9))


def fruit(name, pal, leaf):
    s = Art(name).orb(pal, 6.2, 9.5, 4.7).orb(pal, 9.8, 9.5, 4.7, 1, 4).orb(pal, 7.4, 9.2, 5.0)
    s.dots(pal, 5, (4, 7), (5, 6), (4, 8)).dots(pal, 1, (7, 5), (8, 5)).dots("wood", 3, (8, 4), (8, 3), (9, 2))
    return s.dots(leaf, 4, (10, 2), (11, 1), (12, 1)).dots(leaf, 3, (10, 3), (11, 2), (12, 2)).dots(leaf, 2, (11, 3))


def template(name, base, gem, emblem):
    s = Art(name).poly(base, 2, (3, 1), (13, 1), (13, 14), (3, 14))
    for y in range(1, 14):
        s.dots(base, 4, (3, y)).dots(base, 1, (12, y))
    for x in range(3, 13):
        s.dots(base, 4 if x < 12 else 3, (x, 1)).dots(base, 1, (x, 13))
    s.dots("gold", 4, (3, 1), (3, 13), (4, 1), (3, 2)).dots("gold", 2, (12, 1), (12, 13), (11, 13), (12, 12)).rows(3, emblem, a=f"{gem}5", b=f"{gem}4", c=f"{gem}3", d=f"{gem}2")
    return s


def bow(name, nock):
    s = Art(name)
    limb = [(2, 12), (2, 11), (2, 10), (3, 9), (3, 8), (4, 7), (4, 6), (5, 5), (6, 4), (7, 4), (8, 3), (9, 3), (10, 2), (11, 2), (12, 2)]
    for i, (x, y) in enumerate(limb):
        grip = 5 <= i <= 9
        s.dots("wood" if grip else "ice", 2, (x + 1, y + 1)).dots("wood" if grip else "ice", 4, (x, y))
    s.dots("ice", 5, (2, 11), (3, 9), (9, 3), (11, 2)).dots("cyan", 5, (1, 13), (13, 1)).dots("gold", 4, (3, 8), (8, 3)).dots("cyan", 4, (4, 5), (5, 4)).rim()
    string, (x, y) = Art(name), nock
    line = string.mask(lambda d: d.line([(2.5 * 8, 13.5 * 8), (x * 8, y * 8), (13.5 * 8, 2.5 * 8)], fill=255, width=9))
    s.put(line & ~s.a, "bone", 4)
    if nock != (8, 8):
        for i in range(int(x) - 1, 2, -1):
            s.dots("wood", 4, (i, i))
        s.dots("ice", 5, (3, 3), (2, 2)).dots("ice", 4, (3, 2), (2, 3)).dots("cyan", 4, (int(x) - 1, int(x) - 2), (int(x) - 2, int(x) - 1))
    return s


def all_items():
    A, out = Art, []
    out += gear("voidite", "voidite", "stone", "cyan") + gear("dragon_scale", "dragon", "gold", "sun")
    out.append(A("amber_honey").rows(1, """
        .....wwx
        .....wxx
        ....gggh
        .....ghi
        ....ghi3
        ...ghi33
        ..gh4433
        ..g54333
        ..g54332
        ..g54322
        ..gh4322
        ...gh222
        ....gggg""", mirror=True, w="wood4", x="wood3", g="amber2", h="bone5", i="amber5", **{str(i): f"amber{i}" for i in range(6)}).dots("amber", 5, (9, 9), (6, 11)).dots("sun", 5, (10, 7), (7, 9)))
    out.append(shard("aurorite_shard", "aurorite", "pink"))
    out.append(shard("ender_shard", "ender"))
    out.append(shard("ember_shard", "ember"))
    s = A("crystal_shard").poly("aurorite", 3, (1, 15), (6, 7), (14.5, 1.5), (9, 10)).poly("aurorite", 5, (1, 15), (6, 7), (14.5, 1.5), (7, 9)).poly("aurorite", 2, (4, 13), (9, 10), (12, 5.5), (8, 9))
    out.append(s.dots("pink", 4, (8, 7), (6, 10)).dots("pink", 5, (11, 4)))
    s = A("ember_heart")
    heart = """
        ..544..433..
        .54443433332
        .54433333322
        .44333333322
        .44333333222
        ..433333222.
        ...3333222..
        ....33222...
        .....322....
        ......2....."""
    s.rows(3, "\n".join("." * 2 + r for r in heart.split()), **{str(i): f"ember{i}" for i in range(6)})
    out.append(s.dots("sun", 5, (7, 7), (8, 8), (6, 6)).dots("sun", 4, (7, 9), (9, 7), (8, 10), (10, 6)).dots("ember", 1, (5, 8), (11, 8), (9, 11), (12, 5)))
    s = A("builders_heart").rows(3, "\n".join("." * 2 + r for r in heart.split()), **{str(i): f"pink{i}" for i in range(6)})
    s.poly("cyan", 3, (8.5, 4.5), (11.5, 7.5), (8.5, 10.5), (5.5, 7.5)).dots("cyan", 5, (7, 7), (8, 6), (8, 7)).dots("cyan", 2, (9, 8), (8, 9)).dots("gold", 4, (3, 4), (4, 3), (12, 5), (7, 11)).dots("gold", 2, (12, 7), (9, 11), (12, 4))
    out.append(s)
    s = A("builders_scepter").handle(1, 14, 9, "dark").dots("gold", 4, (3, 12), (6, 9), (9, 6), (1, 14)).dots("gold", 2, (4, 12), (7, 9), (10, 6), (2, 14))
    s.poly("cyan", 3, (9, 5), (10, 2), (14, 1), (13, 5), (11, 7)).poly("cyan", 5, (9.5, 4.5), (10, 2), (14, 1), (11, 4)).dots("cyan", 2, (12, 5), (13, 4))
    out.append(s.dots("gold", 4, (8, 4), (8, 3), (9, 1)).dots("gold", 2, (11, 7), (12, 7), (14, 6)).dots("gold", 3, (9, 5), (10, 6)))
    s = A("runic_hammer").handle(1, 14, 8, "wood").dots("gold", 3, (1, 14), (2, 14), (4, 11), (5, 11))
    s.poly("stone", 3, (4, 5), (9, 0.6), (15, 7), (11, 11)).poly("stone", 4, (4, 5), (9, 0.6), (10.5, 2.5), (6, 6.8)).poly("stone", 2, (9.5, 9.5), (13.7, 5.6), (15, 7), (11, 11))
    s.dots("gold", 4, (5, 7), (6, 8), (7, 7), (11, 3)).dots("gold", 2, (12, 4), (9, 9))
    out.append(s.dots("cyan", 5, (9, 4), (9, 6)).dots("cyan", 4, (8, 5), (10, 5), (10, 7), (11, 6)).dots("stone", 5, (5, 4), (6, 3), (7, 2), (8, 1)))
    s = A("codex").poly("bone", 4, (4, 12), (13, 12), (13, 14), (4, 14)).dots("bone", 2, (5, 13), (7, 13), (9, 13), (11, 13))
    s.poly("dark", 2, (2, 1), (13, 1), (13, 12), (2, 12)).poly("dark", 1, (2, 1), (4, 1), (4, 14), (2, 14))
    for y in range(1, 12):
        s.dots("dark", 4, (4, y)).dots("dark", 1, (12, y))
    for x in range(4, 13):
        s.dots("dark", 4, (x, 1))
    s.dots("gold", 4, (12, 1), (11, 1), (12, 2), (12, 11), (11, 11), (12, 10), (2, 3), (3, 3), (2, 10), (3, 10)).dots("gold", 2, (2, 4), (3, 4), (2, 11), (3, 11))
    out.append(s.dots("cyan", 4, (6, 5), (7, 4), (8, 4), (9, 4), (10, 5), (9, 7), (7, 7), (8, 7), (8, 9)).dots("cyan", 5, (8, 5), (8, 6)).dots("voidite", 3, (7, 5), (9, 5), (7, 6), (9, 6), (6, 6), (10, 6)))
    s = A("dragon_scale").rows(1, """
        .......5
        .....554
        ....5544
        ...54443
        ...54433
        ..544343
        ..543433
        ..433343
        ..433433
        ...33333
        ...23332
        ....2322
        ......22""", mirror=True, **{str(i): f"dragon{i}" for i in range(6)})
    out.append(s.dots("dragon", 5, (7, 3), (7, 5), (7, 7), (7, 9)).dots("dragon", 1, (8, 4), (8, 6), (8, 8), (8, 10), (8, 11)).dots("sun", 4, (5, 4), (4, 7)))
    s = A("queen_shell").rows(2, """
        .....g55
        ...55434
        ..g54354
        ..543354
        .5433543
        .5433543
        .5433543
        .4335433
        .g335433
        ..kkkkkc
        .kpkpkpc
        ..222222""", mirror=True, **{str(i): f"queen{i}" for i in range(6)}, g="gold4", k="dark1", p="pink5", c="cyan4")
    out.append(s.dots("queen", 1, (5, 4), (5, 5), (4, 6), (4, 7), (4, 8), (10, 4), (10, 5), (11, 6), (11, 7), (11, 8)).dots("gold", 5, (7, 2), (8, 2)).dots("cyan", 5, (7, 11), (8, 11)))
    s = A("ray_feather").poly("ice", 4, (3, 13), (3, 8), (8, 3), (14, 1), (12, 7), (7, 12)).poly("ice", 2, (3, 13), (14, 1), (12, 7), (7, 12)).poly("ice", 3, (4, 12), (14, 1), (11, 7), (6, 11))
    for i in range(12):
        s.dots("voidite" if i < 8 else "bone", 3 if i < 8 else 5, (1 + i, 14 - i))
    out.append(s.dots("ice", 5, (4, 8), (6, 6), (8, 4), (10, 3), (5, 9), (7, 7)).dots("ice", 1, (9, 9), (11, 7), (7, 11)).cut((3, 10), (6, 5), (10, 9)))
    s = A("sanctuary_key").rows(1, """
        .....554........
        ....5ggg3.......
        ...5gwggg3......
        ...4ggggg2......
        ...4ggggd2......
        ....3gdd2.......
        .....332........
        ....pp4vv.......
        ......42........
        ......42........
        ......425332....
        ......42........
        ......42........
        ......425332....""", g="cyan3", w="cyan5", d="cyan2", p="dragon4", v="dragon2", **{str(i): f"gold{i}" for i in range(6)})
    out.append(s.dots("dragon", 4, (3, 2)).dots("dragon", 3, (9, 2)).dots("gold", 3, (11, 12), (11, 15)).dots("cyan", 4, (4, 5)))
    s = A("solarite").poly("sun", 3, (8, 1.4), (14, 6), (12, 13.4), (4.5, 14), (1.6, 7)).poly("sun", 5, (8, 1.4), (1.6, 7), (6.5, 7)).poly("sun", 4, (8, 1.4), (6.5, 7), (10.5, 7.5), (14, 6)).poly("sun", 2, (14, 6), (10.5, 7.5), (9.5, 11), (12, 13.4)).poly("amber", 2, (12, 13.4), (4.5, 14), (6, 11), (9.5, 11))
    out.append(s.dots("sun", 5, (7, 8), (8, 9)))
    out += [fruit("solar_apple", "sun", "leaf").dots("ember", 4, (9, 11), (10, 10)), fruit("golden_chorus_fruit", "amber", "chorus").dots("chorus", 4, (6, 9), (9, 8), (8, 12)).dots("chorus", 2, (11, 10), (5, 11))]
    s = A("star_spyglass")
    for i in range(12):
        x, y, w = 1 + i, 14 - i, 1 if i < 4 else 2 if i < 8 else 3
        pal = "gold" if i in (0, 4, 8, 11) else "voidite"
        s.dots(pal, 5 if w > 1 else 4, *[(x - k, y - k) for k in range(1, w) if x >= k and y >= k]).dots(pal, 4, (x, y)).dots(pal, 2, *[(x + k, y + k) for k in range(1, w) if y + k < 16]).dots(pal, 3, (x + 1, y))
        if w > 2:
            s.dots(pal, 4, (x - 1, y)).dots(pal, 2, (x + 2, y + 1))
    out.append(s.dots("cyan", 5, (12, 2), (13, 3), (11, 1)).dots("cyan", 3, (14, 4), (13, 2)).dots("bone", 5, (6, 8), (10, 5)))
    s = A("void_amulet")
    s.dots("gold", 4, (2, 1), (3, 2), (3, 3), (4, 4), (5, 5), (6, 6)).dots("gold", 2, (13, 1), (12, 2), (12, 3), (11, 4), (10, 5), (9, 6)).orb("gold", 8, 10, 4.7).orb("voidite", 8, 10, 3.4)
    out.append(s.dots("cyan", 5, (7, 8), (7, 9)).dots("cyan", 3, (8, 10), (9, 9), (8, 11)).dots("dark", 1, (8, 9), (7, 10)))
    s = A("void_blade").handle(1, 14, 3, "dark").poly("voidite", 2, (4.6, 9), (11, 2), (15, 0.8), (14, 5), (7, 11.4))
    for i in range(9):
        s.dots("ice", 5 if i > 4 else 4, (5 + i, 9 - i)).dots("cyan", 3 if i < 3 else 4, (6 + i, 9 - i))
    s.dots("ice", 5, (14, 1), (13, 1), (8, 5), (8, 4)).dots("voidite", 3, (11, 8), (11, 7))
    out.append(s.dots("dark", 5, (1, 8), (2, 8), (3, 9)).dots("dark", 4, (4, 10), (5, 11), (4, 9)).dots("dark", 3, (6, 12), (7, 13), (7, 14), (5, 12), (6, 11)).dots("cyan", 5, (4, 10), (5, 11)).dots("cyan", 4, (1, 14)))
    s = A("void_pearl").orb("voidite", 8, 8, 6.3).orb("dark", 8.4, 8.4, 3.9, 1, 2)
    for k in range(26):
        a = k * 0.33
        s.dots("cyan", 3 if k < 12 else 4, (int(8.4 + math.cos(a) * k * 0.14), int(8.4 + math.sin(a) * k * 0.14)))
    out.append(s.dots("cyan", 5, (8, 8)).dots("voidite", 5, (4, 4), (5, 3), (4, 5)))
    s = A("voidite_fragment").poly("voidite", 3, (2, 10), (5, 3), (8.5, 6), (7, 13)).poly("voidite", 5, (2, 10), (5, 3), (5.5, 8)).poly("voidite", 2, (8.5, 6), (7, 13), (5.5, 8.5))
    s.poly("voidite", 3, (9.5, 7), (12, 1.6), (14.4, 6), (12.5, 10.5)).poly("voidite", 4, (9.5, 7), (12, 1.6), (12, 7)).poly("voidite", 2, (14.4, 6), (12.5, 10.5), (12, 6.5)).poly("voidite", 4, (9, 13), (11, 11), (13, 13), (11, 14.5))
    out.append(s.dots("cyan", 4, (6, 6), (12, 5), (5, 10)).dots("voidite", 5, (11, 3)))
    s = A("voidite_ingot").poly("voidite", 4, (1, 8), (5, 4), (15, 4), (11, 8)).poly("voidite", 3, (1, 8), (11, 8), (11, 12.6), (1, 12.6)).poly("voidite", 2, (11, 8), (15, 4), (15, 8.6), (11, 12.6))
    for x in range(1, 11):
        s.dots("voidite", 5, (x, 8)).dots("voidite", 2, (x, 12))
    out.append(s.dots("voidite", 5, (5, 4), (6, 4), (7, 4), (4, 5), (3, 6)).dots("cyan", 5, (4, 10), (7, 10)).dots("cyan", 3, (5, 10), (8, 10), (6, 11)))
    s = A("worm_fang").poly("bone", 4, (2, 3), (9, 1.5), (13, 7), (13.6, 15), (8, 11)).poly("bone", 5, (2, 3), (7, 2), (10, 8), (12, 13), (7, 10)).poly("bone", 2, (9, 1.5), (13, 7), (13.6, 15), (11.5, 9))
    out.append(s.poly("queen", 3, (1, 3), (8, 0.6), (10.6, 3.4), (3, 6)).dots("queen", 5, (3, 3), (5, 2)).dots("queen", 1, (9, 3), (6, 4), (4, 5)).dots("leaf", 4, (12, 13), (12, 12), (13, 14)))
    out.append(template("voidite_upgrade_smithing_template", "dark", "cyan", """
        ................
        .......ab.......
        ......abbc......
        .....ab..cc.....
        .......bc.......
        ......abcd......
        .......cd.......
        .......bc......."""))
    out.append(template("draconic_upgrade_smithing_template", "plum", "sun", """
        .....a....c.....
        .....ab..bc.....
        .....abbbcc.....
        ......bbcc......
        .....a.bc.d.....
        .....bbccdd.....
        ......bccd......
        .......cd......."""))
    out.append(bow("frost_bow", (8, 8)))
    out += [bow(f"frost_bow_pulling_{i}", (n, n)) for i, n in enumerate((9.6, 11.2, 13))]
    s = A("chorus_door").poly("chorus", 3, (4, 1), (12, 1), (12, 15), (4, 15))
    for y in range(1, 15):
        s.dots("chorus", 5, (4, y)).dots("chorus", 2, (11, y), (8, y))
    for x in range(4, 12):
        s.dots("chorus", 4, (x, 1), (x, 8)).dots("chorus", 1, (x, 14), (x, 7))
    out.append(s.dots("cyan", 3, (6, 3), (9, 3), (6, 4), (9, 4), (6, 5), (9, 5)).dots("cyan", 5, (6, 3), (9, 3)).dots("gold", 5, (10, 10)).dots("gold", 2, (10, 11)))
    board = lambda s, y: s.poly("chorus", 4, (1, y), (15, y), (15, y + 7), (1, y + 7)).dots("chorus", 5, *[(x, y) for x in range(1, 15)]).dots("chorus", 3, *[(x, y + 3) for x in range(1, 15)]).dots("chorus", 2, *[(x, y + 6) for x in range(1, 15)], (14, y + 1), (14, y + 4)).dots("plum", 1, (4, y + 2), (5, y + 2), (7, y + 2), (8, y + 2), (9, y + 2), (4, y + 4), (6, y + 4), (7, y + 4), (10, y + 4), (11, y + 2))
    s = A("chorus_sign").dots("wood", 4, *[(7, y) for y in range(9, 15)]).dots("wood", 2, *[(8, y) for y in range(9, 15)])
    out.append(board(s, 2))
    s = A("chorus_hanging_sign").dots("chorus", 4, *[(x, 1) for x in range(1, 15)]).dots("chorus", 2, *[(x, 2) for x in range(1, 15)]).dots("grey", 4, (3, 3), (4, 4), (3, 5), (12, 3), (11, 4), (12, 5)).dots("grey", 2, (4, 6), (11, 6))
    out.append(board(s, 7))
    return [s if s.name.startswith("frost_bow") else s.rim() for s in out]


def egg(name, colours, spot):
    """A spawn egg shaded like a ball, with the creature's second colour in blots."""
    r = np.random.default_rng(zlib.crc32(name.encode()))
    ys, xs = np.mgrid[0:16, 0:16] + 0.5
    dy = (ys - 8.6) / 6.4
    dx = (xs - 8) / (5.2 + np.clip(dy, -1, 1) * 0.7)
    on, light = dx * dx + dy * dy <= 1, np.clip(0.52 - 0.3 * dx - 0.36 * dy, 0, 0.999)
    ramp, spot = np.array(colours, float), np.array(spot, float)
    px = ramp[(light * len(ramp)).astype(int)]
    for _ in range(6):
        x, y = r.integers(4, 12), r.integers(3, 14)
        for bx, by in ((x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1))[:r.integers(1, 5)]:
            if 0 <= bx < 16 and 0 <= by < 16 and on[by, bx]:
                px[by, bx] = spot * (0.62 + 0.5 * light[by, bx])
    a = np.pad(on, 1)
    edge = on & ~(a[:-2, 1:-1] & a[2:, 1:-1] & a[1:-1, :-2] & a[1:-1, 2:])
    px[edge] = ramp[0] * 0.45
    return Image.fromarray(np.dstack([px, on * 255.0]).clip(0, 255).astype("uint8"), "RGBA")
