# Aftershock

**[Watch Aftershock](https://overslop.nathanschroeder.dev/trailer/)** · [1080p60 master](../OVERSLOP-Aftershock.mp4) · [Play OVERSLOP](https://overslop.nathanschroeder.dev) · [Build the mobile apps](../../mobile/README.md) · [Previous film](../slipstream/README.md)

The first shot flies under the airships at Cloud-Reach. The camera pulls back through a monitor, follows a phone across the desk and dives into the player's swing at Oasis Falls. The same wall kick, grapple and landing run on two sets of controls.

The film runs **31.5 seconds at 60 fps**. Its 18 desktop takes use the game's renderer with the HUD hidden. The aerial shots and boss portraits use a [camera rail](camera.rs) in a separate capture build. The handheld displays use the [native touch controls](../../mobile/examples/take.rs), rendered offscreen on the host. Blender supplies the devices, light, camera and reflections. These shots show the app layout and gameplay, without measuring device performance.

## Publish the stream

For the live site, [publish both films together](../daybreak/README.md#publish-both-films). The instructions below build Aftershock on its own.

From the repository root, run `python3 video/aftershock/stream.py` with Python 3.11+ and FFmpeg with libx264, libsvtav1 and ffprobe. The [encoder](stream.py) reads the committed master, so publishing requires no Blender files or replay captures.

Copy `target/relay/site/trailer/` to `trailer/` beside the game’s `index.html` in the staging directory. Keep the [player](index.html), both MP4s, poster and [captions](sound.vtt) together. Serve the movies as `video/mp4` with range requests and the captions as `text/vtt`. The browser selects 1080p AV1 or 720p H.264. Both versions preserve the original stereo AAC track and fit under the 25 MiB Pages file limit.

Cloudflare Pages [returns the entire static asset for a byte range](https://developers.cloudflare.com/pages/configuration/serving-pages/). The [seek handler](pages/ranges.mjs) streams just the requested portion. The [routes](pages/_routes.json) restrict function usage to the two movies. All game requests stay static.

Run `node --test video/aftershock/pages/seek.test.mjs` before publishing. With `cf pages deployments create`, include the five files under `trailer/` in the asset manifest and pass `--worker-js target/relay/site/_worker.js --routes-json target/relay/site/_routes.json` separately. Always pair these generated files with the same encode because the handler includes both byte counts. To verify playback, request the first two bytes of each movie from the new deployment. Expect HTTP 206 and a `Content-Range` beginning with `bytes 0-1/` followed by that movie’s file size.

## Where to edit

| Start | Shot | Source |
| ---: | --- | --- |
| 0.00 s | Cloud-Reach flyover and pullback through the glass | [Aerial camera](capture.py) and [Blender scene](stage.py) |
| 2.85 s | First phone, wall kick and grapple through the falls | [Skimmer](../slipstream/skimmer.script) |
| 6.00 s | Second phone, tower swing and catch on the bridge | [Double hook](../slipstream/double-hook.script) |
| 10.50 s | Three loadouts on the same slide and launch | [Vault](vault.script) at entry 4, with cards 5, 4 and 7 |
| 13.00 s | Tablet and the firestorm | [Fire Bomb](../slipstream/fire-bomb.script) |
| 15.00 s | Goliath's shockwave, then World-Breaker | [Round 5 and 20 replays](../../tests/pilot.rs) |
| 19.50 s | The Court opens, the King descends and the player swings past him | [Victory replay](../../tests/pilot.rs) and [alternate grapple](royal.tail) |
| 26.25 s | Crown close-up, dodge and violet vortex | [Camera paths](capture.py) and [halftone hold](ink.py) |
| 28.50 s | The desk, both phones and the closing mark | [Screen assignments](plates.py) and [title](title.py) |

[The edit](timeline.py) uses zero-based frames with exclusive ends. Each frame has 800 stereo samples at 48 kHz. The last gameplay image is source tick 14853, with the King still alive. Eight frames of violet ink lead into the final chord.

## Rebuild the film

The [Aftershock release](https://github.com/SchroederNathan/overslop/tree/07b0bd9ec049d50da86f89b76a6a64f2eeb249c0) contains the world, encounters and pilot used in the film. Use that version and its engine pin to reproduce the original takes. The current director can also film the rebuilt basin, but the larger waves change the timing of every boss encounter.

Work from the repository root. Connect [the pinned engine](../../README.md#run-locally) and use a GPU that can run the game. The production tools were Blender 5.2, Python 3.11 or later, [uv](https://docs.astral.sh/uv/) and FFmpeg with libx264, AAC and ffprobe. Keep about 20 GB free for intermediate footage in addition to Rust builds. The PNG sequences share space through hard links.

### Capture both control schemes

```sh
export PYTHONDONTWRITEBYTECODE=1
OVERSLOP_RECORD=1 cargo test --locked --test pilot automatic_rounds_beat_the_king_and_resume_in_the_basin
python3 video/aftershock/director.py
uv run video/aftershock/capture.py
cargo build --locked --manifest-path mobile/Cargo.toml --example take
python3 video/aftershock/touch.py
python3 video/aftershock/plates.py
```

The original replay ends on round 31 at tick 15070 with hash `fede6789da5a023e`. If the simulation changes, check the attack and impact ticks in the edit before rendering. [The director](director.py) copies the game source into `target/relay/studio` and applies the camera and HUD changes there. To retake just one shot, append its name to the capture command, for example `uv run video/aftershock/capture.py crown`. Rebuild the plates when a device's footage changes.

### Render the device shots

Use the Blender executable on your PATH. On macOS the default location is `/Applications/Blender.app/Contents/MacOS/Blender`.

```sh
blender -b --factory-startup --python-exit-code 1 -P video/aftershock/stage.py
blender -b target/relay/Relay.blend --python-exit-code 1 -P video/aftershock/render.py -- \
  target/relay/proof-set 35 7 141 205 406 858 1822
blender -b target/relay/Relay.blend --python-exit-code 1 -P video/aftershock/render.py -- \
  target/relay/shoot 100 24 72:270 360:480 780:900 1710:1890
```

The first render previews five frames at 35% scale. The second renders 618 frames at full resolution. Set `RELAY_GPU=CPU` for CPU rendering. The renderer skips existing PNGs, so an interrupted job can resume. Move changed frames out of the output folder before redoing a shot. To inspect a specific image in Blender, add one to the number on its PNG. Save any manual edits separately before rerunning the scene builder.

### Mix and finish

Download [Barlow Condensed ExtraBold](https://github.com/google/fonts/tree/main/ofl/barlowcondensed) ([license](../../assets/Barlow-OFL.txt)) and point `BARLOW` to the TTF file.

```sh
export BARLOW=/path/to/BarlowCondensed-ExtraBold.ttf
uv run video/aftershock/music.py
uv run video/aftershock/mix.py
uv run video/aftershock/finish.py
```

[The score](music.py) runs for 21 bars at 160 BPM in E minor. The stereo music and final mix are `target/relay/aftershock.wav` and `target/relay/mix.wav`. The compositor writes 1,890 full-resolution frames under `target/relay/online` and replaces `video/OVERSLOP-Aftershock.mp4` after checking the picture and sound lengths.

To rebuild just the closing card, run `uv run video/aftershock/finish.py frames --range 1710 1890` followed by `uv run video/aftershock/finish.py encode`. The encode step reuses the existing frames and mix.
