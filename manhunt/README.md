# Manhunt

**Kill the dragon before they kill you.** One player runs, the others hunt them with a compass that points at the runner.

- **With friends:** click [Play with friends] in the chat. The runner gets a head start while the hunters wait in the dark, then the hunt is on.
- **Or alone:** click [Play alone], and the game sends players of its own after you. They run, dig through your walls, climb up to you, and get better gear as the hunt goes on.
- **A compass that tells you more:** how far the runner is, and where they left through a portal.
- **Tension:** a timer at the top, and the runner hears their heart when a hunter is near.
- **Caught runners join the hunters,** so nobody waits. Several can run at once.

**Your rules:** head start, lives, how many hunters the game plays (up to 10, with friends too), whether they dig, and a time to survive instead of the dragon for a short game.

`/manhunt runner <player>` and `/manhunt hunter <player>` choose the sides, `/manhunt stop` ends it. Alone you choose how many come: `/manhunt solo 5`. In English and French.

**Multiplayer:** only the host needs the mod; everyone else can join without it.

Its code and art are its own. A WebAssembly mod: install it from the launcher's Mods page, with nothing to build.

## Build

```sh
cargo horizon-mod build --wasm
```
