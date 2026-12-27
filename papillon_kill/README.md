# Papillon Kill Animations

A Horizon mod (WebAssembly): kill a player, and their body plays one of **44 animations**, at random, whatever the
weapon: you see them all before one comes again. Each has its own sounds and effects. When you die, so does yours.

| | | | |
|---|---|---|---|
| 1 Backflip | 8 Disco | 15 Drill | 22 Electric shock |
| 2 Front flip | 9 Angel | 16 Lotus | 23 Ragdoll |
| 3 Tornado | 10 Shutdown | 17 Butterfly | 24 Matrix |
| 4 Rocket | 11 Cartwheel | 18 Dab | 25 Melt |
| 5 Pancake | 12 Puppet | 19 Timber | 26 Glitch |
| 6 Balloon | 13 Helicopter | 20 Shrink | 27 Voodoo |
| 7 Knees | 14 Head spin | 21 Superman | 28 Dragged under |
| 29 Fireworks | 33 Worm | 37 Bouncy ball | 41 Spinning top |
| 30 Black hole | 34 Floss | 38 Frozen | 42 Salute |
| 31 Meteor | 35 Ballerina | 39 Swimmer | 43 Lightning |
| 32 Moonwalk | 36 Zombie | 40 Possessed | 44 Jumping jacks |

**See them without a fight**: press F5 and type `/papillonkill` for the next one on your own body, or `/papillonkill 12`
for one by its number.

- It is your kill when the player dies within 5 seconds of your last hit, whatever you held: a sword, a mace, a block, nothing at all or a bow.
- **Explosions count**: an end crystal you hit, or a respawn anchor or bed you click, within a second of it. Servers often
  don't say whose explosion it was, so near one of yours the death is taken as yours.
- **Your own death**: the view goes behind you to show it, and comes back when you respawn.
- **Sounds and particles are the game's own**, played for you alone.
- **Options > Mods > Papillon Kill Animations > Config** turns off your own death, the sounds or the effects, and has the
  Discord link.
- The body keeps its skin, armour and items. The game removes it after a second: a glowing violet shape of it then ends
  the animation, which lasts three seconds.
- Many PvP servers show no death. It is your kill too when, after your hit, the player is gone within 3 seconds, or when,
  within a second of it, they become a spectator, turn invisible or are taken far away, or the server's chat names you both.
  The shape then plays the whole animation. One who leaves the game right then counts too.
- **A swing that misses is no hit**: it counts once the server shows that it hurt them.
- **A totem of undying is no death**: whoever it saves, you or them, plays nothing.
- Players only: monsters and animals die as ever.

**Discord:** https://discord.com/invite/K5HhUzF38W

## Multiplayer

It works on any server and only on your own screen: nothing is sent, and hits, reach and timing are the game's. Some
servers disallow mods of any kind: check their rules first.

## Own work

Kill animations exist in other mods. This one shares the idea and nothing else: its code, animations and icon are its
own, written without looking at the files of any other.

## Build

With [`cargo horizon-mod`](https://github.com/horizon-rust/horizon/tree/main/docs/modding):

```sh
cargo test
cargo horizon-mod build --wasm   # target/horizon-mod/papillon_kill.hmod
```

MIT, see [LICENSE](LICENSE).
