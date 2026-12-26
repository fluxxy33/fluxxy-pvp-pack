# Papillon Combat Animations

A Horizon mod (WebAssembly) that gives melee weapons real swings: they follow each other in six-step combos, each with
its own animation, and a charged hit takes everyone in its arc.

| Weapon | Combo | Arc |
|--------|-------|-----|
| Sword | slash, back slash, thrust, rising cut, falling cut, whirl | wide, but for the narrow thrust |
| Axe | chop, back slash, slam, hook, two-handed cleave, whirl | medium, wide, in front, medium, medium, very wide |
| Mace | slam, bash, uppercut, chop, hook, leaping smash | in front, wide, in front, medium, medium, in front |
| Trident | thrust, slash, lunge, twirl, downward stab, whirl | narrow, but for the wide slash and whirl |
| Hoe | slash, back slash, low reap, harvest, falling cut, whirl | very wide, the two cuts wide |

That is 18 different swings. The whirl turns the body all the way round; its arc is what is in front of you and beside.

- **The hit on whoever you aim at is the game's own**, untouched. The others in the arc, five at most, then take the same
  hit through the game's own attack: armour, enchantments, durability, teams and protection mods count as ever.
- **A swing at nobody counts too**: click without anything under the crosshair and the arc still hits who is in it.
- **Every swing is animated**, charged or not. Only a charged one (90% or more) hits everyone in its arc: clicking fast
  gives the game's normal hits, and a new swing starts once the last is mostly over.
- **No more reach**: the arc stops where your own reach does, and never goes through walls.
- **It leaves your farm alone**: the arc takes monsters, whatever is after you, and players where PvP is on. Never
  animals, villagers, pets, or endermen, piglins and zombified piglins that have nothing against you.
- **Digging is digging**: aiming at a block, you swing only if an enemy is in the arc.
- **Animations** in your own view and on every player's body: arms, elbows, wrist, chest and stride. Left-handed players
  get theirs mirrored. **Options > Mods > Papillon Combat Animations > Config** turns each off: **First-person effect** is
  the one in your own view. The Discord link is there too.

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
