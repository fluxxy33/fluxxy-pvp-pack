"""The mods' icons: the butterfly of Papillon Shaders' icon (same author) as it is, `papillon.png`,
with a small sign of each mod in the corner, clear of it.

Usage: python3 tools/draw_icons.py   (from anywhere; needs Pillow)
"""
import math
from pathlib import Path

from PIL import Image

TOOLS = Path(__file__).resolve().parent
# The icon's side, the butterfly's pixels and its corner, a sign's pixels.
SIDE, WING, AT, CELL = 320, 8, (32, 16), 4
INK = (8, 14, 40)
SKULL = [
    "......########......", "....##wwwwwwoo##....", "...#wwwwwwwooooo#...", "..#wwwwwwwoooooos#..",
    ".#wwwwwwwoooooooss#.", ".#wwwwwwooooooooss#.", "#wwwwwooooooooooosss"[:19] + "#", "#wwo####oooo####sss#",
    "#wo######oo######ss#", "#wo##ee##oo##ee##ss#", "#wo##eE##oo##eE##ss#", "#ooo####o##o####sss#",
    ".#oooooo####oooosss#"[:18] + "#.", "..##ooooo##ooooss##.", "....#ooooooooos#....", "....#o#oo#oo#os#....",
    "....#o#oo#oo#os#....", ".....#s#ss#ss##.....", "......########......",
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


for mod, sign in [("compass", compass()), ("combat", sword()), ("kill", skull())]:
    img = Image.new("RGBA", (SIDE, SIDE))
    butterfly = Image.open(TOOLS / "papillon.png")
    img.paste(butterfly.resize((butterfly.width * WING, butterfly.height * WING), Image.NEAREST), AT)
    right, low = max(x for x, _ in sign) + 1, max(y for _, y in sign) + 1
    for (x, y), colour in sign.items():
        left, top = SIDE - (right - x) * CELL, SIDE - (low - y) * CELL
        img.paste(colour + (255,), (left, top, left + CELL, top + CELL))
    img.save(TOOLS.parent / f"papillon_{mod}" / "icon.png", optimize=True)
