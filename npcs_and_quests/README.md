# NPCs, Quests & Shops

**Someone to talk to, at last.** Characters settle in villages on their own: a blacksmith short of coal, a hunter, a wizard, a cook with a very big pot.

- **Ten ready characters** with their words, their shop and their quests.
- **Quests** to bring, hunt, mine, travel or carry a word to someone, with rewards. `/quests` is your journal.
- **Shops** in a chest screen: click to buy, shift-click for several.
- **Make your own, in the game:** `/npc` opens the editor. Name, skin (any player's), pose, size, words, offers and quests, without a file to write. Sneak and right click one in creative mode to change it.
- **For servers and adventure maps:** quests can come back each day, and characters cannot be hurt.

Game rule `npcs_and_quests:villages_get_characters` turns off those who settle by themselves. In English and French.

**Multiplayer:** only the world's host needs it. Friends without the mod can still join, talk, trade and do quests. On a server, the server must have it.

An original mod: its code, art and sounds are its own. A WebAssembly mod: install it from the launcher's Mods page, with nothing to build.

## Build

```sh
cargo horizon-mod build --wasm
```
