#!/usr/bin/env python3
"""Writes the pack: leaves keep the textures of whatever pack is on, and grow tufts on their edges.

python3 build.py [file]   makes it, Bushy-Leaves.zip here without a name
"""
import json
import pathlib
import sys
import zipfile

# Raising it and running the papillon workflow by hand publishes it.
VERSION = "1.0.0"
HERE = pathlib.Path(__file__).parent
TINTED = "acacia birch cherry dark_oak jungle mangrove oak pale_oak spruce".split()
PLAIN = "azalea flowering_azalea orange_poplar red_poplar yellow_poplar".split()
# How far tufts reach from the middle of a block, and where they start: its faces are 8 from there.
REACH, START = (15.5, 13.5), 8


def cube(tint):
    sides = ("down", "up", "north", "south", "west", "east")
    faces = {s: {"uv": [0, 0, 16, 16], "texture": "#all", "cullface": s} | tint for s in sides}
    return {"from": [0, 0, 0], "to": [16, 16, 16], "faces": faces}


def tufts(tint):
    """A leafy strip on each of the block's twelve edges, seen from both sides."""
    # For a turn about each axis: the axis a strip reaches along and the one it is thin in.
    for axis, along, thin in (("y", "x", "z"), ("x", "z", "y"), ("z", "y", "x")):
        for side in (-1, 1):
            # One of a pair is longer, so the outline is ragged.
            for angle, reach in ((22.5, REACH[side > 0]), (-22.5, REACH[side < 0])):
                width = reach - START
                near, far, cut = (-reach, -START, 0) if side < 0 else (START, reach, 16 - width)
                box = {along: (8 + near, 8 + far), thin: (8, 8), axis: (1, 15)}
                faces = {"z": ("north", "south"), "y": ("up", "down"), "x": ("west", "east")}[thin]
                uv = [cut, 1, cut + width, 15] if along == "x" else [1, cut, 15, cut + width]
                yield {
                    "from": [box[a][0] for a in "xyz"],
                    "to": [box[a][1] for a in "xyz"],
                    "rotation": {"origin": [8, 8, 8], "axis": axis, "angle": angle},
                    "shade_direction_override": "up",
                    "faces": {f: {"uv": uv, "texture": "#all"} | tint for f in faces},
                }


def model(tint):
    elements = [cube(tint), *tufts(tint)]
    return {"parent": "minecraft:block/block", "textures": {"particle": "#all"}, "elements": elements}


def files():
    about = {"text": "Leaves with volume, with any texture pack"}
    yield "pack.mcmeta", {"pack": {"description": about, "min_format": 65, "max_format": 9999}}
    models = "assets/minecraft/models/block"
    yield f"{models}/leaves.json", model({"tintindex": 0})
    yield "assets/bushy_leaves/models/block/plain.json", model({})
    for wood in PLAIN:
        textures = {"all": f"minecraft:block/{wood}_leaves"}
        parent = "bushy_leaves:block/plain"
        yield f"{models}/{wood}_leaves.json", {"parent": parent, "textures": textures}
    # Turned four ways, no two neighbours look the same.
    for wood in TINTED + PLAIN:
        turns = [{"model": f"minecraft:block/{wood}_leaves", "y": y} for y in (0, 90, 180, 270)]
        yield f"assets/minecraft/blockstates/{wood}_leaves.json", {"variants": {"": turns}}


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else "Bushy-Leaves.zip"
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as pack:
        def add(name, data):
            # The same date every time: the same sources make the same file.
            pack.writestr(zipfile.ZipInfo(name, (2026, 1, 1, 0, 0, 0)), data, zipfile.ZIP_DEFLATED)

        for name, content in files():
            add(name, json.dumps(content, separators=(",", ":")))
        add("pack.png", (HERE / "icon.png").read_bytes())
        add("LICENSE", (HERE / "LICENSE").read_bytes())
    print(out, VERSION)


if __name__ == "__main__":
    main()
