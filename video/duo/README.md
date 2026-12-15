# One run from every courier’s camera

The live film records two to four independent Chromium processes in a private WebSocket room. The Hollow Court film replays a separate 30-round run with automated players. Every view and soundtrack comes from the game. The split screen is an edit. Each player sees their own full screen while playing.

Start at the repository root with [Exact set up](../../README.md#run-locally), a GPU that can run the game, [uv](https://docs.astral.sh/uv/), FFmpeg with libx264 and AAC, and ffprobe. The title strips use the macOS fonts Impact, Arial Black and DIN Alternate Bold. On other systems, set `DUO_FONT` to the absolute path of a bold condensed TrueType font. The compositor uses symlinks for temporary frames.

## Record live browsers

Build [the browser page and server](../../server/README.md#verify-a-local-build) first. Use a fresh capture folder on a fast local disk.

```sh
OVERSLOP_RECORD=1 CAPTURE=target/squad/live node web/check-duo.mjs
uv run video/duo/compose.py --live target/squad/live
```

The default run seats Sol, Tide, Gale and Ember in that order. Set `OVERSLOP_PLAYERS=2` or `3` on the recording command for a smaller group. The compositor reads the roster from the capture.

The browser test checks that each invite has left the page before it records. With four players the film begins in the full lobby. Smaller groups start recording after launch, when the last unused invite expires. The squad meets in the basin, shops on Sol’s screen, pauses, resumes and waits for Tide to reload. The audio comes from Sol’s game worklet. The recorder never uses a microphone.

[The compositor](compose.py) orders each browser’s images by presentation time. It holds the last visible image until that browser draws again. The output runs at 60 fps, including held frames. Use [a separate browser sample](../../server/README.md#verify-a-local-build) to measure frame production.

## Replay the Hollow Court

```sh
OVERSLOP_RECORD=1 cargo test --locked --test network confirm_the_court -- --nocapture
OVERSLOP_RECORD=1 cargo test --locked --test duo a_complete_pair_run -- --nocapture
uv run video/duo/compose.py
```

The [squad pilots](../../tests/pilot/clients.rs) write tapes for three and four players. The [pair test](../../tests/duo.rs) supplies the two-player tape. Each tape stores the seed, entry, roster, applied controls and final digest. It contains no invitations or reconnect tickets. [Playback](../../src/online/replay.rs) checks the recording before [capture](../../examples/capture.rs) renders each camera. Every selected tick has 800 stereo samples at 48 kHz. The mix favors each courier’s side of the screen.

| Players | Replay option | Round 31 tick | Tape and output folder |
| ---: | --- | ---: | --- |
| 4 | `--players 4` (default) | 10,163 | `target/squad` |
| 3 | `--players 3` | 11,088 | `target/squad/trio` |
| 2 | `--players 2` | 11,606 | `target/duo` |

Each folder holds `court.duo`, native camera tracks under `reel` and the two H.264 films with stereo AAC under `results`. The four-player edit shows six excerpts in 30 seconds at the game’s original speed. The compositor verifies the frame count, BT.709 tags and audio duration before replacing a film.

For a phone-sized preview, keep the four native tracks and run `uv run video/duo/highlights.py`. This cuts between the four players over 24 seconds at 1280 × 784. Each shot uses that courier’s own stereo sound for the exact ticks shown. The color strip names the active camera. The output is `target/squad/results/overslop-highlights.mp4`.

When game rules change, check the scenes and the end tick before updating the tape digest and cut list together. Use `--reuse-tracks` with the matching player count to change captions or the mix without capturing again. Run `uv run --with numpy --with Pillow python -B video/duo/test_compose.py` to verify that a late image keeps its correct timestamp and camera.
