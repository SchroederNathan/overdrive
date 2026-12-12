# Range 07

A first-person training range for Expo Exact3. Try the [15-second gameplay capture](video/Range-07.mp4) or run the native game in landscape.

```sh
cargo run --release --locked
```

The local project already links to its Exact3 checkout. On a fresh clone, use `./game engine --at /path/to/exact3` with the revision in `Cargo.toml` first.

| Control | Action |
| --- | --- |
| Mouse or arrow keys | Aim |
| Left click or Space | Fire. Hold for a burst. Clicking the window also captures the pointer. |
| WASD | Move on the firing apron |
| R | Reload after firing. An empty counter triggers a reload automatically. |
| F | Inspect the MAC-10 |
| G | Check the gloves |
| Esc | Release the pointer |

The small counter beside the bullseye tracks hits. The large number shows rounds remaining. The range has unlimited refills and resets on restart.

## Share a web playtest

From the game root, build the static site with the pinned Exact3 checkout and Bun.

```sh
project="$PWD"
(cd engine && bun install --frozen-lockfile && bun game/web/build.mjs --game "$project" --development)
```

Drag `web/dist` into [Netlify Drop](https://app.netlify.com/drop) and share the HTTPS link. For [Cloudflare Pages Direct Upload](https://developers.cloudflare.com/pages/get-started/direct-upload/), you can also upload a ZIP with `index.html` at its root. Only include the build output. Players need a desktop browser with hardware WebGPU enabled, a keyboard and a mouse. Opening the HTML file directly from disk won't work.

This is a development build for playtesting. The pinned engine's release check flags its own shader tokenizer as post-processing code.

## Models

Open [Yellowjacket.blend](assets/Yellowjacket.blend) in Blender 5.2 or import [Yellowjacket.glb](assets/Yellowjacket.glb) with its FPS camera. The models are built for that perspective. The scene uses a transform hierarchy with separate finger joints. Each GLB clip corresponds to a marked section of the 60 fps timeline.

| Clip | Blender frames |
| --- | --- |
| Ready | 1 |
| Fire | 2–9 |
| Reload | 10–113 |
| Inspect | 114–257 |
| Gloves | 258–413 |

Exact3 draws the outlines, cel shading, idle breathing, motion sway, hit effects and HUD in game. The exchange model contains the geometry, base colors, camera and animation. The game uses the baked meshes and poses in `assets/*.bin`. The art source is in `art/`. Rebuilding regenerates the Blender file, GLB and game assets, so save any manual Blender edits separately.

```sh
/Applications/Blender.app/Contents/MacOS/Blender -b --factory-startup --python-exit-code 1 -P art/bake.py
```

## Verify and capture

`cargo test --locked` runs the gameplay and input checks. `./game prove` compares simulation histories across supported architectures.

The video uses scripted input on the same Exact3 simulation, renderer and sound bank as the desktop build. Run the following commands from the game root to capture it again.

```sh
set -o pipefail
cargo run --locked --example capture -- 2560 1440 900 video/range.script target/game.wav |
  ffmpeg -y -f rawvideo -framerate 60 -pixel_format rgba -video_size 2560x1440 -i pipe:0 \
    -vf 'scale=1920:1080:flags=lanczos:out_color_matrix=bt709,format=yuv420p' \
    -colorspace bt709 -color_primaries bt709 -color_trc bt709 -c:v libx264 -crf 15 -preset fast target/game.mp4
ffmpeg -y -i target/game.mp4 -i target/game.wav -c:v copy -c:a aac -b:a 192k -movflags +faststart target/range.mp4
```
