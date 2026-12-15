# Two cameras, one run

The two OVERSLOP co-op films show different runs. The live film records two independent Chromium processes playing over WebSockets. The Court film replays an automated 30-round run from both players' cameras. All camera views and game audio come from the running game.

Start at the repository root with [Exact set up](../../README.md#run-locally), a GPU that can run the game, [uv](https://docs.astral.sh/uv/), FFmpeg with libx264 and AAC, and ffprobe. The title strips use the macOS fonts Impact, Arial Black and DIN Alternate Bold. On other systems, set `DUO_FONT` to the absolute path to a bold condensed TrueType font. The compositor uses symlinks for temporary frames.

## Record two browsers

Build [the browser page and server](../../server/README.md#verify-a-local-build) first. Use a fresh capture folder on a fast local disk. The capture writes two JPEG streams while both games run.

```sh
OVERSLOP_RECORD=1 CAPTURE=target/duo/live node web/check-duo.mjs
uv run video/duo/compose.py --live target/duo/live
```

The browser test creates a private invitation, has Tide accept it and checks that the invite has left the page before the recording begins. The two clients enter play, open Build on Sol's screen, pause, resume and rejoin after Tide reloads. The sound comes from Sol's audio worklet. No microphone input is used.

[The compositor](compose.py) aligns the two streams by their capture timestamps, reusing each browser's latest visible image until that browser draws again. The output runs at 60 fps, including held frames. Measure frame production with [the separate browser sample](../../server/README.md#verify-a-local-build).

## Replay the Hollow Court

```sh
OVERSLOP_RECORD=1 cargo test --locked --test duo a_complete_pair_run -- --nocapture
uv run video/duo/compose.py
```

The [paired pilot test](../../tests/duo.rs) saves `target/duo/court.duo` with the seed, entry, applied controls and final digest. It contains no invitations or reconnect tickets. [Playback](../../src/online/replay.rs) checks the recording before [capture](../../examples/capture.rs) renders it once for each seat. The 27.2-second edit shows six excerpts at the game's original speed. Each selected tick has exactly 800 stereo samples at 48 kHz. The mix favors Sol on the left and Tide on the right.

The edit targets the run that reaches round 31 on tick 11,606. When game rules change, verify the scenes and the end tick before updating the tape digest and cut list. Use `--reuse-tracks` to recomposite existing camera tracks after editing only the captions or mix.

Both commands write H.264 and stereo AAC under `target/duo/results`. The compositor verifies the frame count, BT.709 tags and audio duration before replacing a film.
