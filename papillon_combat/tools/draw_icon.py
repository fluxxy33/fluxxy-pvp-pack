"""Papillon Combat's icon, drawn by this script alone: a butterfly whose body is a sword.

Usage: python3 tools/draw_icon.py   (from the mod's folder; needs Pillow)
"""
import math

from PIL import Image

N = 32
EDGE, DARK, MID, LIGHT, SPOT = (62, 14, 24), (158, 36, 48), (216, 68, 66), (255, 150, 120), (255, 214, 96)
OUTLINE, STEEL, SHINE, GOLD, GRIP = (30, 26, 44), (176, 196, 216), (240, 248, 255), (236, 184, 72), (104, 64, 40)

# The right wings, as ellipses: centre, radii, tilt in degrees. The left ones mirror them.
WINGS = [((23.5, 10.5), (8.4, 6.0), -38), ((22.0, 21.5), (6.2, 5.0), 42)]


def wing(x, y):
    """How far (x, y) is into a right wing: 0 at its middle, 1 at its edge; the nearest wing's."""
    best = 9.0
    for (cx, cy), (rx, ry), tilt in WINGS:
        a = math.radians(tilt)
        dx, dy = x - cx, y - cy
        u, v = dx * math.cos(a) + dy * math.sin(a), -dx * math.sin(a) + dy * math.cos(a)
        best = min(best, math.hypot(u / rx, v / ry))
    return best


def main():
    img = Image.new("RGBA", (N, N), (0, 0, 0, 0))
    px = img.load()
    for y in range(N):
        for x in range(N):
            cx = x + 0.5
            d = wing(cx if cx > 16 else N - cx, y + 0.5)
            if d <= 1.0:
                shade = EDGE if d > 0.84 else DARK if d > 0.64 else MID if d > 0.34 else LIGHT
                px[x, y] = shade + (255,)
    for x, y in [(27, 7), (28, 7), (27, 8), (24, 24), (24, 25)]:
        for at in (x, N - 1 - x):
            px[at, y] = SPOT + (255,)

    # The sword, point up: outline first, then what is inside it. Half widths by row.
    rows = [(y, 1 if y < 4 else 2, None) for y in range(3, 21)]
    rows += [(y, 5, GOLD) for y in (21, 22)] + [(y, 1, GRIP) for y in range(23, 28)] + [(y, 2, GOLD) for y in (28, 29)]
    for y, half, _ in rows:
        for x in range(16 - half - 1, 16 + half + 1):
            for at in (y - 1, y, y + 1):
                px[x, at] = OUTLINE + (255,)
    for y, half, colour in rows:
        for x in range(16 - half, 16 + half):
            px[x, y] = (colour or (SHINE if x < 16 else STEEL)) + (255,)
    img.resize((256, 256), Image.NEAREST).save("icon.png", optimize=True)


main()
