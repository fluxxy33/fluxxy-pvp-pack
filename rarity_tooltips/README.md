# Rarity Tooltips & Item Borders

**Your inventory, sorted by a glance.** Every item's rarity colours its slot and draws a frame round its tooltip.

- **Tooltips** get an ornate frame in the item's colour; common items keep the game's.
- **Slots** get a coloured border, a soft glow or both, in every inventory, chest and in the hotbar.
- **Enchantments count:** the more levels an item has, the finer its colour, up to gold for the best.
- **Always the same:** the same item with the same enchantments has the same colour, whatever it is called. A setting lets server names choose instead.
- **Valuables too:** diamonds, netherite, emeralds and gold stand out though the game calls them common.
- **Settings:** tooltips, slots (border, glow, both or off), the hotbar and valuables, each on its own.

**Multiplayer:** it works on any server, and only changes your own screen: nothing is sent. Some servers disallow mods of any kind:
check their rules first.

An original mod: its code and art are its own. A WebAssembly mod: install it from the launcher's Mods page, with nothing to build.

## Build

```sh
cargo horizon-mod build --wasm
```
