# Overdrive

**[Play Overdrive](https://overdrive.nathanschroeder.dev)** · [Watch 15 seconds of gameplay](video/Range-07.mp4)

Overdrive is a first-person target range built in Rust with [Expo Exact3](https://github.com/expo/exact3). Step onto Range 07, line up the three hovering targets, and see how many hits you can land before the counter runs dry.

[![Overdrive gameplay on Range 07, with a hit lighting up the center target against the canyon walls](docs/overdrive.jpg)](https://overdrive.nathanschroeder.dev)

Use a desktop browser with hardware WebGPU enabled, a keyboard, and a mouse. Click inside the game to capture the pointer. The small counter tracks hits and the large number shows rounds remaining. Reloads are unlimited. Restarting resets your score.

| Control | Action |
| --- | --- |
| Mouse or arrow keys | Aim |
| Left click or Space | Fire, or hold for a burst |
| W A S D | Move around the platform |
| R | Reload early. An empty counter triggers an automatic reload. |
| F | Inspect the viewmodel |
| G | Check the gloves |
| Esc | Release the pointer |

## Run locally

Install [Git](https://git-scm.com/), [rustup](https://rustup.rs/), and [Bun](https://bun.com/) 1.4.5 or newer. Rustup reads [rust-toolchain.toml](rust-toolchain.toml) to install Rust 1.100.1 and the WebAssembly target. Linux builds also need the ALSA development headers and `pkg-config`.

Clone the game and engine into sibling directories. The game uses the Exact3 revision pinned in [Cargo.toml](Cargo.toml).

```sh
git clone https://github.com/SchroederNathan/overdrive.git
cd overdrive
git clone https://github.com/expo/exact3.git ../exact3
git -C ../exact3 checkout --detach e0ab6290b55d9ac5a8e320a0e186b8e9d5104dc2
(cd ../exact3 && bun install --frozen-lockfile)
./game engine --at ../exact3
```

The last command creates the local `engine` link. Keep that checkout clean. The repository includes the baked art and audio, so you can run the game immediately.

### Desktop

```sh
cargo run --release --locked
```

### Web

From the game directory, build and serve the web playtest.

```sh
project="$PWD"
(cd engine && bun game/web/build.mjs --game "$project" --development --serve)
```

Open [127.0.0.1:8000](http://127.0.0.1:8000). WebGPU requires a secure context, which browsers provide on loopback and HTTPS.

The live game runs on Cloudflare Pages. Omit `--serve` for a static build in `web/dist`. Publish the contents of that directory with `index.html` at the site root. You can leave out the build reports `bytes.json` and `ledger.json`. The pinned engine's release check flags its own shader tokenizer, so the playtest uses the development build.

## How it works

The desktop game, web build, and gameplay capture share the same 60 Hz simulation.

| Source | What it controls |
| --- | --- |
| [Simulation](src/sim.rs) | Movement, aiming, hits, counters, and animation timing |
| [Renderer](src/render.rs) · [Ink](src/ink.wgsl) · [Effects](src/effects.wgsl) | Meshes, joint transforms, cel shading, outlines, hit effects, and the HUD |
| [Audio](src/audio.rs) · [Sound generator](sound/synthesize.py) | The sound bank and reload cues synchronized to the hand animation |
| [Tests](tests/game.rs) | Gameplay rules, input, audio timing, and replay checks |

Run `./game test` for the gameplay tests, `./game prove` to compare replay histories across native and WebAssembly builds, or `./game inspect` to render reference frames into `target/inspect`.

## Art and sound

Open [Yellowjacket.blend](assets/Yellowjacket.blend) in Blender 5.2 or import [Yellowjacket.glb](assets/Yellowjacket.glb) and use its FPS camera. Each finger has its own joints. The five animation clips correspond to these sections of the 60 fps Blender timeline.

| Clip | Frames |
| --- | --- |
| Ready | 1 |
| Fire | 2–9 |
| Reload | 10–113 |
| Inspect | 114–257 |
| Gloves | 258–413 |

The [Blender scripts](art/) generate the scene, glTF export, and runtime meshes and poses. Save any manual edits separately before rebuilding. Run the following from the game directory with Blender on your path.

```sh
blender -b --factory-startup --python-exit-code 1 -P art/bake.py
```

On macOS, the Blender executable is usually `/Applications/Blender.app/Contents/MacOS/Blender`.

To rebuild the 48 kHz audio, install [uv](https://docs.astral.sh/uv/) and run `uv run sound/synthesize.py`. The reload combines synthesized fabric movement with [CC0 recordings of latches, rattles, and impacts](sound/foley/README.md).

## Record a replay

The [capture example](examples/capture.rs) runs the [recorded inputs](video/range.script) for 900 ticks and writes synchronized audio. Run these commands with FFmpeg installed to create a 1080p, 60 fps video in `target/range.mp4`.

```sh
set -o pipefail
cargo run --locked --example capture -- 2560 1440 900 video/range.script target/game.wav |
  ffmpeg -y -f rawvideo -framerate 60 -pixel_format rgba -video_size 2560x1440 -i pipe:0 \
    -vf 'scale=1920:1080:flags=lanczos:out_color_matrix=bt709,format=yuv420p' \
    -colorspace bt709 -color_primaries bt709 -color_trc bt709 -c:v libx264 -crf 15 -preset fast target/game.mp4
ffmpeg -y -i target/game.mp4 -i target/game.wav -c:v copy -c:a aac -b:a 192k -movflags +faststart target/range.mp4
```
