# Papillon Aircraft

A Horizon mod (WebAssembly) with a **biplane** you craft, park and really fly.

- **Craft it**: three wool on top, a furnace between two iron ingots, three planks below. It is in the creative
  inventory too, with the tools.
- **Right click the ground** to set it down, **right click the plane** to sit in it, hit it to take it back.
- **Fly**: forward for more throttle, back for less (and to brake on the ground), look where you want to go. The throttle
  stays where you leave it. Sneak to get off.
- **Take off** needs a run of about ten blocks. Too slow in the air, the wings stall and the nose drops: dive a little to
  get your speed back. A dive gains speed, a climb costs it.
- **Land** slowly and nearly level. A wall or a hard landing wrecks the plane: it hurts, and the plane drops as its item.

The propeller, the engine's sound and the plane's lean follow the flight, and other players with the mod see them too.
**Options > Mods > Papillon Aircraft > Config** turns the engine's sound off.

**Discord:** https://discord.com/invite/K5HhUzF38W

## Multiplayer

It works where the **server** has the mod: single player, LAN worlds, and servers that install it. It registers no item of
its own (the item is a vanilla minecart with this mod's data), so with the mod installed you still join servers that don't
have it; there it does nothing. A player without the mod sees no plane and can't fly one.

## Limits

One seat and no fuel yet. The wings pass through blocks: only the pilot and the hull around them collide.

## Own work

Mods with aircraft exist for Java Edition (Immersive Aircraft among them). This one shares the idea and nothing else: its
code, flight model, 3D model, textures and texts are its own (`tools/draw_art.py` draws them), and it was written without
looking at theirs. The sounds are the game's.

## Build

With [`cargo horizon-mod`](https://github.com/horizon-rust/horizon/tree/main/docs/modding):

```sh
cargo test
cargo horizon-mod build --wasm   # target/horizon-mod/papillon_aircraft.hmod
```

MIT, see [LICENSE](LICENSE).
