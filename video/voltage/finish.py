# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "pillow", "resvg-py", "opencv-python-headless>=4.11"]
# ///
"""Render the edit from the 4:4:4 takes, preserving a 60 Hz timeline."""

import json
import subprocess
from math import cos, sin
from random import Random

import cv2 as cv
import numpy as np
from takes import EDIT, END, HOLD, MOVIE, OUT, TITLE, check, sequence

# isort: split

import printshop
from ink import H, W, grade, move, shutter, streaks

CONTACTS = (
    38,
    61,
    91,
    149,
    171,
    217,
    309,
    339,
    415,
    457,
    503,
    561,
    610,
    656,
    688,
    720,
    831,
    854,
    893,
    942,
    1004,
    1078,
    1115,
    1217,
    1263,
    1287,
    1335,
    1395,
    1495,
    1557,
    1599,
)
BIG = (
    38,
    149,
    309,
    457,
    503,
    561,
    610,
    656,
    720,
    831,
    893,
    1004,
    1115,
    1263,
    1395,
    1557,
)


def frames(take, end):
    path = OUT / "video" / f"{take.name}.mp4"
    cmd = [
        "ffmpeg",
        "-v",
        "error",
        "-xerror",
        "-nostdin",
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
    with subprocess.Popen(cmd, stdout=subprocess.PIPE) as source:
        for _ in range(end - take.first + take.handle):
            raw = source.stdout.read(W * H * 3)
            if len(raw) != W * H * 3:
                raise SystemExit(
                    f"Short take {take.name}. fix: recapture with takes.py"
                )
            yield np.frombuffer(raw, np.uint8).reshape(H, W, 3)
        if source.stdout.read() or source.wait():
            raise SystemExit(
                f"Unexpected length of {take.name}. fix: recapture with takes.py"
            )


def impact(pic, f, center):
    # Short-lived shards on the outer frame keep the gameplay readable.
    age = f - center
    if not 0 <= age < 12:
        return pic
    shade = (1 - age / 12) ** 2
    large = center in BIG
    punch = (0.048 if large else 0.023) * shade
    pic = move(
        pic,
        1 + punch,
        115 * punch * sin(age * 1.77),
        102 * punch * cos(age * 1.28),
        3.47 * punch * sin(age * 1.63),
    )
    if not large:
        return pic
    tint = (
        printshop.PINK
        if center in (610, 831, 1395, 1557)
        else printshop.CYAN
        if center >= 850
        else printshop.GOLD
    )
    pic = streaks(pic, age, 0.50 * shade, tint=tint)
    rng = Random(center)
    for _ in range(28):
        a = rng.uniform(0, 6.2832)
        d = rng.uniform(0.36, 0.88) + age * rng.uniform(0.03, 0.085)
        length = rng.uniform(0.018, 0.11) * shade
        x, y = cos(a), sin(a)
        k = length * 85

        def point(r, t, x=x, y=y):
            return int(W * 0.5 + W * 0.5 * r * x - t * y), int(
                H * 0.5 + H * 0.5 * r * y + t * x
            )

        tri = [
            point(d, 0),
            point(d + length * 0.87, k),
            point(d + length, 0),
            point(d + length * 0.65, -0.45 * k),
        ]
        cv.fillConvexPoly(
            pic,
            np.int32(tri),
            rng.choice([tint, printshop.WHITE, printshop.DARK]),
            cv.LINE_AA,
        )
    return pic


def action():
    plate = {}
    for take, end in sequence():
        for i, img in enumerate(frames(take, end)):
            f = take.at + i
            if take.handle and i >= end - take.first:
                plate[(take.name, i - 60)] = img
                continue
            if 700 <= f < 740:
                img = printshop.panels(
                    img,
                    plate["pulse", f - 700],
                    plate["prism", f - 700],
                    f - 700,
                )
            if f == 739:
                plate.clear()
            frame = grade(img, 1300 if f >= 1160 or 580 <= f < 740 else 0, False)
            for c in CONTACTS:
                if c <= f < c + 12:
                    frame = impact(frame, f, c)
            # A tapered blur at the rim carries the direction of travel across cuts.
            distance = min(abs(f - t.at) for t in EDIT[1:])
            if distance < 7:
                weight = (1 - distance / 7) ** 2
                frame = shutter(move(frame, 1 + 0.041 * weight), 0.57 * weight)
            if f < 5:
                frame = cv.convertScaleAbs(frame, alpha=0.57 + 0.086 * f)
            yield f, frame


def film():
    for i, frame in action():
        yield i, frame
    print_plate = printshop.king(frame)
    for i in range(HOLD, TITLE):
        u = (i - HOLD) / (TITLE - HOLD)
        hold = move(print_plate, 1 + 0.132 * u * u, 0, -62 * u * u)
        yield i, streaks(hold, i - HOLD, 0.62, (0.462, 0.692), printshop.PINK)
    for i in range(TITLE, END):
        yield i, printshop.title(print_plate, i - TITLE)


def verify(path):
    video, audio = json.loads(
        subprocess.check_output(
            ["ffprobe", "-v", "error", "-show_streams", "-of", "json", path]
        )
    )["streams"]
    assert all(
        video[k] == "bt709"
        for k in ("color_space", "color_transfer", "color_primaries")
    )
    assert video["avg_frame_rate"] == "60/1" and int(video["nb_frames"]) == END
    assert video["codec_name"] == "h264" and (video["width"], video["height"]) == (W, H)
    assert (
        audio["codec_name"] == "aac"
        and audio["sample_rate"] == "48000"
        and audio["channels"] == 2
    )
    assert float(audio["duration"]) == float(video["duration"]) == END / 60


def encode():
    check()
    tmp = MOVIE.with_suffix(".work.mp4")
    cmd = [
        "ffmpeg",
        "-v",
        "error",
        "-y",
        "-nostdin",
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
        "-crf",
        "14",
        "-threads",
        "6",
        "-preset",
        "slow",
        "-maxrate",
        "37M",
        "-bufsize",
        "45M",
        "-g",
        "100",
        "-c:a",
        "aac",
        "-b:a",
        "256k",
        "-movflags",
        "+faststart",
        "-metadata",
        "title=OVERSLOP | Voltage",
        tmp,
    ]
    with subprocess.Popen(cmd, stdin=subprocess.PIPE) as encoder:
        for n, (i, pic) in enumerate(film()):
            assert n == i and pic.shape == (H, W, 3) and pic.dtype == np.uint8
            encoder.stdin.write(pic.tobytes())
            if i % 100 == 0:
                print(i, flush=True)
            if i == 1710:
                poster = cv.resize(pic, (1600, 900), interpolation=cv.INTER_AREA)
                assert cv.imwrite(
                    str(OUT / "poster.jpg"),
                    poster[:, :, ::-1],
                    [cv.IMWRITE_JPEG_QUALITY, 94],
                )
        assert n + 1 == END
        encoder.stdin.close()
        if encoder.wait():
            raise SystemExit("Encoding failed. fix: check space and FFmpeg codecs")
    verify(tmp)
    tmp.replace(MOVIE)
    print(MOVIE)


if __name__ == "__main__":
    encode()
