# Universal Carrier 2

> The current state of the engine, free for anyone to use, change and share (MIT). It is still being worked on. The first, frozen version is [universal-carrier](https://github.com/FahrettinPasha/universal-carrier).

An offline film renderer written in **Rust, Vulkan and x86-64 assembly**, built on one idea: a film set only has to look right from where the camera stands.

A game engine never knows where the player will look next. A film does: the whole camera path and the sun position are fixed before the first frame. Universal Carrier uses that knowledge to skip work nobody will ever see.

![Frame from the 120-soldier test shot](docs/crowd.jpg)

*A frame from the 120-soldier test shot; part of the column is out of view.*

## Numbers
Measured on an RTX 4060 Laptop (8 GB), 1080p, 24 fps, at least 12 sub-frames per frame.

| | Previous three.js renderer | Universal Carrier |
|---|---|---|
| 78-shot film | 59 min | **14 min 52 s** |
| Average similarity to the old picture (SSIM) | | 0.97 |
| 6-second shot with 120 soldiers | not attempted | 31 s |

Assembly (AVX2 + FMA) is kept only where it beats plain Rust: terrain height about 3x, noise 2x, sky decoding 3.3x.

Those numbers are from version 1. The realistic mode is heavier: 48 shots (249 s of film at 60 fps, 1080p output) take 11 min 54 s on the same card.

## New in version 2
- **Realistic mode (`--gercek`)**: temporal accumulation and upscaling to 1080p, film tone, real scanned rocks and shrubs, volumetric smoke, ray-traced contact light.
- **Body solver (`kopru/beden.js`)**: feet stand on the ground they touch, weight stays over the feet, the rifle goes to the shoulder first and the hands follow. People keep clear of rocks, sandbags and each other, and duck when something explodes nearby.
- **Ragdoll and run cycle (`kopru/ragdoll.js`, `kopru/kosu.js`)**: falls are solved once at the start of a shot, so any frame can be drawn on its own.
- **Body audit (`--denetim`)**: measures every person in a shot without drawing it and lists intersections, balance errors and jumps.
- **Draw only what the cut shows (`--bas`, `--kac`)**: a shot can start in the middle.

## How it gets fast
- **Baked shadows:** the sun does not move during a shot, so everything that stands still is shadowed once.
- **Paint once, reuse:** surface light is computed 3 times per frame, and the other sub-frames read it back.
- **Only the visible set:** objects, clusters and triangles that neither camera nor shadow can see are dropped on the GPU.
- **Per-second pieces:** the film is stored in one-second parts. Change one soldier and only the affected seconds are drawn again.
- **Self-checking tricks:** each shortcut can be compared with the honest render, and is switched off for a shot if the difference would show.

Nearby people, weapons, vehicles and hands are always drawn for real.

## Status
This is a working personal tool, not a ready-made package.
- **It does not run on its own yet.** Shots are written for an earlier three.js renderer whose scene code, shots and assets are not in this repository. The engine compiles without them but has nothing to draw; use it as a base or take the parts you need.
- Tested on Linux with one NVIDIA card. Needs Vulkan, `glslc`, `ffmpeg` with NVENC and a headless Chromium.
- Known issue: a very rare GPU fault (seen once, not reproduced in 572 attempts). A failed shot is retried automatically.

## Build
```sh
cargo build --release
cargo test --release
```
Commands and options are documented in Turkish in [KULLANIM.md](KULLANIM.md). The internal crate name is `motor_rs`.

## Kısaca Türkçe
Rust, Vulkan ve assembly ile yazılmış film motoru. Kameranın yolu baştan belli olduğu için yalnız görünen şeyi hesaplar: 78 planlık film 59 dakika yerine 14 dakika 52 saniyede çekilir.

## License
[MIT](LICENSE). Third-party notices are in [THIRD_PARTY.md](THIRD_PARTY.md).
