#!/usr/bin/env python3
"""Writes the advancements and the texts. Run after a change here."""
import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
ID = "natural_disasters"
# kind: names, advice, icon, advancement titles
KINDS = {
    "tornado": ("Tornado", "Tornade", "Get underground!", "Mets-toi sous terre !", "wind_charge", "Not in Kansas Anymore", "Emporté par le vent"),
    "meteors": ("Meteor shower", "Pluie de météorites", "Find a roof of stone!", "Trouve un toit en pierre !", "magma_block", "Wish Upon a Rock", "Fais un vœu"),
    "earthquake": ("Earthquake", "Tremblement de terre", "Leave the caves, watch the ground!", "Quitte les grottes, regarde le sol !", "cracked_stone_bricks", "Shaken, Not Stirred", "Bien secoué"),
    "volcano": ("Volcano", "Volcan", "Stay far from the smoke!", "Reste loin de la fumée !", "lava_bucket", "A Mountain Is Born", "Une montagne est née"),
    "blood_moon": ("Blood moon", "Lune de sang", "The dead are restless. Survive until dawn!", "Les morts s'agitent. Survis jusqu'à l'aube !", "redstone_block", "Red Dawn", "Aube rouge"),
    "superstorm": ("Superstorm", "Tempête géante", "Stay away from trees and hills!", "Éloigne-toi des arbres et des collines !", "lightning_rod", "Eye of the Storm", "L'œil du cyclone"),
    "blizzard": ("Blizzard", "Blizzard", "Find a roof and a fire!", "Trouve un toit et un feu !", "powder_snow_bucket", "Winter Has Come", "L'hiver est là"),
}
WAYS = {"east": "est", "south_east": "sud-est", "south": "sud", "south_west": "sud-ouest", "west": "ouest", "north_west": "nord-ouest", "north": "nord", "north_east": "nord-est"}
TEXTS = {
    f"{ID}.in": ("%s in %s s", "%s dans %s s"),
    f"{ID}.at": ("%s: %s m, %s", "%s : %s m, %s"),
    f"{ID}.survived": ("It is over. You survived!", "C'est fini. Tu as survécu !"),
    f"{ID}.survived.dawn": ("Dawn breaks. You survived the blood moon!", "L'aube se lève. Tu as survécu à la lune de sang !"),
    f"{ID}.setting.shake": ("Camera shake (%)", "Tremblement de la caméra (%)"),
    f"{ID}.setting.shake.tooltip": ("How hard the ground shakes for you. 0 for none", "La force des secousses à l'écran. 0 pour aucune"),
    f"{ID}.setting.sound": ("Wind and rumble", "Vent et grondements"),
    f"{ID}.setting.sound.tooltip": ("The sounds of this mod: the wind, the volcano and the meteors", "Les sons de ce mod : le vent, le volcan et les météorites"),
    f"gamerule.category.{ID}.{ID}": ("Natural Disasters", "Catastrophes naturelles"),
    f"gamerule.{ID}.days_between_disasters": ("Days between two disasters", "Jours entre deux catastrophes"),
    f"gamerule.{ID}.days_between_disasters.description": ("On average. 0 for only those of the command", "En moyenne. 0 pour seulement celles de la commande"),
    f"gamerule.{ID}.disasters_change_blocks": ("Disasters change blocks", "Les catastrophes modifient les blocs"),
    f"gamerule.{ID}.disasters_change_blocks.description": ("Off: nothing is torn, cracked or buried, and no volcano grows", "Désactivé : rien n'est arraché, fissuré ou enseveli, et aucun volcan ne pousse"),
}


def write(path, data):
    path = ROOT / path
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def advancement(icon, name, parent, frame="goal"):
    made = {"display": {"icon": {"id": f"minecraft:{icon}"}, "title": {"translate": f"advancements.{ID}.{name}.title"}, "description": {"translate": f"advancements.{ID}.{name}.description"}, "frame": frame},
            "criteria": {"done": {"trigger": "minecraft:impossible"}}}
    if parent:
        made["parent"] = f"{ID}:{parent}"
    else:
        made["display"]["background"] = "minecraft:block/deepslate_tiles"
    write(f"data/{ID}/advancement/{name}.json", made)


def main():
    en, fr = {}, {}
    advancement("spyglass", "root", None, "task")
    TEXTS[f"advancements.{ID}.root.title"] = ("Natural Disasters", "Catastrophes naturelles")
    TEXTS[f"advancements.{ID}.root.description"] = ("Survive a disaster", "Survivre à une catastrophe")
    for kind, (name, nom, advice, conseil, icon, title, titre) in KINDS.items():
        advancement(icon, kind, "root")
        TEXTS[f"{ID}.kind.{kind}"] = (name, nom)
        TEXTS[f"{ID}.advice.{kind}"] = (advice, conseil)
        TEXTS[f"advancements.{ID}.{kind}.title"] = (title, titre)
        TEXTS[f"advancements.{ID}.{kind}.description"] = (f"Survive this disaster: {name.lower()}", f"Survivre à cette catastrophe : {nom.lower()}")
    for way, voie in WAYS.items():
        TEXTS[f"{ID}.way.{way}"] = (way.replace("_", "-"), voie)
    for key, (a, b) in TEXTS.items():
        en[key], fr[key] = a, b
    write(f"assets/{ID}/lang/en_us.json", en)
    write(f"assets/{ID}/lang/fr_fr.json", fr)


if __name__ == "__main__":
    main()
