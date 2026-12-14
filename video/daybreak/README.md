# Daybreak

**[Watch Daybreak](https://overslop.nathanschroeder.dev/daybreak/)** · [Play OVERSLOP](https://overslop.nathanschroeder.dev) · [Aftershock](../aftershock/README.md) · [Controls](../../README.md#controls)

[![The eclipse above Titan Gate](../../docs/daybreak.jpg)](https://overslop.nathanschroeder.dev/daybreak/)

The camera follows a swift over Cloud-Reach, then cuts to a player sliding into a turbine behind the falls. The bell at the top is the cue to dodge. Try that route yourself with the [lift guide](../../README.md#find-your-bearings) or follow the [recorded inputs](headgate.script) tick by tick.

The 31.5-second film cuts between player replays and tracking shots in the game's renderer. The [director](../aftershock/director.py) builds a separate copy under `target/relay/studio` with a movable camera, hidden HUD and muted music. The game still runs at 60 ticks per second. The [edit](takes.py) records 19 takes at 2880 × 1620 and scales them to 1920 × 1080. Each cut keeps its own game audio.

## Follow the cut

| Start | Shot | How it was made |
| ---: | --- | --- |
| 0.00 s | Swift and airship | A curved camera path banks past the handrail and climbs above the moorings. |
| 3.00 s | Oasis Falls | [Headgate](headgate.script) links a slide, pressure lift, air dodge, grapple and landing. |
| 6.75 s | Two catches | [Double hook](../slipstream/double-hook.script) starts at crossroads 7. |
| 9.75 s | One vault, three builds | [Vault](../aftershock/vault.script) runs three times with a different purchase at the start. The [compositor](finish.py) aligns the same six ticks on both sides of each wipe. |
| 12.75 s | Freight yard | Two tracking shots follow the machines' wheels and legs across the ground. |
| 14.25 s | Gravity well | [Gravity Bomb](../slipstream/gravity-bomb.script) pulls the pack together. |
| 15.75 s | Goliath and World-Breaker | The [pilot](../../tests/pilot.rs) reaches rounds 5 and 20 in the same run. |
| 19.50 s | Hollow Court | The camera crosses the opening gate, follows the King up and cuts back to the player for the sweep. |
| 28.50 s | Eclipse | The last action frame freezes into halftone ink before the [title](card.py) pulls back over Titan Gate. |

The final action frame is tick 14,211 of the victory run, 61 ticks before the King falls. The [sound mix](sound.py) adds swift calls, a turbine rush and Court accents to the recorded effects and [Aftershock score](../aftershock/music.py). Each frame gets exactly 800 stereo samples at 48 kHz.

## Rebuild the film

Start at the repository root with [the pinned engine](../../README.md#run-locally), a GPU that can render the game, Python 3.11 or later, [uv](https://docs.astral.sh/uv/), FFmpeg with libx264 and AAC, and ffprobe. Download [Barlow Condensed ExtraBold](https://github.com/google/fonts/tree/main/ofl/barlowcondensed) ([license](../../assets/Barlow-OFL.txt)) and set the font path below.

```sh
export PYTHONDONTWRITEBYTECODE=1
export BARLOW=/path/to/BarlowCondensed-ExtraBold.ttf
OVERSLOP_RECORD=1 cargo test --locked --test pilot automatic_rounds_beat_the_king_and_resume_in_the_basin
python3 video/aftershock/director.py
uv run video/daybreak/takes.py
uv run video/aftershock/music.py
uv run video/daybreak/sound.py
uv run video/daybreak/finish.py
```

The [original Daybreak checkout](https://github.com/SchroederNathan/overslop/tree/6ab6f346f496ee0fbc01dcac8df85f4d60c9e7f1) reaches round 31 at tick 14,487 with hash `2f63c424167c9382`. Use that revision for this cut. Later traversal changes affect the saved state and replay hash. Check the boss timings before updating the guard in [takes.py](takes.py) for a new edit. To recapture selected shots, append their names, for example `uv run video/daybreak/takes.py headgate swing`. Then rerun the mix and finish steps. Use `finish.py --reuse-card` to keep the previous recording of Titan Gate.

Intermediate recordings live under `target/daybreak/out`. The compositor checks the 1,890 frames, BT.709 color tags and stereo track duration before replacing `target/daybreak/OVERSLOP-Daybreak.mp4`.

## Publish both films

The [streaming script](streaming.py) combines both players into one directory. It needs FFmpeg with libsvtav1 as well as libx264. Run the first command once to prepare Aftershock from its [checked-in master](../OVERSLOP-Aftershock.mp4). Run the second after rebuilding Daybreak.

```sh
python3 video/aftershock/stream.py
python3 video/daybreak/streaming.py
node --test video/aftershock/pages/seek.test.mjs
```

Use `python3 video/daybreak/streaming.py --reuse` after changing the players, posters, [captions](sound.vtt) or [seek handler](../aftershock/pages/ranges.mjs) to validate and reuse the existing encodes. Each film has a 1080p60 AV1 stream and a 720p60 H.264 fallback. Both preserve the stereo AAC mix and fit under the 25 MiB Pages limit.

Include the ten files under `target/daybreak/site/daybreak/` and `target/daybreak/site/trailer/` alongside the [web release](../../README.md#web), preserving both paths from the site root. Serve MP4s as `video/mp4` and captions as `text/vtt`. With Cloudflare Pages Direct Upload, pass the generated handler and routes separately using `--worker-js target/daybreak/site/_worker.js --routes-json target/daybreak/site/_routes.json`. The handler contains the lengths of these four encodes. All game requests stay static.

Verify seeking on both formats of both films. A request for `Range: bytes=0-1` should return HTTP 206 with two bytes and a `Content-Range` ending in the exact file length. A suffix request such as `Range: bytes=-128` should return the last 128 bytes.
