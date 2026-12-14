# OVERSLOP launch trailer

The [30-second cut](../OVERSLOP-Launch.mp4) mixes first-person gameplay with choreographed camera moves and an original score. It hides the HUD. The replays below use the normal game camera, HUD and adaptive music. The original cut used the 60 Hz simulation at game revision `129c2b2`. Cloud Run and Oasis swing now aim at surfaces with the free grapple. For the original grapple inputs and exact boss timings below, use the game and replay files together at revision `65486cb`. The current pilot writes a fresh run with its own timing.

## Movement and powers

Start each take at tick zero so purchases, cooldowns and momentum carry into the shot. Frame numbers start at zero and include the last frame.

| Trailer time | Input file | Entry | Total ticks | Source frames | Action |
| --- | --- | ---: | ---: | ---: | --- |
| 1.6–3.6 s | [Rust Ridge](rust-ridge.script) | 4 | 129 | 9–128 | Run the freight wall, kick off, dodge through the Bellows arch and slide on landing. |
| 3.6–5.2 s | [Wall kick](wall-kick.script) | 0 | 129 | 20–115 | Slide out of a tactical sprint, run along a wall, kick off and use Air Step. |
| 5.2–8.8 s | [Cloud Run](cloud-run.script) | 3 | 558 | 304–519 | Launch into two grapple swings under the bridge and climb above the far side. |
| 8.8–11.2 s | [Oasis swing](oasis-swing.script) | 0 | 388 | 244–387 | Grapple past the falls, slide onto the launch pad and turn back toward the pursuing swarm during the air dodge. |
| 11.2–12.4 s | [Fire Bomb](fire-bomb.script) | 0 | 185 | 106–177 | Ignite the trail in front of the pack. |
| 12.4–13.6 s | [Gravity Bomb](gravity-bomb.script) | 0 | 221 | 141–220 | Pull the pack into the vortex. |

To review Oasis swing, run these commands from the repository root with FFmpeg installed.

```sh
set -o pipefail
cargo run --locked --release --example capture -- 1280 720 388 video/launch/oasis-swing.script target/swing.wav --entry 0 |
  ffmpeg -y -loglevel error -f rawvideo -pixel_format rgba -video_size 1280x720 -framerate 60 -i pipe:0 \
    -vf 'trim=start_frame=244:end_frame=388,setpts=PTS-STARTPTS' -pix_fmt yuv420p -c:v libx264 target/swing-picture.mp4
ffmpeg -y -loglevel error -i target/swing-picture.mp4 -i target/swing.wav \
  -af 'atrim=start_sample=195200:end_sample=310400,asetpts=PTS-STARTPTS' -c:v copy -c:a aac target/swing.mp4
```

For another take, use its entry, tick count and input file. Set `start_frame` to the first frame and `end_frame` to one past the last. Multiply both values by 800 for the corresponding audio samples at 48 kHz. The finished edit varies playback speed during the vortex and the gate opening.

## Boss encounters

Each encounter starts at entry 0 and follows the [pilot](../../tests/pilot.rs) until the first tick in its `.tail` file. Generate the pilot run once, then replace the inputs from that tick onward. The final take holds the last movement inputs through the explosion so the pilot never opens Build during the shot.

```sh
OVERSLOP_RECORD=1 cargo test --locked --test pilot automatic_rounds_beat_the_king_and_resume_in_the_basin
for take in goliath world-breaker crown-sweep; do
  tail_file="video/launch/$take.tail"
  first=$(awk 'NR == 1 { print $1; exit }' "$tail_file")
  awk -v first="$first" '$1 < first' target/pilot/victory.script > "target/pilot/$take.script"
  cat "$tail_file" >> "target/pilot/$take.script"
done
awk '$1 < 16737' target/pilot/victory.script > target/pilot/finish.script
```

| Trailer time | Input in `target/pilot/` | Total ticks | Source frames | Action |
| --- | --- | ---: | ---: | --- |
| 13.6–16.4 s | `goliath.script` | 6726 | 6558–6725 | Strafe, dodge in midair and cast Gravity Bomb. |
| 16.4–17.6 s | `victory.script` | 16952 | 8910–8981 | World-Breaker winds up. |
| 17.6–19.2 s | `world-breaker.script` | 9063 | 8967–9062 | Leap clear, dodge and close on the core. |
| 19.2–22.4 s | `victory.script` | 16952 | 14971–15218 | Break the seal and enter the Hollow Court. |
| 22.4–26.6 s | `crown-sweep.script` | 16566 | 16308–16559 | Cast Gravity Bomb and clear Crown Sweep. The orbit and both first-person views follow the same 252 ticks. |
| 26.6–28.4 s | `finish.script` | 16748 | 16640–16747 | Reload, finish the King and catch the blast. |
