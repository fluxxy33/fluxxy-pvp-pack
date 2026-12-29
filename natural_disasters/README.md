# Natural Disasters

**The weather is out to get you.** Seven disasters, each announced before it strikes, so you have time to run, dig or stand and film.

- **Tornado:** a turning funnel that tears up the ground and lifts animals, mobs and you.
- **Meteor shower:** fireballs cross the sky and leave burning craters, with ore in them.
- **Earthquake:** the ground shakes and splits open.
- **Volcano:** a mountain grows, smokes and spits lava. It stays there when it is over.
- **Blood moon:** a red night with far more monsters, stronger ones too.
- **Superstorm** and **blizzard:** lightning, gusts that push you, snow that buries and freezes.

**Your rules:** `natural_disasters:days_between_disasters` (3 on average, 0 for never) and `natural_disasters:disasters_change_blocks` to spare your builds. `/disaster start tornado` for one now, `/disaster stop` to end it. Camera shake and sounds are in the settings.

In English and French.

**Multiplayer:** only the world's host needs it. Friends without the mod can still join, and see vanilla effects instead of the funnel and the fireballs. On a server, the server must have it.

An original mod: its code, art and sounds are its own. A WebAssembly mod: install it from the launcher's Mods page, with nothing to build.

## Build

```sh
cargo horizon-mod build --wasm
```
