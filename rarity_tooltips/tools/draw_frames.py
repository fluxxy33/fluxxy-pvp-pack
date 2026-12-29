"""Draws the tooltip frames, one per colour of src/rules.rs: python3 tools/draw_frames.py"""
import json
import pathlib
import re

from PIL import Image

here = pathlib.Path(__file__).resolve().parent.parent
out = here / "assets/rarity_tooltips/textures/gui/sprites/tooltip"
rules = (here / "src/rules.rs").read_text()


def bright(color):
    """As src/rules.rs has it."""
    parts = [color >> 16, color >> 8 & 255, color & 255]
    lift = max(200 - max(parts), 0)
    return sum(part + lift << by for part, by in zip(parts, (16, 8, 0)))


colors = sorted({bright(int(c, 16)) for c in re.findall(r"0x([0-9A-F]{6})\b", rules[rules.index("const RARITY") : rules.index("#[cfg(test)]")].split("/// Lightened")[0])})
SIZE = 100
# As far in as the game draws its own box: what is outside is free for ornaments.
EDGE = 8
scaling = {"type": "nine_slice", "width": SIZE, "height": SIZE, "border": 16, "stretch_inner": True}
mcmeta = json.dumps({"gui": {"scaling": scaling}}, indent=2) + "\n"


def mix(a, b, t):
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


for color in colors:
    rgb = (color >> 16, color >> 8 & 255, color & 255)
    light, dark = mix(rgb, (255, 255, 255), 0.45), mix(rgb, (0, 0, 0), 0.5)
    ink = mix(rgb, (0, 0, 0), 0.85)
    back = Image.new("RGBA", (SIZE, SIZE))
    frame = Image.new("RGBA", (SIZE, SIZE))
    last = SIZE - 1
    for y in range(SIZE):
        for x in range(SIZE):
            edge = min(x, y, last - x, last - y)
            corner = min(x, last - x) == EDGE and min(y, last - y) == EDGE
            if edge >= EDGE and not corner:
                top = mix((14, 8, 18), rgb, 0.16)
                back.putpixel((x, y), (*mix(top, (10, 6, 14), y / last), 244))
            if edge == EDGE and not corner:
                frame.putpixel((x, y), (*ink, 255))
            if edge == EDGE + 1:
                frame.putpixel((x, y), (*mix(rgb, dark, y / last), 255))
    # The top left corner, from the box's corner; the others are its mirror images.
    marks = {}
    for i in range(7):
        marks[(i, -1)] = marks[(-1, i)] = ink
        marks[(i, 0)] = marks[(0, i)] = light if i < 4 else rgb
        marks[(i, 1)] = marks[(1, i)] = rgb if i < 5 else dark
    marks[(-1, -1)] = marks[(-2, 0)] = marks[(0, -2)] = ink
    marks[(-1, 0)] = marks[(0, -1)] = rgb
    marks[(0, 0)] = (255, 255, 255)
    marks[(1, 1)] = light
    marks[(3, 3)] = light
    marks[(7, 0)] = marks[(0, 7)] = ink
    for (dx, dy), paint in marks.items():
        x, y = EDGE + dx, EDGE + dy
        for at in ((x, y), (last - x, y), (x, last - y), (last - x, last - y)):
            frame.putpixel(at, (*paint, 255))
    for name, image in (("background", back), ("frame", frame)):
        file = out / f"{color:06x}_{name}.png"
        image.save(file, optimize=True)
        file.with_suffix(".png.mcmeta").write_text(mcmeta)
print(len(colors), "colours")
