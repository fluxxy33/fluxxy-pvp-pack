"""The mods' icons: the butterfly of Papillon Shaders' icon (same author) as it is, `papillon.png`,
over a big sign of each mod, with a small one at the bottom.

Usage: python3 tools/draw_icons.py   (from anywhere; needs Pillow)
"""
import math
from pathlib import Path

from PIL import Image

TOOLS = Path(__file__).resolve().parent
# The icon's side in the signs' pixels, and what one of them is in the file.
N, SCALE = 120, 4
INK, BLUE, SKY = (8, 14, 40), (55, 150, 250), (120, 210, 255)
SKULL = [
    ".....##########.....", "...##wwwwwwoooo##...", "..#wwwwwwwoooooos#..", ".#wwwwwwooooooooss#.",
    ".#wwwwwoooooooooss#.", ".#wwwwooooooooooss#.", ".#wwoooooooooooosss#"[:18] + "#.", ".#o##oooooooooo##s#.",
    ".#o####oooooo####s#.", ".#o##eE##oo##eE##s#.", ".#oo#ee##oo##ee#ss#.", "..#oo###o##o###ss#..",
    "...##ooo####oos##...", "....#ooooooooss#....", "....#w#wo#wo#ws#....", "....#w#wo#wo#ws#....",
    "....############....", "....#o#oo#oo#os#....", ".....#oooooooss#....", "......#########.....",
]
BONE = {
    "#": INK, "w": (250, 252, 255), "o": (222, 230, 242), "s": (164, 180, 210), "e": (90, 200, 255),
    "E": (225, 248, 255),
}


def skull():
    return {(x, y): BONE[key] for y, row in enumerate(SKULL) for x, key in enumerate(row) if key != "."}


def outlined(cells):
    around = {(x + i, y + j) for x, y in cells for i in (-1, 0, 1) for j in (-1, 0, 1)}
    return dict.fromkeys(around, INK) | cells


def sword():
    cells = {}
    for i in range(12):
        x, y = 6 + i, 12 - i
        cells |= {(x, y): (236, 247, 255), (x + 1, y): (120, 160, 215), (x, y - 1): (190, 228, 255)}
    cells[18, 0] = (250, 252, 255)
    for i in range(-3, 4):
        cells |= {(5 + i, 13 + i): (255, 214, 92), (6 + i, 13 + i): (214, 146, 44)}
    for i in range(4):
        cells |= {(4 - i, 15 + i): (128, 80, 78), (3 - i, 15 + i): (84, 50, 58)}
    cells |= {(0, 19): (255, 214, 92), (1, 19): (214, 146, 44), (0, 18): (255, 236, 160)}
    return outlined(cells)


def compass():
    cells = {}
    for x in range(18):
        for y in range(18):
            dx, dy = x - 8.5, y - 8.5
            far = math.hypot(dx, dy)
            along, off = (dx - dy) / 2 ** 0.5, abs(dx + dy) / 2 ** 0.5
            if far > 9:
                continue
            if far > 7:
                cells[x, y] = (255, 214, 92) if dx + dy < 0 else (214, 146, 44)
            elif far < 1:
                cells[x, y] = (255, 236, 160)
            elif off < 1.6 - abs(along) * 0.12 and far < 6.5:
                cells[x, y] = (240, 78, 78) if along > 0 else (225, 232, 245)
            else:
                cells[x, y] = (24, 32, 66)
    return outlined(cells)


GOLD = [(96, 54, 22), (150, 92, 30), (206, 138, 42), (244, 188, 72), (255, 226, 130), (255, 246, 200)]
STEEL = [(62, 82, 132), (104, 134, 186), (152, 186, 226), (200, 226, 248), (236, 247, 255), (255, 255, 255)]
PAPER = [(168, 150, 130), (204, 188, 160), (228, 214, 186), (244, 234, 210), (252, 246, 228), (255, 252, 240)]
RED = [(110, 22, 40), (160, 34, 48), (206, 52, 58), (240, 84, 76), (255, 132, 112), (255, 190, 170)]
GRIP = [(40, 24, 38), (66, 38, 50), (96, 56, 62), (128, 80, 78), (160, 108, 96), (190, 140, 120)]


def shade(ramp, light, x, y):
    """The ramp's colour for `light`, 0 to 1, chequered between two steps."""
    step = light * (len(ramp) - 1) + (0.25 if (x + y) % 2 else -0.25)
    return ramp[max(0, min(len(ramp) - 1, round(step)))]


def rimmed(cells):
    """With a line two pixels wide around it."""
    around = {(x + i, y + j) for x, y in cells for i in range(-2, 3) for j in range(-2, 3) if i * i + j * j < 6}
    return dict.fromkeys(around, INK) | cells


LETTERS = {
    "N": ["#...#", "##..#", "##..#", "#.#.#", "#..##", "#..##", "#...#"],
    "E": ["#####", "#....", "#....", "####.", "#....", "#....", "#####"],
    "S": [".####", "#....", "#....", ".###.", "....#", "....#", "####."],
    "W": ["#...#", "#...#", "#...#", "#.#.#", "#.#.#", "##.##", "#...#"],
}


def big_compass():
    cells = {}
    mid = 59.5
    for x in range(N):
        for y in range(N):
            dx, dy = x - mid, y - mid
            far = math.hypot(dx, dy)
            if far > 57.5:
                continue
            lit = -(dx + dy) / (far * 2 ** 0.5 + 1e-6)
            turn = math.degrees(math.atan2(dx, -dy)) % 360
            if far > 49:
                # A round rim: lit on its outer slope from the top left, on its inner one from the other side.
                slope = (far - 53.2) / 4.3
                cells[x, y] = shade(GOLD, 0.55 + 0.42 * lit * slope + 0.18 * (1 - abs(slope)), x, y)
                # Studs.
                near = min(abs(turn - a) for a in range(0, 361, 45)) * math.pi / 180 * far
                stud = math.hypot(near, far - 53.2)
                if stud < 2.6:
                    cells[x, y] = GOLD[5] if stud < 1.3 else GOLD[1]
            elif far > 47.6:
                cells[x, y] = INK
            else:
                cells[x, y] = shade(PAPER, 0.98 - 0.5 * (far / 47) ** 4 - 0.14 * max(0, lit) * far / 47, x, y)
                tick = min(abs(turn - a) for a in range(0, 361, 15)) * math.pi / 180 * far
                quarter = min(abs(turn - a) for a in range(0, 361, 90)) * math.pi / 180 * far
                if far > 43.5 and tick < 0.8 and quarter > 6:
                    cells[x, y] = (92, 70, 70)
    for name, (cx, cy) in {"N": (60, 19), "E": (101, 60), "S": (60, 101), "W": (19, 60)}.items():
        for y, row in enumerate(LETTERS[name]):
            for x, key in enumerate(row):
                if key == "#":
                    cells[cx - 2 + x, cy - 3 + y] = RED[2] if name == "N" else (40, 46, 84)
    # The needle, over all that.
    needle, a = {}, math.radians(24)
    for x in range(N):
        for y in range(N):
            dx, dy = x - mid, y - mid
            along, off = dx * math.sin(a) - dy * math.cos(a), dx * math.cos(a) + dy * math.sin(a)
            if abs(off) < 6.5 * (1 - abs(along) / 44):
                ramp = RED if along > 0 else STEEL
                needle[x, y] = shade(ramp, 0.72 if off < 0 else 0.35, 0, 0)
    edge = {(x + i, y + j) for x, y in needle for i, j in [(1, 0), (-1, 0), (0, 1), (0, -1)]}
    return rimmed(cells | dict.fromkeys(edge, INK) | needle)


def big_sword(flip=False):
    """From the lower left to the upper right, or its mirror."""
    cells = {}
    ox, oy = 8.5, 111.5
    for x in range(N):
        for y in range(N):
            along = ((x - ox) - (y - oy)) / 2 ** 0.5
            off = ((x - ox) + (y - oy)) / 2 ** 0.5
            side = abs(off)
            lit = -off
            if -4 < along < 5 and math.hypot(along - 0.5, off) < 4.8:
                far = math.hypot(along + 0.6, off + 1.5)
                cells[x, y] = (150, 225, 255) if far < 1.2 else shade(GOLD, 0.95 - far * 0.13, x, y)
            elif 5 <= along < 23 and side < 2.7:
                wrap = (along + off * 0.7) % 4.4 < 1.5
                cells[x, y] = shade(GOLD if wrap else GRIP, 0.55 + 0.12 * lit, 0, 0)
            # The guard, its ends turned towards the point.
            elif side < 18 and abs(along - 26 - (side / 18) ** 2 * 5) < 3.4 - side * 0.05:
                up = along - 26 - (side / 18) ** 2 * 5
                cells[x, y] = shade(GOLD, 0.55 + up * 0.09 + lit * 0.012, x, y)
                gem = math.hypot(up, off)
                if gem < 2.9:
                    cells[x, y] = SKY if gem < 1.4 else (30, 100, 210)
            elif 29 <= along < 144 and side < min(6.6, (144 - along) * 0.5):
                if side < 1.3 and along < 126:
                    cells[x, y] = STEEL[1] if off < 0 else STEEL[3]
                elif side > min(6.6, (144 - along) * 0.5) - 1.3:
                    cells[x, y] = STEEL[5] if off < 0 else STEEL[2]
                else:
                    glint = 0.25 if (along * 0.6 + off) % 23 < 4 else 0
                    cells[x, y] = shade(STEEL, (0.72 if off < 0 else 0.3) + glint, 0, 0)
    if flip:
        cells = {(N - 1 - x, y): colour for (x, y), colour in cells.items()}
    return rimmed(cells)


BONES = [
    (44, 48, 88), (78, 86, 130), (118, 128, 168), (158, 170, 200), (194, 205, 224), (222, 230, 241), (242, 247, 252),
    (255, 255, 255),
]
# The skull's outline: how far it goes from its middle, by height.
OUTLINE = [
    (2, 15), (3, 21), (5, 28), (9, 35), (14, 41), (20, 46), (28, 50), (37, 51), (45, 51), (52, 49), (58, 46), (63, 44),
    (67, 45), (71, 47), (76, 47), (80, 44), (84, 39), (88, 35), (94, 34), (102, 33), (107, 31), (112, 26), (116, 19), (118, 14),
]


def along_line(points, at):
    for (a, one), (b, two) in zip(points, points[1:]):
        if a <= at <= b:
            return one + (two - one) * (at - a) / (b - a)
    return 0


def spot(dx, y, cx, cy, rx, ry):
    """1 in the middle of an oval, fading to 0 at its edge."""
    return max(0.0, 1 - math.hypot((dx - cx) / rx, (y - cy) / ry))


def big_skull():
    cells = {}
    mid = 59.5
    for x in range(N):
        for y in range(2, 119):
            side, dx = x - mid, abs(x - mid)
            wide = along_line(OUTLINE, y)
            if dx > wide:
                continue
            # A ball lit from the upper left, then what stands out of it and what sinks in.
            across, down = side / wide, (y - 40) / 72
            light = 0.86 - 0.22 * across - 0.3 * abs(across) ** 3 - 0.16 * down - 0.22 * max(0, -down * 2.2) ** 4
            light += 0.34 * spot(side, y, -22, 22, 24, 15)
            light -= 0.5 * spot(dx, y, 46, 60, 11, 14)
            light += 0.42 * spot(dx, y, 25, 58, 20, 6)
            light += 0.4 * spot(dx, y, 38, 81, 12, 5)
            light -= 0.5 * spot(dx, y, 32, 93, 8, 15)
            light -= 0.3 * spot(dx, y, 5, 71, 4, 7)
            light += 0.3 * spot(dx, y, 0, 113, 13, 6)
            step = light * (len(BONES) - 1) + (0.14 if (x + y) % 2 else -0.14)
            colour = BONES[max(1, min(len(BONES) - 1, round(step)))]

            # Sockets, cut by a brow that comes down to the nose.
            ex, ey = dx - 25, y - 71
            brow = 70.5 - 0.5 * (ex + 14) + 0.008 * (ex + 14) ** 2
            hole = (abs(ex) / 15) ** 2.3 + (abs(ey - ex * 0.1) / 11.5) ** 2.3
            if hole < 1.25 and y > brow - 2:
                colour = BONES[1] if y < brow + 3 or hole < 1.12 else BONES[2]
            if hole < 1 and y > brow:
                glow = math.hypot(ex + 1, (ey - 2) * 1.15)
                colour = (
                    (244, 252, 255) if glow < 1.7 else SKY if glow < 3.1 else BLUE if glow < 4.6
                    else (24, 78, 186) if glow < 6.1 else (16, 36, 100) if glow < 8 else INK
                )
            # The nose: a heart upside down.
            nose = 78 <= y <= 91 and 0.8 * (y > 86) <= dx < min(1.4 + (y - 78) * 0.62, 6.4 - max(0, y - 88) * 1.3)
            if nose:
                colour = INK
            elif 77 <= y <= 92 and dx < min(2.8 + (y - 78) * 0.62, 7.8):
                colour = BONES[3] if side < 0 else BONES[2]

            # The jaws: two rows of teeth, dark behind them.
            if 95 <= y <= 110 and dx < 25 - max(0, y - 104) * 0.5:
                tooth = [0, 6.5, 12.5, 18, 22.5]
                at = max(i for i, edge in enumerate(tooth) if dx >= edge)
                left, right = tooth[at], (tooth + [30])[at + 1]
                upper = y < 103
                long = 7.6 - at * 0.7 + (1.4 if at == 2 and upper else 0)
                deep = y - 95 if upper else 110 - y
                corner = min(dx - left, right - dx)
                inside = at < 4 and corner > 0.6 and deep < long - (1.2 if corner < 1.4 else 0)
                colour = INK
                if inside:
                    colour = BONES[7 if deep > 2 else 5]
                    if (corner < 1.7 and (dx > (left + right) / 2) == (side > 0)) or at == 3:
                        colour = BONES[5 if deep > 2 else 4]
            elif y in (93, 94, 111) and dx < 21:
                # The roots.
                colour = BONES[3] if dx % 6 < 1.6 else colour
            cells[x, y] = colour
    # Cracks, lit on their lower side.
    for crack in [
        [(16, 24), (18, 27), (17, 30), (20, 33), (19, 37), (22, 40), (21, 44)], [(20, 33), (24, 34), (25, 37)],
        [(101, 34), (99, 37), (101, 40), (98, 43), (99, 47)], [(98, 43), (95, 44)],
    ]:
        for (ax, ay), (bx, by) in zip(crack, crack[1:]):
            for i in range(9):
                x, y = round(ax + (bx - ax) * i / 8), round(ay + (by - ay) * i / 8)
                cells[x, y] = BONES[1]
                if cells.get((x + 1, y)) != BONES[1]:
                    cells[x + 1, y] = BONES[7]
    return rimmed(cells)


WOOD = [(58, 34, 24), (92, 56, 34), (132, 84, 48), (172, 116, 66), (208, 152, 92), (236, 190, 130)]


def plane():
    """From above, flying to the upper right."""
    cells = {}
    for x in range(26):
        for y in range(26):
            along, off = (x - y) / 2 ** 0.5, (x + y - 25) / 2 ** 0.5
            side = abs(off)
            if side < 14 and 1 < along < 7.5 - side * 0.12:
                cells[x, y] = GOLD[4] if side > 11.5 else RED[4 if along > 5 else 3]
            elif side < 6 and -13 < along < -9:
                cells[x, y] = RED[3]
            elif side < 5.5 and 12.6 < along < 14.2:
                cells[x, y] = WOOD[4]
            if side < 2.6 - max(0, -along) * 0.1 and -14 < along < 12.6:
                cells[x, y] = STEEL[4 if off < 0 else 2] if along > 7.5 or along < 1 else SKY
    return outlined(cells)


def big_plane():
    """A biplane head on: the butterfly sits where its engine is."""
    cells = {}

    def bar(x0, y0, x1, y1, ramp, low=0.25, high=0.95):
        for x in range(x0, x1 + 1):
            for y in range(y0, y1 + 1):
                cells[x, y] = shade(ramp, high - (high - low) * (y - y0) / max(1, y1 - y0), x, y)

    # The wheels and their legs.
    for side in (-1, 1):
        for i in range(17):
            for j in range(4):
                cells[round(59.5 + side * (13 + i)) + j - 2, 88 + i] = STEEL[2 if j < 2 else 1]
        cx = 59.5 + side * 32
        for x in range(N):
            for y in range(92, N):
                far = math.hypot((x - cx) * 1.7, y - 105.5)
                if far < 12:
                    cells[x, y] = shade(STEEL, 0.9 - far * 0.09, x, y) if far < 5 else (30, 32, 48) if far < 10 else (56, 60, 84)
    # Struts, crossed wires behind them.
    for left in (14, 96):
        for i in range(58):
            for x in (left + i * 9 // 57, left + 9 - i * 9 // 57):
                cells[x, 24 + i] = STEEL[1]
    for x in (12, 24, 92, 104):
        bar(x, 22, x + 3, 82, WOOD, 0.45, 0.75)
    # The wings: rounded ends, ribs, a gold edge.
    for x0, x1, y0, y1 in [(2, 117, 10, 25), (6, 113, 76, 90)]:
        bar(x0, y0, x1, y1, RED)
        for x in range(x0, x1 + 1):
            end = min(x - x0, x1 - x)
            for y in range(y0, y1 + 1):
                edge = min(y - y0, y1 - y)
                if end < 6 and math.hypot(6 - end, max(0, 6 - edge)) > 7.4:
                    del cells[x, y]
                elif y > y1 - 4:
                    cells[x, y] = shade(GOLD, 0.85 - (y1 - y) * 0.1, x, y)
                elif (x - x0) % 10 == 5:
                    cells[x, y] = RED[1]
    # The hull and its cowl's steel ring.
    for x in range(N):
        for y in range(N):
            far = math.hypot(x - 59.5, (y - 56) * 0.95)
            if far < 38:
                lit = -(x - 59.5 + y - 56) / 60
                cells[x, y] = (
                    shade(STEEL, 0.5 + lit * 0.32, x, y) if far > 31 else INK if far > 29.6
                    else shade(PAPER, 0.95 - 0.5 * (far / 30) ** 4 + lit * 0.12, x, y)
                )
    # The propeller.
    a = math.radians(35)
    blade = {}
    for x in range(N):
        for y in range(N):
            dx, dy = x - 59.5, y - 56
            along, off = dx * math.cos(a) - dy * math.sin(a), dx * math.sin(a) + dy * math.cos(a)
            if abs(along) < 57 and abs(off) < 3 + 3.4 * math.sin(min(1, abs(along) / 57) * math.pi) ** 0.7:
                blade[x, y] = GOLD[3] if abs(along) > 50 else shade(WOOD, 0.62 - off * 0.07, x, y)
    edge = {(x + i, y + j) for x, y in blade for i, j in [(1, 0), (-1, 0), (0, 1), (0, -1)]}
    return rimmed(cells | dict.fromkeys(edge, INK) | blade)


STONE = [(98, 96, 62), (140, 138, 92), (180, 180, 122), (212, 214, 156), (234, 236, 186), (248, 250, 214)]
VOID = [(10, 6, 30), (26, 14, 62), (52, 26, 104), (88, 44, 156), (134, 74, 206), (190, 128, 244)]
JADE = [(8, 44, 48), (14, 84, 80), (28, 132, 112), (62, 180, 142), (128, 224, 178), (206, 252, 222)]


def eye():
    cells = {}
    for x in range(18):
        for y in range(18):
            dx, dy = x - 8.5, y - 8.5
            far = math.hypot(dx, dy)
            if far < 9:
                pupil = abs(dx) < 2.4 - abs(dy) * 0.34
                cells[x, y] = INK if pupil else shade(JADE, 0.62 - (dx + dy) * 0.045, x, y)
    cells |= {(5, 4): (255, 255, 255), (6, 4): (206, 252, 222), (5, 5): (206, 252, 222)}
    return outlined(cells)


def portal():
    """The End's gate from above: end stone all round, twelve eyes in it, the void and its stars inside."""
    cells = {}
    for x in range(N):
        for y in range(N):
            dx, dy = x - 59.5, y - 59.5
            far = math.hypot(dx, dy)
            turn = math.degrees(math.atan2(dx, -dy)) % 360
            if far > 57.5:
                continue
            if far > 40:
                lit = -(dx + dy) / (far * 2 ** 0.5)
                cells[x, y] = shade(STONE, 0.52 + 0.3 * lit * (1 if far > 49 else -1), x, y)
                gap = min(abs(turn - a) for a in range(15, 376, 30)) * math.pi / 180 * far
                near = min(abs(turn - a) for a in range(0, 361, 30)) * math.pi / 180 * far
                orb = math.hypot(near, far - 49)
                if gap < 0.8 or far < 41.5:
                    cells[x, y] = INK
                elif orb < 5.6:
                    cells[x, y] = INK if orb > 4.4 or near < 1 and orb < 3.4 else shade(JADE, 0.85 - orb * 0.12, x, y)
            else:
                swirl = 0.5 + 0.5 * math.sin(math.radians(turn) * 3 + far * 0.22)
                cells[x, y] = shade(VOID, 0.12 + 0.5 * swirl * (far / 40) + 0.22 * (1 - far / 40), x, y)
                if (x * 73 + y * 151 + x * y) % 97 == 0:
                    cells[x, y] = (206, 252, 222) if x % 2 else (240, 210, 255)
    return rimmed(cells)


def icon(back, sign, at, middle=False):
    img = Image.new("RGBA", (N, N))
    px = img.load()
    for (x, y), colour in back.items():
        if 0 <= x < N and 0 <= y < N:
            px[x, y] = colour + (255,)
    wings = Image.open(TOOLS / "papillon.png")
    wings = wings.resize((wings.width * 2, wings.height * 2), Image.NEAREST)
    # Its shadow on the sign, then itself.
    solid = {(x, y) for x in range(wings.width) for y in range(wings.height) if wings.getpixel((x, y))[3]}
    for x, y in {(x + at[0] + i, y + at[1] + i) for x, y in solid for i in (1, 2, 3)}:
        if px[x, y][3]:
            px[x, y] = tuple(round(a * 0.62 + b * 0.38) for a, b in zip(px[x, y][:3], INK)) + (255,)
    img.paste(wings, at, wings)
    first, last, low = min(x for x, _ in sign), max(x for x, _ in sign), max(y for _, y in sign)
    left = (N - 1 - first - last) // 2 if middle else N - 1 - last
    for (x, y), colour in sign.items():
        px[left + x, N - 1 - low + y] = colour + (255,)
    return img.resize((N * SCALE, N * SCALE), Image.NEAREST)


def main():
    crossed = big_sword(True) | big_sword()
    # The small sword goes between the hilts.
    for mod, back, sign, at, middle in [
        ("compass", big_compass(), compass(), (28, 30), False),
        ("combat", crossed, sword(), (28, 30), True),
        ("aircraft", big_plane(), plane(), (28, 30), False),
        ("end", portal(), eye(), (28, 30), False),
        ("kill", big_skull(), skull(), (28, 5), False),
    ]:
        icon(back, sign, at, middle).save(TOOLS.parent / f"papillon_{mod}" / "icon.png", optimize=True)


if __name__ == "__main__":
    main()
