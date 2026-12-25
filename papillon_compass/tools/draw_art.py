"""Papillon Compass's art, drawn by this script alone: 32 item frames, their models and the icon.

A butterfly whose body is a compass dial; the needle turns by 1/32 of a turn a frame.
Usage: python3 tools/draw_art.py   (from the mod's folder; needs Pillow)
"""
import json
import math
from pathlib import Path

from PIL import Image

N = 32
FRAMES = 32
ROOT = Path("assets/papillon_compass")
EDGE, DARK, MID, LIGHT, SPOT = (38, 18, 62), (98, 52, 168), (142, 91, 214), (190, 148, 245), (255, 196, 84)
RIM, RIM_LIGHT, FACE, FACE_LIGHT = (196, 142, 48), (250, 208, 110), (30, 24, 48), (48, 40, 74)
NEEDLE, TAIL, HUB = (255, 92, 92), (225, 230, 245), (255, 240, 200)

# The right wings, as ellipses: centre, radii, tilt in degrees. The left ones mirror them.
WINGS = [((23.0, 9.5), (8.2, 6.2), -38), ((22.5, 22.5), (6.6, 5.6), 40)]


def wing(x, y):
    """How far (x, y) is into a right wing: 0 at its middle, 1 at its edge; the nearest wing's."""
    best = 9.0
    for (cx, cy), (rx, ry), tilt in WINGS:
        a = math.radians(tilt)
        dx, dy = x - cx, y - cy
        u, v = dx * math.cos(a) + dy * math.sin(a), -dx * math.sin(a) + dy * math.cos(a)
        best = min(best, math.hypot(u / rx, v / ry))
    return best


def body():
    img = Image.new("RGBA", (N, N), (0, 0, 0, 0))
    px = img.load()
    for y in range(N):
        for x in range(N):
            cx, cy = x + 0.5, y + 0.5
            d = wing(cx if cx > 16 else 32 - cx, cy)
            if d <= 1.0:
                shade = EDGE if d > 0.84 else DARK if d > 0.66 else MID if d > 0.34 else LIGHT
                px[x, y] = shade + (255,)
    # A gold spot near the tip of each wing.
    for x, y in [(26, 6), (27, 6), (26, 7), (25, 25), (25, 26)]:
        for at in (x, N - 1 - x):
            px[at, y] = SPOT + (255,)
    # Antennae.
    for x, y in [(13, 6), (12, 5), (11, 4), (11, 3), (10, 2)]:
        for at in (x, N - 1 - x):
            px[at, y] = EDGE + (255,)
    # The dial: a gold rim lit from the top left, a dark face.
    for y in range(N):
        for x in range(N):
            dx, dy = x + 0.5 - 16, y + 0.5 - 16
            r = math.hypot(dx, dy)
            if r <= 9.6:
                if r > 8.5:
                    c = EDGE
                elif r > 6.9:
                    c = RIM_LIGHT if dx + dy < -2 else RIM
                else:
                    c = FACE_LIGHT if dx + dy < -4 else FACE
                px[x, y] = c + (255,)
    return img


def frame(i):
    """Frame i's needle: `minecraft:compass` counts turns clockwise with 0 pointing up the icon."""
    img = body()
    px = img.load()
    a = 2 * math.pi * i / FRAMES
    ux, uy = math.sin(a), -math.cos(a)
    for y in range(N):
        for x in range(N):
            dx, dy = x + 0.5 - 16, y + 0.5 - 16
            along, across = dx * ux + dy * uy, abs(dx * uy - dy * ux)
            if across <= 1.35 * (1 - abs(along) / 8.2) + 0.35 and abs(along) <= 6.3:
                px[x, y] = (NEEDLE if along > 0 else TAIL) + (255,)
    for x in (15, 16):
        for y in (15, 16):
            px[x, y] = HUB + (255,)
    return img


def write(path, value):
    path.write_text(json.dumps(value, indent=2) + "\n", encoding="utf-8")


def main():
    for i in range(FRAMES):
        name = f"papillon_compass_{i:02}"
        frame(i).save(ROOT / f"textures/item/{name}.png", optimize=True)
        layers = {"layer0": f"papillon_compass:item/{name}"}
        write(ROOT / f"models/item/{name}.json", {"parent": "minecraft:item/generated", "textures": layers})

    def model(i):
        return {"type": "minecraft:model", "model": f"papillon_compass:item/papillon_compass_{i % FRAMES:02}"}

    # Half a frame either side of a frame's own angle shows it, as frame 0 does around a whole turn.
    entries = [{"threshold": 0.0, "model": model(0)}]
    entries += [{"threshold": i - 0.5, "model": model(i)} for i in range(1, FRAMES + 1)]
    needle = {
        "type": "minecraft:range_dispatch",
        "property": "minecraft:compass",
        "target": "lodestone",
        "scale": float(FRAMES),
        "entries": entries,
    }
    write(ROOT / "items/papillon_compass.json", {
        "model": {
            "type": "minecraft:condition",
            "property": "minecraft:has_component",
            "component": "minecraft:lodestone_tracker",
            "on_true": needle,
            "on_false": model(4),
        },
    })
    frame(4).resize((256, 256), Image.NEAREST).save("icon.png", optimize=True)


main()
