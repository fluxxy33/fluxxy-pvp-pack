# Papillon Aircraft

A Horizon mod (WebAssembly) with **aircraft** you craft, park, improve and really fly.

- **Six aircraft**: a steady biplane, a quick racer, a jet, a seaplane that lands on water, a gyrocopter and an airship that
  go straight up and stay there.
- **Six parts to improve them**: right click a parked aircraft with one. A big engine flies faster, a fine propeller
  gathers speed sooner, a reinforced hull takes harder knocks, wide wings need less run, a gyroscope turns tighter and a
  strong landing gear forgives hard landings and brakes better. They stay with the aircraft, even as an item.
- **Right click the ground** to set one down, **right click it** to sit in it, hit it to take it back.
- **Take off**: hold forward for throttle and steer with left and right on the runway. When the dials say so, hold jump:
  it climbs straight ahead, wherever you look, then follows your look.
- **Fly**: look where you want to go. A dive gains speed, a climb costs it, and planes stall when too slow. Sneak gets you
  off a plane; in the gyrocopter and the airship jump goes up, sneak goes down, and gets you off on the ground.
- **Land** slowly and nearly level. A wall or a hard landing wrecks the aircraft: it hurts, and it drops as its item.

Dials show your speed, height, throttle and what to do next, and the view moves behind the aircraft when you get in. Both
can be turned off, and so can the engine's sound. Other players with the mod see it all too.

## Recipes

All are in the recipe book and, ready made, in the creative inventory with the tools.

| Item | Rows, top to bottom |
|---|---|
| Biplane | 3 wool / iron, furnace, iron / 3 planks |
| Racer | 3 iron / wool, blast furnace, wool / iron, planks, iron |
| Jet | diamond, glass, diamond / iron, blast furnace, iron / iron, blast furnace, iron |
| Seaplane | 3 wool / iron, furnace, iron / boat, nothing, boat |
| Gyrocopter | 3 iron / nothing, furnace, nothing / iron, planks, iron |
| Airship | 3 wool / lead, furnace, lead / 3 planks |
| Big Engine | iron, redstone, iron / iron, furnace, iron / iron, redstone, iron |
| Fine Propeller | an iron ingot between 4 planks |
| Reinforced Hull | 5 iron and 4 copper ingots, copper in the corners |
| Wide Wings | 3 leather / 3 sticks |
| Gyroscope | a compass between 4 gold ingots |
| Strong Landing Gear | 3 iron / leather, nothing, leather |

**Discord:** https://discord.com/invite/K5HhUzF38W

## Multiplayer

It works where the **server** has the mod: single player, LAN worlds, and servers that install it. It registers no item of
its own (the item is a vanilla minecart with this mod's data), so with the mod installed you still join servers that don't
have it; there it does nothing. A player without the mod sees no plane and can't fly one.

## Limits

One seat and no fuel yet. The game's `/kill` leaves mod entities alone: hit an aircraft to remove it. The wings pass through blocks: only the pilot and the hull around them collide.

## Own work

Mods with aircraft exist for Java Edition (Immersive Aircraft among them). This one shares the idea and nothing else: its
code, flight model, 3D models, textures and texts are its own (`tools/draw_art.py` draws them), and it was written without
looking at theirs. The sounds are the game's.

## Build

With [`cargo horizon-mod`](https://github.com/horizon-rust/horizon/tree/main/docs/modding):

```sh
cargo test
cargo horizon-mod build --wasm   # target/horizon-mod/papillon_aircraft.hmod
```

MIT, see [LICENSE](LICENSE).
