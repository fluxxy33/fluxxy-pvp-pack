"""Adds a [[versions]] block on top of a horizon-mods registry entry.

Usage: registry_entry.py <mods/ID.toml> <version> <file> <sha256> <minisig> <changelog> <game>
"""
import datetime
import sys

path, version, file, sha256, minisig, changelog, game = sys.argv[1:8]
signature = open(minisig, encoding="utf-8").read().strip()
entry = f'''[[versions]]
version = "{version}"
published = "{datetime.date.today().isoformat()}"
game = "{game}"
file = "{file}"
sha256 = "{sha256}"
signature = """
{signature}"""
changelog = "{changelog}"

'''
text = open(path, encoding="utf-8").read()
if f'version = "{version}"' in text:
    sys.exit(f"{path} already lists {version}")
# A mod's first version goes at the end.
at = text.find("[[versions]]")
at = len(text) if at < 0 else at
open(path, "w", encoding="utf-8").write(text[:at] + entry + text[at:])
