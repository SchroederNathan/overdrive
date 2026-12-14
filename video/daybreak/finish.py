# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "scipy", "pillow", "resvg-py", "opencv-python-headless>=4.11"]
# ///
"""Finish the edit in RGB. Only decoded handles and the current frame stay resident."""

import argparse
import json
import subprocess
from pathlib import Path

import cv2 as cv
import numpy as np
from takes import END, HOLD, OUT, TITLE, check, sequence

# isort: split
import card
from ink import H, W, grade, move, print_hold, shutter, streaks, wipe

MOVIE = Path("target/daybreak/OVERSLOP-Daybreak.mp4")


def decode(name, length):
    path = OUT / "video" / f"{name}.mp4"
    cmd = [
        "ffmpeg",
        "-nostdin",
        "-v",
        "error",
        "-xerror",
        "-threads",
        "3",
        "-i",
        path,
        "-an",
        "-vf",
        "scale=in_color_matrix=bt709,format=rgb24",
        "-threads",
        "2",
        "-f",
        "rawvideo",
        "pipe:1",
    ]
    with subprocess.Popen(cmd, stdout=subprocess.PIPE) as decoder:
        for _ in range(length):
            raw = decoder.stdout.read(W * H * 3)
            if len(raw) != W * H * 3:
                raise SystemExit(
                    f"Short recording {name}. fix: rebuild the take with its handles"
                )
            yield np.frombuffer(raw, dtype="uint8").reshape(H, W, 3)
        if decoder.stdout.read() or decoder.wait():
            raise SystemExit(
                f"Length mismatch for {name}. fix: recapture it from this edit"
            )


def action():
    # Match the three vaults in world space, drawing exactly one frame of
    # the same movement under the slanted strip on each side of a cut.
    handles = {}
    for cut, end in sequence():
        before, after = cut.handles
        stop = cut.at + end - cut.first
        for i, image in enumerate(decode(cut.name, end - cut.first + before + after)):
            f = cut.at + i - before
            if f >= stop - after:
                handles[f] = image
                continue
            if i < 2 * before:
                image = wipe(
                    handles.pop(f),
                    image,
                    (i + 1) / (2 * before + 1),
                    cut.name == "vault7",
                )
            yield f, image
    assert not handles


def finish():
    for f, pic in action():
        # Use the shared exterior, sunset and Court palettes.
        palette = 1300 if f >= 1170 else 475 if 405 <= f < 585 else 0
        image = grade(pic, palette, False)
        for impact in (
            98,
            180,
            217,
            259,
            373,
            437,
            541,
            623,
            719,
            925,
            1000,
            1158,
            1220,
            1273,
            1338,
            1528,
            1592,
            1696,
        ):
            d = abs(f - impact)
            if d < 9:
                power = (1 - d / 9) ** 2
                image = shutter(image, 0.44 * power)
                image = move(image, 1 + 0.016 * power)
                if impact in (217, 437, 623, 1000, 1528, 1696):
                    image = streaks(image, f, 0.41 * power)
        if f < 8:
            image = cv.convertScaleAbs(image, alpha=0.36 + 0.08 * f)
        yield f, image

    plate = print_hold(image)
    for f in range(HOLD, TITLE):
        t = (f - HOLD) / (TITLE - HOLD)
        pic = move(plate, 1.001 + 0.145 * t**2)
        yield f, streaks(pic, f - HOLD, 0.74, (0.52, 0.54), (243, 127, 250))
    for i, pic in enumerate(decode("daybreak", END - TITLE)):
        yield TITLE + i, card.title(pic, i)


def encode():
    checkpoint = MOVIE.with_suffix(".work.mp4")
    cmd = [
        "ffmpeg",
        "-v",
        "error",
        "-nostdin",
        "-y",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgb24",
        "-s",
        f"{W}x{H}",
        "-r",
        "60",
        "-i",
        "pipe:0",
        "-i",
        OUT / "mix.wav",
        "-vf",
        (
            "scale=out_color_matrix=bt709:flags=lanczos+accurate_rnd,format=yuv420p,"
            "setparams=color_primaries=bt709:color_trc=bt709:colorspace=bt709"
        ),
        "-color_primaries",
        "bt709",
        "-colorspace",
        "bt709",
        "-color_trc",
        "bt709",
        "-c:v",
        "libx264",
        "-profile:v",
        "high",
        "-level:v",
        "4.2",
        "-threads",
        "6",
        "-crf",
        "15",
        "-preset",
        "slow",
        "-maxrate",
        "32M",
        "-bufsize",
        "40M",
        "-g",
        "120",
        "-c:a",
        "aac",
        "-b:a",
        "256k",
        "-movflags",
        "+faststart",
        "-metadata",
        "title=OVERSLOP | Daybreak",
        checkpoint,
    ]
    with subprocess.Popen(cmd, stdin=subprocess.PIPE) as encoder:
        for n, (f, image) in enumerate(finish()):
            assert n == f and image.shape == (H, W, 3) and image.dtype == np.uint8
            encoder.stdin.write(image.tobytes())
            if n % 180 == 0:
                print(n, flush=True)
        assert n + 1 == END
        encoder.stdin.close()
        if encoder.wait():
            raise SystemExit(
                "Encoding failed. fix: check FFmpeg codecs and output space"
            )
    video, audio = json.loads(
        subprocess.check_output(
            ["ffprobe", "-v", "error", "-show_streams", "-of", "json", checkpoint]
        )
    )["streams"]
    assert all(
        video.get(k) == "bt709"
        for k in ("color_space", "color_transfer", "color_primaries")
    )
    assert video["codec_name"] == "h264" and video["avg_frame_rate"] == "60/1"
    assert int(video["nb_frames"]) == END and (video["width"], video["height"]) == (
        W,
        H,
    )
    assert float(audio["duration"]) == float(video["duration"]) == END / 60
    assert audio["channels"] == 2 and audio["sample_rate"] == "48000"
    checkpoint.replace(MOVIE)
    print(MOVIE, END, "frames")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--reuse-card",
        action="store_true",
        help="Keep the existing Titan Gate recording",
    )
    args = parser.parse_args()
    check()
    if not args.reuse_card:
        card.capture()
    encode()
