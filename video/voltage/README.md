# Voltage

**[Watch the film](https://overslop.nathanschroeder.dev/voltage/)** · [Play OVERSLOP](https://overslop.nathanschroeder.dev) · [Daybreak](../daybreak/README.md) · [Aftershock](../aftershock/README.md)

[![OVERSLOP Voltage and the Hollow King](../../docs/voltage.jpg)](https://overslop.nathanschroeder.dev/voltage/)

A 30-second cut of seven loadouts in the basin and the Hollow Court. The 23 takes include a rail-yard swing, a climb over the Bath Exchange and an airborne duel with the King. The first-person takes contain 117 shots and 105 hits, counting each of the three panels separately. The cut ends before the King falls.

## Follow the action

| Start | Replay |
| ---: | --- |
| 0.00 s | The camera chases a flyer, then passes control to the player sliding beneath it. |
| 1.33 s | A hook into the freight yard carries the player over four machines. |
| 3.00 s | A wall climb turns into a mantle, a slide and a swing past the airship. |
| 6.00 s | A wall run and a dodge cut into an updraft at the falls. |
| 8.67 s | Sidewinder, Void Prism and Breacher each have a full shot before all three hit together at 12.00 s. |
| 12.33 s | A gravity well pulls seven machines in. The next slide takes the player under the falls. |
| 15.33 s | Goliath and the World-Breaker each get a moving camera and the player's view of the fight. |
| 19.33 s | The King rises. The player fires on the swing, releases above the ring and dodges through the sweep. |
| 27.33 s | The final camera frame becomes a halftone print of the King's face. |

The [recorded inputs](inputs/) drive the same 60 Hz simulation as the game. The four late branches use the beginning of the victory run and replace its events starting at the ticks in [takes.py](takes.py). The [camera rails](rails.py) affect the capture renderer alone. The first-person shots keep the player's aim. The edit hides the HUD, adds impact accents and uses a new [180 BPM score](compose.py) with [stereo game audio](sound.py). Each frame corresponds to 800 samples per channel.

## Reproduce the master

Use the [film revision](https://github.com/SchroederNathan/overslop/tree/1726ba97100eec842f4bb9a4643c0f206cdec89f) and the matching pinned engine. Later game changes can affect replay hashes. The render requires a GPU, FFmpeg with libx264 and AAC, ffprobe, Python 3.11 or newer, uv and [Barlow Condensed ExtraBold](https://github.com/google/fonts/tree/main/ofl/barlowcondensed) under the [OFL](../../assets/Barlow-OFL.txt).

Run from the root of that checkout.

```sh
export BARLOW=/path/to/BarlowCondensed-ExtraBold.ttf
export PYTHONDONTWRITEBYTECODE=1
OVERSLOP_RECORD=1 cargo test --locked --test pilot
python3 video/aftershock/director.py
uv run video/voltage/takes.py
uv run video/voltage/compose.py
uv run video/voltage/sound.py
uv run video/voltage/finish.py
```

The 1920 × 1080, 60 fps master is written to `target/voltage/OVERSLOP-Voltage.mp4`. The encoder checks all 1,800 frames, duration, color tags and stereo layout. The [compositor](printshop.py) uses moving footage in all three panels. Preserve the extra 40 frames on the two side shots when recapturing.

## Publish all three films

Start with the [two earlier players](../daybreak/README.md#publish-both-films). Then build the Voltage streams with FFmpeg including libsvtav1.

```sh
cp target/voltage/out/poster.jpg docs/voltage.jpg
python3 video/voltage/publish.py
node --test video/aftershock/pages/seek.test.mjs
```

To refresh captions or page text with the existing encodes, run `python3 video/voltage/publish.py --reuse`. Each player includes an AV1 stream at 1080p60 and an H.264 fallback at 720p60. Publish the `voltage/`, `daybreak/` and `trailer/` folders in `target/daybreak/site/` alongside the game. Supply the generated `_routes.json` and `_worker.js` separately for Pages Direct Upload. The six MP4 paths use the byte lengths of this build for seeking. Check the response to a two-byte request, a middle range and a suffix on each live stream.
