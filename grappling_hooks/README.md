# Grappling Hooks

**Throw, bite, swing.** A rope with real physics: it keeps your speed, turns your fall into a swing and throws you out the other side.

- **Right click** to throw and to let go. **Jump** reels in, **sneak** lets out, your movement keys pump the swing.
- **Let go at the right moment** and you fly on with your speed. The first landing after a swing does not hurt.
- **Pull mobs and items** to you by hooking them.
- **Four hooks:** iron (28 blocks), golden (32, quick but soon worn), diamond (48) and netherite (72).
- **The crosshair** shows what is in reach, and how far.
- **Craft one:** a tripwire hook, a lead, two strings and three ingots or diamonds.

Settings for the tug, the crosshair and the sounds. Game rule `grappling_hooks:falls_hurt_after_a_swing` for a harder life. In English and French.

**Multiplayer:** only the world's host needs it. Friends without the mod can still join, but cannot swing. On a server, the server must have it.

An original mod: its code, art and sounds are its own. A WebAssembly mod: install it from the launcher's Mods page, with nothing to build.

## Build

```sh
cargo horizon-mod build --wasm
```
