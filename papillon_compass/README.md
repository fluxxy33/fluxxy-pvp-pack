# Papillon Compass

A Horizon mod (WebAssembly) with one compass that finds the nearest **biome** or **structure** of your choice.

- **Craft it**: a compass with an amethyst shard on each of its four sides.
- **Right click** with it: a list opens with the biomes and the structures the dimension can have, in two tabs, with a
  search field. Click one, or press Enter for the first match.
- **Follow the needle**: it points to the place found. Its name and distance show above the hotbar while you hold the
  compass (**Options > Mods > Papillon Compass > Config** turns that off). The target stays in the item: it survives a
  restart, and each compass has its own.

It works in the Overworld, the Nether and the End, and with the biomes and structures data packs and other mods add.

**Discord:** https://discord.com/invite/K5HhUzF38W

## How far it looks

Biomes: 6,400 blocks around you. Structures: about 10,000 blocks, on the grid each structure is placed on; strongholds
at any distance. The search is spread over the ticks, so the server doesn't freeze: a far or rare one can take up to a minute.
If nothing is found, it says so and the compass keeps its old target.

## Multiplayer

The server does the search, so the compass works where the **server** has the mod: single player, LAN worlds, and servers
that install it. It registers no item of its own (it is a vanilla compass with this mod's data), so with the mod
installed you still join servers that don't have it; there it does nothing. A player without the mod can hold such a
compass and follow it, but not choose where it points. Finding structures is an advantage: hosts who don't want it leave
the mod out, or take its recipe out with a data pack.

## Own work

Compasses that find biomes or structures exist for Java Edition (Nature's Compass, Explorer's Compass). This one shares
the idea and nothing else: its code, texts, textures and icon are its own (`tools/draw_art.py` draws the compass), and it
was written without looking at theirs.

## Build

With [`cargo horizon-mod`](https://github.com/horizon-rust/horizon/tree/main/docs/modding):

```sh
cargo test
cargo horizon-mod build --wasm   # target/horizon-mod/papillon_compass.hmod
```

MIT, see [LICENSE](LICENSE).
