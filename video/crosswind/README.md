# Crosswind recordings

Run from the repository root with [Exact](../../README.md#run-locally), [uv](https://docs.astral.sh/uv/), FFmpeg with libx264 and AAC, and ffprobe. The title type uses Impact and DIN Alternate Bold on macOS. Set `DUO_FONT` to a bold condensed TrueType file elsewhere. Films go to `target/crosswind/results`. The [compositor](compose.py) checks the frame count, dimensions, color tags and soundtrack length before replacing either film.

## The map and couriers

[The keyframe](../../art/crosswind/keyframe.jpg) and [modular kit](../../art/crosswind/kit.jpg) set the visual direction. Antigravity CLI generated the studies, [tile](../../art/crosswind/azulejo.jpg) and [murals](../../art/crosswind/murals.jpg). Its image tool did not identify the exact model version. The game uses original 3D geometry built from the [same coordinates](../../src/crosswind/map.rs) as the collision and sight queries. Decorative geometry fades near the camera. Solid cover stays opaque.

The following commands reproduce the source scene and plates made with Blender MCP. Use a fresh background process for each scene. The scene generator empties the current scene. Keep edits in separate files before rebaking. Blender 5.2 and Pillow were used for the original build.

```sh
uv run --with pillow python -B art/crosswind/bake.py
blender --background --factory-startup --python-exit-code 1 --python art/crosswind/scene.py
uv run python -B art/crosswind/check.py --glb
blender --background --factory-startup --python-exit-code 1 --python art/crosswind/plates.py
uv run --with pillow python -B art/crosswind/guide.py
blender --background --factory-startup --python-exit-code 1 --python art/crosswind/plates.py -- --crane
```

`Crosswind.blend`, `Crosswind.glb`, `plan.png`, `harbor.png`, `routes.png` and the 150 Cycles frames in `crane/` are under `target/crosswind/`. The browser loads the smaller `web/routes.webp`. The game reads the packed mesh, print atlas and tile in `assets/`. Its shaders animate the harbor during play.

For Mint, Dune, Iris and Rook, use the second set of [courier studies](../../art/couriers). The first four use [the co-op art pipeline](../../README.md#art-and-sound). Each exported GLB has one 20-joint skeleton and a sprint loop.

```sh
blender --background --factory-startup --python-exit-code 1 --python art/couriers/bake.py -- --racers
uv run --with pillow python -B art/couriers/portraits.py --racers
blender --background --factory-startup assets/Racers.blend --python-exit-code 1 --python art/couriers/export.py
```

## Map and gameplay reel

```sh
cargo build --locked --target-dir "target/$(git -C engine rev-parse HEAD)" --example capture
uv run video/crosswind/compose.py --capture --native
```

The opening five seconds follow a Blender camera from the quay to the clock at 30 fps. The soundtrack starts with the bridge take. The next 30 seconds are native practice at one frame per 60 Hz tick. The [Glasshouse](glasshouse.script), [Sun Bridge](bridge.script) and [Market](market.script) runs use keyboard and mouse recordings. In [team](teams.script) and [free-for-all](free.script) play, the demo pilot drives Sol against seven bots. The pilot uses normal game controls. Each selected tick has 800 stereo samples at 48 kHz. The editor checks the selected ticks against the capture log and cuts the corresponding WAV ranges.

`--capture` refreshes the five takes. Set `OVERSLOP_CAPTURE` if the capture executable is elsewhere. `--native` assembles the takes and the crane shot as `Crosswind.mp4` at 1600 × 980 including the caption strip. When a rule changes, inspect the shot timings in `cuts` and the final score before publishing.

## Two online cameras

Build the [page, server and load example](../../server/README.md#verify-a-local-build). Use a new folder for each recording. Leave `OVERSLOP_ORIGIN` unset for this local check.

```sh
export OVERSLOP_PLAYERS=8 OVERSLOP_FULL=1 OVERSLOP_RECORD=1 OVERSLOP_DIRECT=1
OVERSLOP_SAMPLE=14000 CAPTURE=target/crosswind/film-teams node web/check-arena.mjs teams
OVERSLOP_SAMPLE=12000 CAPTURE=target/crosswind/film-free node web/check-arena.mjs free
uv run video/crosswind/compose.py --online target/crosswind/film-teams target/crosswind/film-free
```

Each match runs to completion on the local Rust server. Sol and Tide are independent Chromium windows driven by keyboard events. Six automated WebSocket clients occupy the remaining seats. The test records after the invitations disappear and checks the result, unanimous rematch and next countdown. A run can take several minutes. The two scores may change between runs.

The 16-second `Crosswind-online.mp4` shows one uninterrupted excerpt from each opening and ends with the final scoreboards from those same rooms. The edit lines up JPEGs by browser presentation time. Each view holds its most recent frame until a new one appears. Audio comes from Sol’s Web Audio output. The 1920 × 680 split screen is for the film. Every player gets a full-screen view in the game. Use unrecorded runs to measure rendering performance.
