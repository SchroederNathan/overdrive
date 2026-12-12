# Overdrive

**[Play Overdrive](https://overdrive.nathanschroeder.dev)**

World-Breaker is draining the oasis. Chase the signal from the falls to Titan Gate, build up your abilities between waves and bring the water back. Overdrive is an open-world first-person roguelike built in Rust with [Expo Exact3](https://github.com/expo/exact3).

[![Overdrive gameplay in the basin](docs/overdrive.jpg)](https://overdrive.nathanschroeder.dev)

## Your first run

Select **Play** in a browser with WebGPU and hardware acceleration enabled. The game captures the mouse when you start. Move, jump or fire to wake the first patrol. The radar marks your objective in gold, nearby caches in cyan and the last ten enemies in each wave.

Each district has two waves. Clear the patrol, pick one of three upgrades, then explore at your own pace. Follow the gold marker and press **E** at the relay to start its defense. After you defend a relay and choose an upgrade, the next patrol arrives in three seconds.

| Waves | District | Objective |
| --- | --- | --- |
| 1–2 | Oasis Falls | Restart the pump and protect the water supply. |
| 3–4 | Cloud-Reach | Reconnect the spire uplink to trace the drain. |
| 5–6 | Rust Ridge | Draw Goliath into the quarry and take the gate key. |
| 7–8 | Titan Gate | Breach the gate and defeat World-Breaker and its escort. |

**Press M to plan a detour.** The map pauses the run and shows your heading, route, upgrades and cache history. Search the `?` zones across the 1 km² basin. Passing within 48 m of a cache marks it on the map. Each of the 24 caches restores up to 25 HP and equips an elemental weapon. Arc Comet, Solar Flare and Void Prism each unlock a different field you can deploy with **T**.

**Clear wave one to unlock the grapple.** Aim at a blue ring, hold the right mouse button and steer through the swing. Let go to carry your speed or jump to launch out of it. For a wall run, sprint and jump alongside a wall, then jump again to kick away. To climb a ledge, face it squarely and hold **W + Space**.

## Controls

| Input | Action |
| --- | --- |
| W A S D | Move |
| Hold Shift | Sprint |
| Hold V or double-tap and hold Shift | Tactical sprint |
| Space | Jump, mantle a ledge or kick off a wall |
| C | Slide while moving |
| Q | Dodge on the ground or in midair |
| Mouse or arrow keys | Aim |
| Left click or J | Fire. Hold for repeated shots. |
| Right click or K | Hold to grapple after wave one |
| R | Reload early. Empty weapons reload automatically. |
| E | Open a cache or activate a relay |
| X / T | Cycle weapons / deploy the equipped weapon’s field |
| F / G | Inspect the weapon / check the gloves |
| 1 / 2 / 3 | Pick an upgrade and refill health |
| M | Open or close the map |
| P | Pause or resume |
| Esc in the browser | Pause and release the pointer |
| Enter after victory or defeat | Start a fresh run with a new seed |

If the browser blocks pointer capture, click again or select the keyboard option. For touch controls, drag on the left to move and on the right to look. Push farther to sprint and past the stick’s edge for tactical sprint. Hold **Hook** to grapple, tap **Use** at a cache or relay, and tap **Map** again to close the map.

## Run locally

Install [Git](https://git-scm.com/), [rustup](https://rustup.rs/) and [Bun](https://bun.com/) 1.4.5 or newer. Rustup reads [rust-toolchain.toml](rust-toolchain.toml) to install Rust 1.100.1 and the WebAssembly target. Linux builds also need the ALSA development headers and `pkg-config`.

Clone the game and engine into sibling directories. The game uses the Exact3 revision pinned in [Cargo.toml](Cargo.toml).

```sh
git clone https://github.com/SchroederNathan/overdrive.git
cd overdrive
git clone https://github.com/expo/exact3.git ../exact3
git -C ../exact3 checkout --detach e0ab6290b55d9ac5a8e320a0e186b8e9d5104dc2
(cd ../exact3 && bun install --frozen-lockfile)
./game engine --at ../exact3
```

The last command creates the local `engine` link. Keep that checkout clean. The repository includes the baked assets and audio.

### Desktop

```sh
cargo run --release --locked
```

### Web

Build and serve the playtest from the game directory.

```sh
project="$PWD"
(cd engine && bun game/web/build.mjs --game "$project" --development --serve)
```

Open [127.0.0.1:8000](http://127.0.0.1:8000). WebGPU requires a secure context such as loopback or HTTPS. Omit `--serve` to build the static site in `web/dist`. Cloudflare Pages serves the contents of that directory with `index.html` at the site root.

## Tests and replays

The native window, web game and offline capture share the same 60 Hz [simulation](src/sim.rs). [Movement](src/motion.rs) and [enemy navigation](src/enemies.rs) use the same [terrain](src/world.rs). The [renderer](src/render.rs) combines the [landscape](src/landscape.rs), [ink shader](src/ink.wgsl), [effects](src/effects.wgsl) and [HUD](src/hud.rs).

The [pilot](tests/pilot.rs) drives keyboard and mouse input through three seeded runs. It checks all four relays, both bosses, every upgrade and each elemental field. Separate scenarios cover traversal, death, retry and inventory changes.

| Command | What it checks |
| --- | --- |
| `./game test` | Unit tests, gameplay scenarios and pilot runs. Append a test name to filter. |
| `./game prove` | Native and WebAssembly hashes at each checkpoint in the [portable replay](tests/game.rs), including save restoration. |
| `./game inspect` | Offscreen PNGs in `target/inspect/` with lighting and pixel diagnostics. |

For a full run comparison, build the web playtest first. Generate fresh input recordings from the same checkout, then run the web checks.

```sh
OVERDRIVE_RECORD=1 cargo test --locked --test pilot -- --nocapture
bun web/check-inputs.mjs
bun web/check-shell.mjs
bun web/replay.mjs
```

The first two Bun checks exercise WebAssembly input and the page lifecycle. The last one replays `target/pilot/victory.script` in the built WebAssembly module and compares the final state to `target/pilot/victory.hash`. The pilot also writes shorter recordings for individual movement sequences and encounters.

### Capture the run

With [FFmpeg](https://ffmpeg.org/) installed, run these commands after recording the pilot. The [capture example](examples/capture.rs) renders one frame per tick and writes synchronized audio. The first value in `victory.hash` gives the exact tick count.

```sh
set -o pipefail
frames=$(cut -d ' ' -f 1 target/pilot/victory.hash)
cargo run --locked --example capture -- 1280 720 "$frames" target/pilot/victory.script target/game.wav |
  ffmpeg -y -f rawvideo -framerate 60 -pixel_format rgba -video_size 1280x720 -i pipe:0 \
    -vf format=yuv420p -c:v libx264 -crf 17 -preset fast target/game.mp4
ffmpeg -y -i target/game.mp4 -i target/game.wav -c:v copy -c:a aac -b:a 192k -movflags +faststart target/overdrive.mp4
```

To measure native offscreen rendering on a segment of that run, pass the width, height, starting tick, number of frames and script to the [benchmark](examples/benchmark.rs).

```sh
cargo run --release --locked --example benchmark -- 1280 720 300 300 target/pilot/victory.script
```

## Art and sound

Open [Yellowjacket.blend](assets/Yellowjacket.blend) in Blender 5.2 or import [Yellowjacket.glb](assets/Yellowjacket.glb) and use its FPS camera. The 60 fps timeline contains Ready (frame 1), Fire (2–9), Reload (10–113), Inspect (114–257) and Gloves (258–413).

Save manual edits separately before rebuilding. The [rig bake](art/bake.py) rewrites the Blender scene, glTF export, meshes and joint poses. The [frontier bake](art/frontier.py) builds the robots, equipment and landmarks, calls [biome.py](art/biome.py) for vegetation and scenery, then writes `assets/frontier.bin`.

```sh
blender -b --factory-startup --python-exit-code 1 -P art/bake.py
blender -b --factory-startup --python-exit-code 1 -P art/frontier.py
```

On macOS the Blender executable is usually `/Applications/Blender.app/Contents/MacOS/Blender`. Use [uv](https://docs.astral.sh/uv/) to regenerate the [surface masks](art/surfaces.py) in `assets/surfaces.rgba`, the [HUD font atlas](art/letters.py) in `assets/letters.bin` and the [48 kHz sound bank](sound/synthesize.py). Only the atlas step needs a copy of [Barlow Condensed ExtraBold](https://github.com/google/fonts/tree/main/ofl/barlowcondensed) ([font license](assets/Barlow-OFL.txt)). Replace the font path below with the downloaded file.

```sh
uv run --with pillow python art/surfaces.py
uv run --with pillow python art/letters.py /path/to/BarlowCondensed-ExtraBold.ttf
uv run sound/synthesize.py
```

The reload combines synthesized fabric movement with [CC0 recordings of latches, rattles and impacts](sound/foley/README.md).
