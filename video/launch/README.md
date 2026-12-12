# Launch trailer movement takes

These keyboard and mouse replays drive the normal 60 Hz simulation. They were filmed at game revision `5b7a612`. Run each take from tick zero so purchases, cooldowns and momentum carry into the shot. Frame numbers start at zero. The last frame is included.

| Trailer time | Input file | Entry | Total ticks | Frames used | Movement |
| --- | --- | ---: | ---: | ---: | --- |
| 1.6–3.6 s | [Rust Ridge](rust-ridge.script) | 4 | 129 | 9–128 | Mantle the freight platform, jump the rail, dodge and slide on landing. |
| 3.6–5.6 s | [Wall kick](wall-kick.script) | 0 | 129 | 9–128 | Buy Air Step, accelerate from a walk through sprint and tactical sprint, slide, jump into a wall run, kick off and jump again in the air. |
| 5.6–8.0 s | [Oasis swing](oasis-swing.script) | 0 | 388 | 244–387 | Clear the opening wave, equip Arc Comet, grapple past the falls, slide onto the launch pad and dodge in midair. |

To review the last take with the game HUD and audio, run the following from the repository root with FFmpeg available.

```sh
cargo run --locked --release --example capture -- 1280 720 388 video/launch/oasis-swing.script target/swing.wav --entry 0 |
  ffmpeg -y -loglevel error -f rawvideo -pixel_format rgba -video_size 1280x720 -framerate 60 -i pipe:0 \
    -vf 'trim=start_frame=244,setpts=PTS-STARTPTS' -pix_fmt yuv420p -c:v libx264 target/swing-picture.mp4
ffmpeg -y -loglevel error -i target/swing-picture.mp4 -i target/swing.wav \
  -af 'atrim=start_sample=195200,asetpts=PTS-STARTPTS' -c:v copy -c:a aac target/swing.mp4
```

For either other take, use the entry and tick count in the table, trim the first nine frames and skip 7,200 audio samples. Each frame corresponds to 800 samples per channel at 48 kHz.
