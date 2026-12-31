# Cinematic Motion Blur

**Turn your head and the world flows.** Smooth, cinematic motion blur, made for clips and for everyday play.

- **The same at 60 FPS and at 500:** the blur is worked out from how far you turned, not from how many frames were drawn.
- **Clear when it matters:** nothing is blurred while you stand still, and your hand, your crosshair and your HUD stay sharp.
- **Two blurs, your mix:** camera blur as you look around, and the classic trails behind everything that moves. Each has its own strength.
- **One key to turn it on or off:** pick it in Options > Controls.
- **Works with shaders**, and on any server: it only changes your own picture.

Settings are on the mod's page in the Mods menu. In English and French.

Its code and art are its own. A WebAssembly mod: install it from the launcher's Mods page, with nothing to build.

## Build

```sh
cargo horizon-mod build --wasm
```
