#!/usr/bin/env python3
"""Writes the language files from data/npcs_and_quests/texts.txt and tools/textes.txt. Run after a change there."""
import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
ID = "npcs_and_quests"
RULES = {
    "en_us": ("NPCs, Quests & Shops", "Characters settle in villages", "One moves in now and then, near players"),
    "fr_fr": ("PNJ, quêtes et boutiques", "Des personnages s'installent dans les villages", "Un de temps en temps, près des joueurs"),
}


def texts(path):
    lines = (ROOT / path).read_text(encoding="utf-8").splitlines()
    return dict(line.split(" = ", 1) for line in lines if line)


def main():
    english, french = texts("data/npcs_and_quests/texts.txt"), texts("tools/textes.txt")
    assert english.keys() == french.keys(), english.keys() ^ french.keys()
    for lang, lines in (("en_us", english), ("fr_fr", french)):
        category, rule, about = RULES[lang]
        out = {f"{ID}.{key}": line for key, line in lines.items()} | {
            f"gamerule.category.{ID}.{ID}": category,
            f"gamerule.{ID}.villages_get_characters": rule,
            f"gamerule.{ID}.villages_get_characters.description": about,
        }
        path = ROOT / f"assets/{ID}/lang/{lang}.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(out, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
