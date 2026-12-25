"""Papillon Kill's icon, drawn by this script alone: a butterfly with a skull for a body.

Usage: python3 tools/draw_icon.py   (from the mod's folder; needs Pillow)
"""
import math

from PIL import Image

N = 32
EDGE, DARK, MID, LIGHT, SPOT = (34, 18, 62), (84, 44, 150), (138, 84, 214), (200, 150, 255), (255, 236, 150)
OUTLINE, BONE, SHADE, EYE = (24, 20, 36), (240, 236, 226), (188, 180, 172), (150, 60, 230)
WINGS = [((24.0, 10.0), (8.0, 6.2), -38), ((22.8, 22.0), (6.4, 5.2), 42)]
SKULL = [
    "..########..",
    ".#oooooooo#.",
    "#oooooooooo#",
    "#oooooooooo#",
    "#oeeoooooes#",
    "#oeeooooees#",
    "#oeeooooees#",
    "#ooooeeoooo#",
    ".#ooooooos#.",
    "..#o#oo#s#..",
    "..#o#oo#s#..",
    "...######...",
]


def wing(x, y):
    """How far (x, y) is into a right wing: 0 at its middle, 1 at its edge; the nearest wing's."""
    best = 9.0
    for (cx, cy), (rx, ry), tilt in WINGS:
        a = math.radians(tilt)
        dx, dy = x - cx, y - cy
        best = min(best, math.hypot((dx * math.cos(a) + dy * math.sin(a)) / rx, (dy * math.cos(a) - dx * math.sin(a)) / ry))
    return best


def main():
    img = Image.new("RGBA", (N, N), (0, 0, 0, 0))
    px = img.load()
    for y in range(N):
        for x in range(N):
            cx = x + 0.5
            d = wing(cx if cx > 16 else N - cx, y + 0.5)
            if d <= 1.0:
                px[x, y] = (EDGE if d > 0.84 else DARK if d > 0.64 else MID if d > 0.34 else LIGHT) + (255,)
    for x, y in [(28, 6), (28, 7), (27, 6), (25, 25), (25, 26)]:
        for at in (x, N - 1 - x):
            px[at, y] = SPOT + (255,)
    colours = {"#": OUTLINE, "o": BONE, "s": SHADE, "e": EYE}
    for y, row in enumerate(SKULL):
        # Both halves from the left one: a skull is even.
        for x in range(6):
            if row[x] != ".":
                for at in (10 + x, 21 - x):
                    px[at, y + 10] = colours[row[x]] + (255,)
    img.resize((256, 256), Image.NEAREST).save("icon.png", optimize=True)


main()
