# Papillon Combat Animations

A Horizon mod (WebAssembly) that gives melee weapons real swings: a charged hit takes everyone in its arc, and swings
follow each other in three-step combos, each with its own animation.

| Weapon | Combo | Arc |
|--------|-------|-----|
| Sword | slash, back slash, thrust | wide, wide, narrow |
| Axe | chop, back slash, slam | medium, wide, in front |
| Mace | slam, chop, slam | in front, medium, in front |
| Trident | thrust, slash, thrust | narrow, wide, narrow |
| Hoe | three scythe sweeps | very wide |

- **The hit on whoever you aim at is the game's own**, untouched. The others in the arc, five at most, then take the same
  hit through the game's own attack: armour, enchantments, durability, teams and protection mods count as ever.
- **A swing at nobody counts too**: click without anything under the crosshair and the arc still hits who is in it.
- **The weapon must be charged** (90% or more). Clicking fast gives the game's normal hits and no arc.
- **No more reach**: the arc stops where your own reach does, and never goes through walls.
- **It leaves your farm alone**: the arc takes monsters, whatever is after you, and players where PvP is on. Never
  animals, villagers, pets, or endermen, piglins and zombified piglins that have nothing against you.
- **Digging is digging**: aiming at a block, you swing only if an enemy is in the arc.
- **Animations** in your own view and on every player's body: arms, elbows, wrist, chest and stride. Left-handed players
  get theirs mirrored. **Options > Mods > Papillon Combat Animations > Config** turns each off.

Spears keep the game's own jab and charge. Swords, axes and hoes are found by their item tag, so other mods' weapons
work when they carry it.

**Discord:** https://discord.com/invite/K5HhUzF38W

## Multiplayer

The arcs work only where the **server** has the mod: single player, LAN worlds, and servers that install it. On a server
without it you still join as ever and only the animations play, on your own screen: nothing more is sent, and hits, reach
and timing are the game's. Players without the mod can join a server that has it; their swings have arcs too, with the
game's animation. Some servers disallow combat mods of any kind: check their rules first.

## Own work

Combat overhauls with swings and combos exist for Java Edition (Better Combat is the best known). This one shares the
idea and nothing else: its code, animations, texts and icon are its own, and it was written without looking at theirs.
There is no dual wielding.

## Build

With [`cargo horizon-mod`](https://github.com/horizon-rust/horizon/tree/main/docs/modding):

```sh
cargo test
cargo horizon-mod build --wasm   # target/horizon-mod/papillon_combat.hmod
```

MIT, see [LICENSE](LICENSE).
