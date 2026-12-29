#!/usr/bin/env python3
"""Writes the recipes, the items' models and pictures, and the texts. Run after a change here."""
import json
import pathlib

from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parent.parent
ID = "grappling_hooks"
# hook: names, reach, uses, (dark, base, light), recipe: metal, middle
HOOKS = {
    "iron_hook": ("Iron Grappling Hook", "Grappin en fer", 28, 400, ("5e5e5e", "a8a8a8", "f0f0f0"), "minecraft:iron_ingot", "minecraft:tripwire_hook"),
    "golden_hook": ("Golden Grappling Hook", "Grappin en or", 32, 150, ("9c5c0c", "f0b82a", "fff6a0"), "minecraft:gold_ingot", "minecraft:tripwire_hook"),
    "diamond_hook": ("Diamond Grappling Hook", "Grappin en diamant", 48, 1600, ("12706a", "3fcfc4", "c8fffa"), "minecraft:diamond", "minecraft:tripwire_hook"),
    "netherite_hook": ("Netherite Grappling Hook", "Grappin en netherite", 72, 3200, ("231f22", "554b50", "8f8288"), "minecraft:diamond", "minecraft:netherite_ingot"),
}
# d, b, l: the metal; r, R: the rope.
ART = [
    "..........dd....",
    ".........dlbd...",
    "....dd...dbbd...",
    "...dlbd...dbd...",
    "...dbbdd.dbd....",
    "....ddbbdbdddd..",
    "......dblbbbbld.",
    ".......dbbdddbd.",
    "......dbd.d..dd.",
    ".....Rbd........",
    "...rRr.d........",
    "..R.r.R.........",
    ".r.r.r.r........",
    ".R.R.R.R........",
    ".r.r.r.r........",
    "..R.r.R.........",
]
ROPE = {"r": "8a6a44", "R": "5f4629"}


def rgb(color):
    return tuple(int(color[i : i + 2], 16) for i in (0, 2, 4)) + (255,)


def write(path, data):
    path = ROOT / path
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def main():
    en, fr = {}, {}
    for hook, (name, nom, reach, uses, colors, metal, middle) in HOOKS.items():
        paint = dict(zip("dbl", colors)) | ROPE
        image = Image.new("RGBA", (16, 16))
        for y, row in enumerate(ART):
            for x, c in enumerate(row):
                if c != ".":
                    image.putpixel((x, y), rgb(paint[c]))
        out = ROOT / f"assets/{ID}/textures/item/{hook}.png"
        out.parent.mkdir(parents=True, exist_ok=True)
        image.save(out, optimize=True)
        write(f"assets/{ID}/models/item/{hook}.json", {"parent": "minecraft:item/handheld", "textures": {"layer0": f"{ID}:item/{hook}"}})
        write(f"assets/{ID}/items/{hook}.json", {"model": {"type": "minecraft:model", "model": f"{ID}:item/{hook}"}})
        lore = [{"translate": f"{ID}.lore.{key}", "color": "gray", "italic": False} for key in (hook, "keys")]
        write(f"data/{ID}/recipe/{hook}.json", {
            "type": "minecraft:crafting_shaped", "category": "equipment",
            "key": {"#": metal, "o": middle, "s": "minecraft:string", "l": "minecraft:lead"},
            "pattern": ["#o#", " # ", "sls"],
            "result": {"id": "minecraft:warped_fungus_on_a_stick", "count": 1, "components": {
                "minecraft:custom_data": {ID: {"hook": hook}},
                "minecraft:item_name": {"translate": f"{ID}.item.{hook}", "fallback": name},
                "minecraft:item_model": f"{ID}:{hook}",
                "minecraft:max_damage": uses,
                "minecraft:lore": lore,
            }},
        })
        en[f"{ID}.item.{hook}"], fr[f"{ID}.item.{hook}"] = name, nom
        en[f"{ID}.lore.{hook}"], fr[f"{ID}.lore.{hook}"] = f"Reaches {reach} blocks", f"Portée : {reach} blocs"
    for key, (a, b) in {
        "lore.keys": ("Right click to throw and to let go", "Clic droit pour lancer et pour lâcher"),
        "hud.keys": ("%1$s: reel in   %2$s: let out   %3$s: let go", "%1$s : remonter   %2$s : descendre   %3$s : lâcher"),
        "setting.tug": ("Tug when the hook bites", "Élan quand le grappin s'accroche"),
        "setting.tug.tooltip": ("A pull towards the hook as it catches, to start the swing", "Une traction vers le grappin quand il s'accroche, pour lancer le balancier"),
        "setting.aim": ("Show what is in reach", "Montrer ce qui est à portée"),
        "setting.aim.tooltip": ("Marks around the crosshair turn blue when the hook would catch", "Des repères autour du viseur bleuissent quand le grappin s'accrocherait"),
        "setting.sound": ("Sounds of your hook", "Sons de ton grappin"),
        "setting.sound.tooltip": ("The throw, the catch and the reel", "Le lancer, l'accroche et le treuil"),
    }.items():
        en[f"{ID}.{key}"], fr[f"{ID}.{key}"] = a, b
    for key, (a, b) in {
        f"gamerule.category.{ID}.{ID}": ("Grappling Hooks", "Grappins"),
        f"gamerule.{ID}.falls_hurt_after_a_swing": ("Falls hurt after a swing", "Les chutes blessent après un balancier"),
        f"gamerule.{ID}.falls_hurt_after_a_swing.description": ("Off: the first landing after letting go is safe", "Désactivé : le premier atterrissage après avoir lâché est sans danger"),
    }.items():
        en[key], fr[key] = a, b
    write(f"assets/{ID}/lang/en_us.json", en)
    write(f"assets/{ID}/lang/fr_fr.json", fr)


if __name__ == "__main__":
    main()
