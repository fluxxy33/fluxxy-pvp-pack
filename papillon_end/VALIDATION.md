# Validation

Built and tested on Linux x64 against the exact signed SDK that `[native]` in `horizon-mod.toml` pins (Nightly
2026-12-25, `0342a42`, Horizon Mixins `4b21053`):

```sh
cargo horizon-mod build                                        # compiles against that SDK, packs the .hmod
cargo test
cargo clippy --all-targets -- -D warnings
cargo horizon-mod check target/horizon-mod/papillon_end.hmod
```

The `papillon` workflow of this repository runs the build, the tests and the check again for every release, on a clean
machine; its [runs](https://github.com/fluxxy33/fluxxy-pvp-pack/actions/workflows/papillon.yml) are the build proof.

- The mod's code has no `unsafe`, no network, file or process access and no build script. Its only dependency is the
  SDK's `horizon-mod-api`.
- Textures, models and item sprites are drawn by the scripts in `tools/`, the boss sounds are synthesised, and
  `horizon-mods`' `texture_review.py` finds no match with Minecraft's textures. World generation names the game's own
  functions and reads them from the player's game.
- Seen in the game, in single player: the biomes, cities, towns, the six dungeons and their bosses attacking, the Dawn,
  the Codex. Not tried yet: a server with several players, Windows and macOS builds.
