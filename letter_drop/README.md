# Stand on the Letter

**Every minute, a letter.** Find a block that starts with it and stand on it before the time is up: then the ground disappears down to the void. On the right block, you are left on your little island.

- **Always fair:** the letter is one of a block close to everybody, and it avoids the last three.
- **Clear at a glance:** the letter in the middle of the screen, a countdown at the top, a note for each of the last seconds.
- **Your world comes back:** seconds later the hole is filled, block by block as it was, even after a crash. Chests never move, animals stay, and the items you die with are kept where you stood.
- **Alone or with friends:** any number of players, in every dimension.
- **Nothing starts by itself:** click [Start the game] in the chat, or type `/letters start`. `/letters stop` ends it, `/letters now` draws at once.
- **Your rules**, in the game rules: seconds between letters, seconds to find a block, size of the hole, whether any word of a name counts (T for Crafting Table), whether falling kills.

In English and French.

**Multiplayer:** only the host needs the mod; everyone else can join without it. Names count in the language of the host's game.

**Credit:** the idea comes from [Stand On The Letter !](https://modrinth.com/plugin/thlsEInX), a mod for Java Edition. This one is written from scratch for Horizon, is not affiliated with it and uses none of its code or art.

Its code and art are its own. A WebAssembly mod: install it from the launcher's Mods page, with nothing to build.

## Build

```sh
cargo horizon-mod build --wasm
```
