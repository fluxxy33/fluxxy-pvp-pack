"""Prints the link that opens a Papillon mod's registry pull request, filled in.

Usage: registry_pr.py <id> <Add|Update> <version> <file> <branch> <note>
"""
import sys
import urllib.parse

mod, verb, version, file, branch, note = sys.argv[1:7]
kind = "new mod" if verb == "Add" else f"update to {version}"
origin = (
    "It is a Rust rewrite of End Awakening, my own Java mod: nobody else's work is in it. A native mod: "
    f"the build proof is in https://github.com/fluxxy33/fluxxy-pvp-pack/blob/papillon/{mod}/VALIDATION.md and in the "
    "runs of https://github.com/fluxxy33/fluxxy-pvp-pack/actions/workflows/papillon.yml."
    if mod == "papillon_end"
    else "It is not a port: an original mod that shares only its idea with Java mods and copies nothing of theirs "
    "(no source, textures, models, sounds, icons or language text)."
)
body = f"""**Project:** {mod}, {kind}

**File:** https://github.com/fluxxy33/fluxxy-pvp-pack/releases/download/{mod}-{version}/{file}

- [x] I made it, or I am allowed to publish it, under the licence the entry names.
- [x] If it ports or translates another mod, the original's licence allows it (or its authors agreed), and my page credits and links the original.
- [x] It has no code, assets or data from Minecraft, Mojang or Microsoft, and nothing that harms players.
- [x] I read and accept the [mod policy](https://github.com/horizon-rust/horizon-mods/blob/main/MOD-POLICY.md): I am this project's author or publisher and responsible for it; the Horizon project is not.
- [x] The `source` link has the code this file was built from.
- [x] I ran `cargo horizon-mod check <file>` and it passed.

{origin}

{note}"""
query = urllib.parse.urlencode({"expand": 1, "title": f"{verb} {mod} {version}", "body": body}, quote_via=urllib.parse.quote)
print(f"https://github.com/horizon-rust/horizon-mods/compare/main...fluxxy33:horizon-mods:{branch}?{query}")
