# Overdrive

**[Play Overdrive](https://overdrive.nathanschroeder.dev)**

The Hollow King has opened the floodgates. His machines follow you anywhere in the basin. Pick a route through the falls, fight across the quarry rooftops, and use the King's own machinery to swing past his guard. Overdrive is an open-world first-person roguelike built in Rust with [Expo Exact3](https://github.com/expo/exact3).

[![The Hollow King rising as the gate opens in round 30](docs/overdrive.jpg)](https://overdrive.nathanschroeder.dev)

## Your first run

Select **Play** in a WebGPU browser with hardware acceleration enabled. Each run begins at one of eight crossroads. The first pack arrives after one second. From there, waves find you automatically, wherever you go. Watch for a flash of orange as machines appear around the basin. Drones hover above the trails. Ground units follow the slopes and winch themselves onto ledges and bridges. The radar tracks the last ten hostiles.

**Choose a route.** Explore 1 km² of interlinked trails across Oasis Falls, Cloud-Reach, Rust Ridge and Titan Gate. Land on top of a cable bridge or stone arch for a high route, or sprint underneath. Press **M** to pause and check your heading, cache history and build. Search the `?` zones. Passing within 48 m of a cache marks it on the map. Each of the 32 caches restores up to 25 HP and equips a weapon. Arc Comet, Solar Flare and Void Prism each have a different field you can deploy with **T**.

**Build momentum.** Clear round one to unlock the grapple. Aim at a blue ring and hold the right mouse button. Your left hand reaches out and casts the line. Steer through the swing, then release to keep your speed or jump to launch. Hold **C** as you touch down to slide. Sprint and jump alongside a wall to run across it, then jump again to kick away. To climb a ledge, face it squarely and hold **W + Space**.

**Build your character.** Take one of three upgrades after rounds 1, 2, 3, 5, 8, 12 and 16. If you leave the cards alone, the first card is picked after seven seconds. Starting at round 20, clearing a boss in the basin lets you stack extra damage, health or healing per kill.

| Round | Encounter |
| --- | --- |
| Every 5 | Goliath closes the distance and speeds up at half health. |
| Every 20 | The 16-metre World-Breaker and its escort take Goliath’s place. |
| Every 30 | The seal opens and carries you into the Hollow Court. Use the high rings to evade the Hollow King and his guard. |

The Court takes priority when the schedules overlap. Defeat the King to return to your previous location with your build intact. The next wave keeps coming. The run ends when you fall.

## Controls

| Input | Action |
| --- | --- |
| W A S D | Move |
| Hold Shift | Sprint |
| Hold V or double-tap and hold Shift | Tactical sprint |
| Space | Jump, mantle a ledge or kick off a wall |
| C | Slide while moving or hold in the air to slide on landing |
| Q | Dodge on the ground or in midair |
| Mouse or arrow keys | Aim |
| Left click or J | Fire. Hold for repeated shots. |
| Right click or K | Hold to grapple after wave one |
| R | Reload early. Empty weapons reload automatically. |
| E | Open a cache |
| X / T | Cycle weapons / deploy the equipped weapon’s field |
| F / G | Inspect the weapon / check the gloves |
| 1 / 2 / 3 | Pick an upgrade and refill health |
| M | Open or close the map |
| P | Pause or resume |
| Esc in the browser | Pause and release the pointer |
| Enter after defeat | Start a fresh run with a new seed |

If the browser blocks pointer capture, click again or select the keyboard option. For touch controls, drag on the left to move and on the right to look. Push farther to sprint and past the stick’s edge for tactical sprint. Hold **Hook** to grapple, tap **Use** at a cache, and tap **Map** again to close the map.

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

Open [127.0.0.1:8000](http://127.0.0.1:8000). WebGPU requires a secure context such as loopback or HTTPS. Omit `--serve` to build the unbundled development page. For deployment, use `./game ship`. It checks both Rust toolchains, the pinned optimizer and the [asset size records](page-records.json), then writes the optimized page to `web/dist`. Publish the files listed in the generated byte report plus `names.json` and `refusals.json` with `index.html` at the site root. The native renderer uses 4× MSAA. Web uses single sampling on this engine revision.

## Tests and replays

The native window, web game and offline capture share the same 60 Hz [simulation](src/sim.rs). [Movement](src/motion.rs) and [enemy navigation](src/enemies.rs) use the same [terrain](src/world.rs). The [renderer](src/render.rs) combines the [landscape](src/landscape.rs), [ink shader](src/ink.wgsl), [effects](src/effects.wgsl) and [HUD](src/hud.rs).

The [pilot](tests/pilot.rs) drives keyboard and mouse input through three seeded runs. It verifies the first 30 rounds, all three bosses, the return to the basin in round 31, the nine base perks across the three runs and all three elemental loadouts. A longer run checks that the Court takes precedence on round 60 and combat resumes on round 61. Separate scenarios cover the eight entries, traversal, card timeouts, death, retry and inventory changes.

| Command | What it checks |
| --- | --- |
| `./game test` | Unit tests, gameplay scenarios and pilot runs. Append a test name to filter. |
| `./game prove` | Native and WebAssembly hashes at each checkpoint in the [portable replay](tests/game.rs), including save restoration. |
| `./game inspect` | Offscreen PNGs in `target/inspect/` with lighting and pixel diagnostics. |

For the page lifecycle check, build the unbundled development page first. The input and replay checks also work with the optimized release. Generate fresh input recordings from the same checkout, then run the web checks.

```sh
OVERDRIVE_RECORD=1 cargo test --locked --test pilot -- --nocapture
bun web/check-inputs.mjs
bun web/check-shell.mjs
bun web/replay.mjs
```

The first two Bun checks exercise WebAssembly input and the page lifecycle. The last one replays `target/pilot/victory.script` in the built WebAssembly module and compares the final state to `target/pilot/victory.hash`. The recording ends as round 31 begins. The pilot also writes shorter recordings for individual movement sequences and encounters.

To check enemy movement, run `./game test looking_back_during_a_retreat`. The pilot sprints, slides through a half turn, and backs up while watching the pack. It checks every tick for sudden jumps by nearby or visible enemies. After recording the pilot, use `target/pilot/pursuit.script` and 780 frames in the capture command below to watch the same chase.

### Check the WebGPU renderer

The optional Dawn test runs the generated worker on a GPU through Node. It validates the shaders, checks pixels at the start and finish, and waits for each frame to complete during the full replay. The timings cover offscreen rendering. They exclude browser composition, display refresh and the audio mixer. Use a current version of Node and run the pilot recording step above first.

```sh
npm install --prefix web --ignore-scripts --no-save --no-package-lock webgpu@0.6.2
node web/replay.mjs --gpu
```

### Capture the run

With [FFmpeg](https://ffmpeg.org/) installed, run these commands after recording the pilot. The [capture example](examples/capture.rs) renders one frame per tick and writes synchronized audio. The first value in `victory.hash` gives the exact tick count. To record another starting location with a separate input script, append `--entry N` after the WAV path, where N is 0–7.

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

Overdrive uses cel shading throughout the basin. The [ink shader](src/ink.wgsl) separates sunlit faces from cool shadows, then adds painted cracks and hatching. Solid objects use expanded silhouettes. Leaves, flags and turbine blades use their exposed mesh edges so the ink follows the animation. The [sky shader](src/effects.wgsl) combines four moving cloud layers into sunlit crowns and blue undersides.

Open [Yellowjacket.blend](assets/Yellowjacket.blend) in Blender 5.2 or import [Yellowjacket.glb](assets/Yellowjacket.glb) and use its FPS camera. The 60 fps timeline contains Ready (frame 1), Fire (2–9), Reload (10–113), Inspect (114–257) and Gloves (258–413).

[Frontier.blend](assets/Frontier.blend) contains 71 editable meshes in seven collections. Object scales normalize their size for browsing. The underlying mesh coordinates retain the units used by the game.

Save manual edits separately before rebuilding. The [rig bake](art/bake.py) rewrites the Blender scene, glTF export, meshes and joint poses. The [frontier bake](art/frontier.py) builds the robots, equipment and landmarks, calls [biome.py](art/biome.py) for vegetation and scenery and [arena.py](art/arena.py) for the Court and district props, then writes `assets/frontier.bin` and the Blender library.

```sh
blender -b --factory-startup --python-exit-code 1 -P art/bake.py
blender -b --factory-startup --python-exit-code 1 -P art/frontier.py
```

On macOS the Blender executable is usually `/Applications/Blender.app/Contents/MacOS/Blender`. Use [uv](https://docs.astral.sh/uv/) to regenerate the [surface masks](art/surfaces.py) in `assets/surfaces.rgba`, the [HUD font atlas](art/letters.py) in `assets/letters.bin` and the [sound bank](sound/synthesize.py). Only the atlas step needs a copy of [Barlow Condensed ExtraBold](https://github.com/google/fonts/tree/main/ofl/barlowcondensed) ([font license](assets/Barlow-OFL.txt)). Replace the font path below with the downloaded file.

```sh
uv run --with pillow python art/surfaces.py
uv run --with pillow python art/letters.py /path/to/BarlowCondensed-ExtraBold.ttf
uv run sound/synthesize.py
```

The [Hollow Court](src/arena.rs) runs its gate animation for 350 ticks. Its mono 12 kHz cue follows the lock, the moving doors and the arrival of the King. The rest of the bank runs at 48 kHz. The reload combines synthesized fabric movement with [CC0 recordings of latches, rattles and impacts](sound/foley/README.md).
