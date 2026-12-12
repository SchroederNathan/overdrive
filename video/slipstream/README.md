# Slipstream

[Watch the 30-second showcase](../Overdrive-Slipstream.mp4) · [Play Overdrive](https://overdrive.nathanschroeder.dev)

The two long traversal shots use uninterrupted first-person input from Overdrive at game revision `6a0994c`. The edit hides the HUD, switches to a choreographed camera for the aerial sweep and boss portraits, and adds speed lines, a brief freeze on the violet vortex and a new [160 BPM score](score.py). Run `uv run video/slipstream/score.py` to render the music alone to `target/slipstream.wav`.

## Replay a route

Start each script from tick zero to keep the purchases and momentum. The source ranges below include both endpoints. The standard [capture example](../../examples/capture.rs) uses the game camera, HUD and in-game music.

| Cut starts | Take | Entry | Total ticks | Source frames |
| ---: | --- | ---: | ---: | ---: |
| 2.40 s | [Skimmer](skimmer.script) · equip Solar Flare, slide, wall kick, grapple across the falls, kick off the cliff, dodge and land sliding | 0 | 242 | 17–241 |
| 6.15 s | [Double hook](double-hook.script) · launch off a pad, swing around the tower and catch the bridge on the way down | 7 | 286 | 25–285 |
| 10.50 s | [Flyby](flyby.script) · strafe along the shore, slide and dodge with four loadouts | 3 | 156 | 21–155 |
| 12.75 s | [Solar Flare](solar-flare.script) · two drones over the water | 5 | 166 | 94–165 |
| 13.95 s | [Fire Bomb](fire-bomb.script) · light up the trail | 1 | 175 | 110–174 |
| 15.03 s | [Gravity Bomb](gravity-bomb.script) · draw the pack into one implosion | 5 | 230 | 118–229 |

For example, render Skimmer with FFmpeg from the repository root.

```sh
set -o pipefail
cargo run --release --locked --example capture -- 1280 720 242 video/slipstream/skimmer.script target/skimmer.wav --entry 0 |
  ffmpeg -y -loglevel error -f rawvideo -pixel_format rgba -video_size 1280x720 -framerate 60 -i pipe:0 \
    -vf 'trim=start_frame=17,setpts=PTS-STARTPTS' -pix_fmt yuv420p -c:v libx264 target/skimmer-picture.mp4
ffmpeg -y -loglevel error -i target/skimmer-picture.mp4 -i target/skimmer.wav \
  -af 'atrim=start_sample=13600,asetpts=PTS-STARTPTS' -c:v copy -c:a aac target/skimmer.mp4
```

For another route, change the input, entry and tick count. Set `start_frame` to the first source frame. Multiply that frame by 800 for `start_sample` at 48 kHz.

Flyby matches four recordings of the same camera and movement. Start with the linked script for Void Prism. For each of the other three passes, replace both occurrences of `Digit3` with `Digit5` for Wildfire, `Digit4` for Sidewinder or `Digit7` for Breacher-12. The cut starts with Wildfire and switches to Sidewinder, Breacher-12 and Void Prism at source frames 55, 89 and 122.

## Boss fight

Generate the entry 0 [pilot](../../tests/pilot.rs) once. The [grapple take](king.tail) branches at tick 14417. The closing shot returns to the original run. End the capture at 15146 ticks to hold the last frame with the King still standing.

```sh
OVERDRIVE_RECORD=1 cargo test --locked --test pilot automatic_rounds_beat_the_king_and_resume_in_the_basin
awk '$1 < 14417' target/pilot/victory.script > target/pilot/king.script
cat video/slipstream/king.tail >> target/pilot/king.script
awk '$1 < 15146' target/pilot/victory.script > target/pilot/vortex.script
```

| Cut starts | Encounter | File in `target/pilot/` | Total ticks | Source frames |
| ---: | --- | --- | ---: | ---: |
| 16.50 s | Goliath | `victory.script` | 15362 | 1490–1579 |
| 18.00 s | World-Breaker | `victory.script` | 15362 | 8318–8407 |
| 19.50 s | Gate and Hollow King reveal | `victory.script` | 15362 | 13701–13940 |
| 22.00 s | Hook the arena wall and swing around the King | `king.script` | 14527 | 14417–14526 |
| 23.83 s | Crown Sweep | `victory.script` | 15362 | 14549–14673 |
| 25.92 s | Gravity cast and violet vortex | `vortex.script` | 15146 | 15046–15145 |

The final camera move begins at 27 seconds. The edit holds frame 15145 for ten extra frames in purple ink, then cuts to the title. The normal replay keeps the first-person view and plays at a constant 60 Hz.

[Original launch trailer](../Overdrive-Launch.mp4) · [Launch replays](../launch/README.md)
