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


GOLD = [(96, 54, 22), (150, 92, 30), (206, 138, 42), (244, 188, 72), (255, 226, 130), (255, 246, 200)]
STEEL = [(62, 82, 132), (104, 134, 186), (152, 186, 226), (200, 226, 248), (236, 247, 255), (255, 255, 255)]
PAPER = [(168, 150, 130), (204, 188, 160), (228, 214, 186), (244, 234, 210), (252, 246, 228), (255, 252, 240)]
IVORY = [(96, 104, 142), (146, 156, 190), (190, 200, 222), (220, 228, 240), (240, 245, 251), (255, 255, 255)]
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


def big_skull():
    cells = {}
    mid = 59.5
    for x in range(N):
        for y in range(4, 117):
            dx = abs(x - mid)
            dome = (dx / 55) ** 2.2 + (abs(y - 50) / 46) ** 2.2
            cheek = (dx / 44) ** 3 + (abs(y - 76) / 24) ** 3
            jaw = dx < 29 - max(0, y - 108) * 0.7 and 84 < y < 115
            if not (dome < 1 or cheek < 1 or jaw):
                continue
            light = 1.0 - 0.45 * (math.hypot(x - 40, y - 26) / 78) ** 1.6
            if dome >= 1 and not jaw:
                light -= 0.12
            if jaw and y > 92:
                light -= 0.06
            colour = shade(IVORY, light, x, y)
            # Eyes: dark holes with a cold light in them.
            ex, ey = dx - 27, y - 79
            eye = (abs(ex) / 13.5) ** 2.4 + (abs(ey + ex * 0.14) / 10.5) ** 2.4
            if eye < 1.32:
                colour = IVORY[1]
            if eye < 1:
                glow = math.hypot(ex + 1, ey - 0.5)
                colour = INK if glow > 7.4 else (16, 48, 124) if glow > 5.6 else BLUE if glow > 3.8 else SKY
                colour = (240, 250, 255) if glow < 2 else colour
            nose = 82 < y < 95 and dx < (y - 81) * 0.52 and not (y > 91 and dx < 1.4)
            if nose:
                colour = INK
            # Teeth.
            if 98 < y < 115 and jaw:
                if dx % 8 < 1 and y > 100 or y in (99, 100):
                    colour = INK if y > 100 else IVORY[1]
                elif dx % 8 > 6.5 or y > 112:
                    colour = IVORY[2]
                else:
                    colour = IVORY[5] if y < 107 else IVORY[4]
            cells[x, y] = colour
    # A crack down each side of the dome.
    for x, y in [(12, 48), (13, 49), (14, 50), (14, 51), (15, 52), (16, 53), (16, 54), (15, 55), (16, 56), (17, 57), (17, 58),
                 (18, 59), (17, 53), (18, 52), (104, 40), (103, 41), (102, 42), (102, 43), (101, 44), (102, 45), (101, 46)]:
        cells[x, y] = IVORY[0]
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
        ("kill", big_skull(), skull(), (28, 8), False),
    ]:
        icon(back, sign, at, middle).save(TOOLS.parent / f"papillon_{mod}" / "icon.png", optimize=True)


if __name__ == "__main__":
    main()
