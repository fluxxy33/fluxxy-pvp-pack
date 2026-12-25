"""The icons of Papillon Combat Animations and Papillon Kill Animations: the blue butterfly of
Papillon Shaders (same author), redrawn twice as fine, with a sword or a skull on it.

Usage: python3 tools/draw_icons.py   (from anywhere; needs Pillow)
"""
import math
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
N = 64
INK, NAVY, DEEP = (8, 14, 40), (16, 40, 110), (20, 60, 160)
BLUE, SKY, PALE, WHITE = (55, 150, 250), (120, 210, 255), (185, 235, 255), (240, 249, 255)
RAMP = [NAVY, DEEP, (30, 92, 205), BLUE, (84, 178, 253), SKY]

# The shader's butterfly, left half, a cell for two pixels: w wing, a antenna, t its tip.
HALF = [
    ".........t......",
    "..........a.....",
    "...........a....",
    "............a...",
    "..w.w.w......a..",
    "..wwwwww......bb",
    "wwwwwwwwwwww..bb",
    "wwwwwwwwwwwww.bb",
    "wwwwwwwwwwwwwwbb",
    "wwwwwwwwwwwwwwbb",
    "wwwwwwwwwwwwwwbb",
    "wwwwwwwwwwwwwwbb",
    "wwwwwwwwwwwwwwbb",
    "wwwwwwwwwwwwwwbb",
    ".wwwwwwwwwwwwwbb",
    "..wwwwwwwwwwwwbb",
    "...wwwwwwwwwwwbb",
    "....wwwwwwwwwwbb",
    "....wwwwwwwwwwbb",
    "....wwwwwwwwwwbb",
    "..wwwwwwwwwwwwbb",
    "..wwwwwwwwwwwwbb",
    "..wwwwwwwwwwwwbb",
    "..wwwwwwwwwwww.b",
    "..wwwwwwwwwwww..",
    "..wwwwwwwwwwww..",
    "....wwwwwwwww...",
    "....wwwwwwww....",
    "......wwww......",
    "......wwww......",
]
TOP = 2
# Each wing: its root, where its veins end, its shining spot, the row its lower edge ends on.
UPPER = ((28, 28), [(3, 12), (10, 9), (18, 12), (1, 19), (2, 26), (9, 31), (24, 14)], (8.5, 17), 34)
LOWER = ((28, 38), [(5, 42), (4, 49), (9, 56), (15, 60), (21, 57), (26, 50)], (11, 48), 64)

SWORD = [
    "...##...", "..#ls#..", ".#lwsd#.", ".#lwsd#.", ".#lwsd#.", ".#lwsd#.", ".#lwsd#.", ".#lwsd#.", ".#lwsd#.",
    ".#lwsd#.", ".#lwsd#.", ".#lwsd#.", ".#lwsd#.", ".#lwsd#.", ".#lwsd#.", ".#lwsd#.", ".#lwsd#.", ".#lwsd#.",
    ".#lwsd#.", ".#lwsd#.", ".#lwsd#.", ".#lwsd#.", ".#lwsd#.", ".#lwsd#.",
]
HILT = [
    ".##..........##.", "#yg##########yg#", "#ygyyyyccyyyggo#", ".#gggggCCggggo#.", "..#####oo#####..",
    ".....#bBBk#.....", ".....#kbBb#.....", ".....#bBBk#.....", ".....#kbBb#.....", ".....#yggo#.....",
    "......#go#......", ".......##.......",
]
SKULL = [
    "......########......", "....##wwwwwwoo##....", "...#wwwwwwwooooo#...", "..#wwwwwwwoooooos#..",
    ".#wwwwwwwoooooooss#.", ".#wwwwwwooooooooss#.", "#wwwwwooooooooooosss"[:19] + "#", "#wwo####oooo####sss#",
    "#wo######oo######ss#", "#wo##ee##oo##ee##ss#", "#wo##eE##oo##eE##ss#", "#ooo####o##o####sss#",
    ".#oooooo####oooosss#"[:18] + "#.", "..##ooooo##ooooss##.", "....#ooooooooos#....", "....#o#oo#oo#os#....",
    "....#o#oo#oo#os#....", ".....#s#ss#ss##.....", "......########......",
]
COLOURS = {
    "#": INK, "w": (250, 252, 255), "l": (206, 238, 255), "s": (150, 178, 214), "d": (92, 118, 172),
    "y": (255, 232, 140), "g": (238, 178, 60), "o": (166, 104, 34), "c": (150, 235, 255), "C": (40, 130, 235),
    "b": (74, 46, 58), "B": (112, 74, 84), "k": (44, 28, 42), "e": (90, 200, 255), "E": (225, 248, 255),
}
BONE = {"o": (222, 230, 242), "s": (164, 180, 210)}


def mix(a, b, t):
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


def segment(p, a, b):
    """How far `p` is from the line a-b, and how far along it, 0 to 1."""
    (px, py), (ax, ay), (bx, by) = p, a, b
    dx, dy = bx - ax, by - ay
    t = max(0.0, min(1.0, ((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy)))
    return math.hypot(px - ax - t * dx, py - ay - t * dy), t


def doubled(cells):
    """Scale2x: twice as fine, with the stairs of slopes cut."""
    at = lambda x, y: (x, y) in cells
    out = set()
    for x in range(-1, 17):
        for y in range(-1, len(HALF) + 1):
            up, down, left, right, mid = at(x, y - 1), at(x, y + 1), at(x - 1, y), at(x + 1, y), at(x, y)
            for i, j, a, b, c, d in [
                (0, 0, left, up, down, right), (1, 0, up, right, left, down),
                (0, 1, down, left, right, up), (1, 1, right, down, up, left),
            ]:
                if a if a == b and a != c and b != d else mid:
                    out.add((2 * x + i, 2 * y + j + TOP))
    return out


def wings():
    cells = {(x, y) for y, row in enumerate(HALF) for x, cell in enumerate(row) if cell == "w"}
    shape = {(x, y) for x, y in doubled(cells) if x >= 0}
    # The groove between the two wings.
    shape = {(x, y) for x, y in shape if not (y in (35, 36) and x < 22)}
    depth, left, ring = {}, set(shape), 0
    while left:
        near = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        edge = {(x, y) for x, y in left if any((x + i, y + j) not in left for i, j in near)}
        depth.update(dict.fromkeys(edge, ring))
        left, ring = left - edge, ring + 1
    out = {}
    for (x, y), deep in depth.items():
        root, ends, spot, _ = UPPER if y < UPPER[3] + 2 else LOWER
        p = (x + 0.5, y + 0.5)
        vein, along = min(segment(p, root, end) for end in ends)
        shine = math.hypot(p[0] - spot[0], p[1] - spot[1])
        reach = math.hypot(p[0] - root[0], p[1] - root[1])
        if deep == 0:
            colour = INK
        elif deep == 1:
            colour = NAVY
        elif deep == 2:
            # Pearls along the edge, on the outer side only.
            outer = x < 24 and reach > 13
            colour = PALE if outer and (x * 3 + y * 5) % 7 == 0 else DEEP
        else:
            # Lit from the outer top; dark where the wing is tied to the body.
            light = 1.2 + deep * 0.42 + min(reach, 20) * 0.085 - shine * 0.05
            # Rows of scales.
            light += 0.45 if (int(reach) + (x + y) % 2) % 3 == 0 else 0.0
            light -= max(0.0, 8 - reach) * 0.3
            colour = RAMP[max(0, min(len(RAMP) - 1, round(light)))]
            if vein < 0.62:
                colour = mix(NAVY, colour, 0.25 + 0.2 * along)
            elif vein < 1.5 and 0.35 < along < 0.9 and (x + 2 * y) % 5 < 2:
                colour = PALE
            if shine < 1.7:
                colour = WHITE
            elif shine < 3.0 and (x + y) % 2 == 0:
                colour = PALE
        out[x, y] = colour
    return out


def body():
    out = {}
    for y in range(12, 50):
        wide = 2.2 if y < 14 else 3.3 if y < 18 else 2.4 if y < 20 else 3.4 if y < 32 else 3.0 if y < 42 else 2.2
        for x in range(26, 32):
            off = 32 - x - 0.5
            if off > wide + 0.7:
                continue
            ring = y >= 20 and y % 4 == 0
            fur = 20 <= y < 32 and (x + y) % 3 == 0
            colour = (70, 58, 80) if ring else (58, 72, 128) if fur else (40, 30, 46)
            out[x, y] = INK if off > wide - 0.3 or y in (12, 49) else colour
    for x, y in [(29, 15), (29, 16)]:
        out[x, y] = SKY
    return out


def antenna():
    out = {}
    for i in range(41):
        t = i / 40
        x, y = 30 - 11.5 * t, 12 - 9.5 * t ** 1.5 - 1.5 * t
        out[int(x), int(y)] = INK
    for x, y in [(17, 0), (18, 0), (16, 1), (19, 1), (16, 2), (19, 2), (17, 3), (18, 3)]:
        out[x, y] = INK
    out.update({(17, 1): WHITE, (18, 1): SKY, (17, 2): SKY, (18, 2): BLUE})
    return out


def stamp(px, rows, left, top, colours):
    for y, row in enumerate(rows):
        for x, key in enumerate(row):
            if key != ".":
                px[left + x, top + y] = colours[key] + (255,)


def draw(emblem):
    img = Image.new("RGBA", (N, N), (0, 0, 0, 0))
    px = img.load()
    for part in (wings(), antenna(), body()):
        for (x, y), colour in part.items():
            if 0 <= x < N and 0 <= y < N:
                px[x, y] = px[N - 1 - x, y] = colour + (255,)
    if emblem == "sword":
        stamp(px, SWORD, 28, 14, COLOURS)
        stamp(px, HILT, 24, 38, COLOURS)
    else:
        stamp(px, SKULL, 22, 21, COLOURS | BONE)
    return img.resize((256, 256), Image.NEAREST)


for mod, emblem in [("papillon_combat", "sword"), ("papillon_kill", "skull")]:
    draw(emblem).save(ROOT / mod / "icon.png", optimize=True)
