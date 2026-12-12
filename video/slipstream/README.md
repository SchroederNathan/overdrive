# Slipstream

[Watch the 30-second showcase](../Overdrive-Slipstream.mp4) · [Play Overdrive](https://overdrive.nathanschroeder.dev)

The two long traversal shots use uninterrupted first-person input from Overdrive at game revision `6a0994c`. The edit hides the HUD, switches to a choreographed camera for the waterfall and boss portraits, and adds speed lines, a brief freeze on the final hit and a new [160 BPM score](score.py). Run `uv run video/slipstream/score.py` to render the music alone to `target/slipstream.wav`.

## Replay a route

Start each script from tick zero to keep the purchases and momentum. The source ranges below include both endpoints. The standard [capture example](../../examples/capture.rs) uses the game camera, HUD and in-game music.

| Cut starts | Take | Entry | Total ticks | Source frames |
| ---: | --- | ---: | ---: | ---: |
| 1.50 s | [Skimmer](skimmer.script) · slide, wall kick, grapple across the falls, kick off the cliff, dodge and land sliding | 0 | 242 | 17–241 |
| 5.25 s | [Fang](fang.script) · pass the crawler at ground level | 1 | 142 | 88–141 |
| 6.15 s | [Double hook](double-hook.script) · launch off a pad, swing around the tower and catch the bridge on the way down | 7 | 286 | 25–285 |
| 10.50 s | [Flyby](flyby.script) · repeat the same air dodge with three loadouts | 3 | 156 | 66–155 |
| 12.00 s | [Solar Flare](solar-flare.script) · two drones over the water | 5 | 166 | 94–165 |
| 13.20 s | [Wildfire](wildfire.script) · slide past the tower into an air dodge | 7 | 157 | 112–156 |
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

For another route, change the input, entry and tick count. Set `start_frame` to the first source frame. Multiply that frame by 800 for `start_sample` at 48 kHz. For the two other Flyby passes, replace both occurrences of `Digit3` with `Digit4` or `Digit7`. Only the shop choice changes. The edit switches passes on frames 88, 111 and 133, returning to Void Prism for the last hit.

## Boss fight

Generate the entry 0 [pilot](../../tests/pilot.rs) once. The [grapple take](king.tail) branches at tick 14417. The finish uses the original victory run and stops issuing input after the knockout to keep the Build screen closed.

```sh
OVERDRIVE_RECORD=1 cargo test --locked --test pilot automatic_rounds_beat_the_king_and_resume_in_the_basin
awk '$1 < 14417' target/pilot/victory.script > target/pilot/king.script
cat video/slipstream/king.tail >> target/pilot/king.script
awk '$1 < 15147' target/pilot/victory.script > target/pilot/knockout.script
```

| Cut starts | Encounter | File in `target/pilot/` | Total ticks | Source frames |
| ---: | --- | --- | ---: | ---: |
| 16.50 s | Goliath | `victory.script` | 15362 | 1490–1579 |
| 18.00 s | World-Breaker | `victory.script` | 15362 | 8318–8407 |
| 19.50 s | Gate and Hollow King reveal | `victory.script` | 15362 | 13701–13940 |
| 22.00 s | Hook the arena wall and swing around the King | `king.script` | 14527 | 14417–14526 |
| 23.83 s | Crown Sweep | `victory.script` | 15362 | 14552–14641 |
| 25.33 s | Final cast and impact | `knockout.script` | 15163 | 15046–15161 |

The boss portraits, gate, orbit and impact close-up use the same simulation as these replays. The camera moves, the timing of the gate, implosion and impact, and the animated title belong to the video edit.

[Original launch trailer](../Overdrive-Launch.mp4) · [Launch replays](../launch/README.md)
