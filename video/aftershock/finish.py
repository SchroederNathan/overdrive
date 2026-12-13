# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "pillow", "resvg-py", "opencv-python-headless>=4.11"]
# ///
"""Composite full-resolution RGB frames and deliver a 60 fps MP4."""

import argparse
import json
import subprocess
import sys
from itertools import pairwise
from pathlib import Path

sys.dont_write_bytecode = True

import cv2 as cv
import numpy as np
from ink import H, W, paint, wipe
from timeline import CUTS, END, FPS, HOLD, RATE, RENDERS, SAMPLES, capture, check
from title import ease

OUT = capture.OUT
BOARDS = OUT / "online"
DEST = Path("video/OVERSLOP-Aftershock.mp4")
# Frame of the incoming cut, handles from the right and left of the join.
OVERLAP = {72: (0, 4), 270: (6, 0), 480: (6, 0), 675: (3, 3), 720: (3, 3)}


def decode(cut, start, end):
    """Read exactly the requested ticks even on clips with B frames."""
    origin = min(start, HOLD - 1)
    first = cut.first + origin - cut.at - capture.TAKES[cut.name][0]
    count = min(end, HOLD) - origin
    assert first >= 0 and count > 0
    cmd = [
        "ffmpeg",
        "-v",
        "error",
        "-xerror",
        "-threads",
        "3",
        "-i",
        capture.VIDEO / f"{cut.name}.mp4",
        "-vf",
        f"trim=start_frame={first}:end_frame={first + count},scale=in_color_matrix=bt709,format=rgb24",
        "-an",
        "-threads",
        "2",
        "-f",
        "rawvideo",
        "pipe:1",
    ]
    with subprocess.Popen(cmd, stdout=subprocess.PIPE) as decoder:
        for f in range(start, end):
            if f == start or f < HOLD:
                raw = decoder.stdout.read(W * H * 3)
                if len(raw) != W * H * 3:
                    raise SystemExit(f"Short take at {f}. fix: run capture.py {cut.name}")
                pic = np.frombuffer(raw, dtype="uint8").reshape((H, W, 3))
            yield f, pic
        if decoder.stdout.read() or decoder.wait():
            raise SystemExit(f"Decoder failed. fix: run capture.py {cut.name}")


def set_frames(start, end):
    for f in range(start, end):
        path = OUT / "shoot" / f"{f:04d}.png"
        pic = cv.imread(str(path), cv.IMREAD_COLOR_RGB)
        if pic is None or pic.shape != (H, W, 3):
            raise SystemExit(f"Missing full-size frame {f}. fix: render it with render.py")
        yield f, pic


def sequences():
    # Join adjacent portions of the same Cycles take even when devices on
    # the set switch to a different game recording in the middle of the shot.
    points = {c.at for c in CUTS} | {i for span in RENDERS for i in span}
    points = {t for t in points if not any(a < t < b for a, b in RENDERS)}
    for a, b in pairwise(sorted(points)):
        if (a, b) in RENDERS:
            yield a, b, None
        else:
            yield a, b, next(c for c in CUTS if c.at == a)


def pictures(lo=0, hi=END):
    pending = {}
    for a, b, cut in sequences():
        start = max(lo, a - OVERLAP.get(a, (0, 0))[0])
        stop = min(hi, b + OVERLAP.get(b, (0, 0))[1])
        if start >= stop:
            continue
        before, after = OVERLAP.get(a, (0, 0))
        frames = decode(cut, start, stop) if cut else set_frames(start, stop)
        for f, pic in frames:
            if f >= b - OVERLAP.get(b, (0, 0))[0]:
                pending[f] = pic
                continue
            if f < a + after:
                old = pending.pop(f)
                u = (f - a + before + 0.5) / (before + after)
                if a in (675, 720):
                    pic = wipe(old, pic, u, a == 720)
                else:
                    t = ease(u)
                    pic = cv.addWeighted(old, 1 - t, pic, t, 0)
            yield f, paint(pic, f, cut is None)
    assert not pending


def composite(first, end):
    BOARDS.mkdir(exist_ok=True, parents=True)
    expected = first
    for f, pic in pictures(first, end):
        assert f == expected
        target = BOARDS / f"{f:04d}.png"
        ok = cv.imwrite(str(target), cv.cvtColor(pic, cv.COLOR_RGB2BGR), [cv.IMWRITE_PNG_COMPRESSION, 1])
        if not ok:
            raise SystemExit(f"Cannot save {target}. fix: check space on the output volume")
        expected += 1
        if expected % 90 == 0 or expected == end:
            print("Composited through frame", f, flush=True)
    assert expected == end


def streams(path):
    data = subprocess.check_output(["ffprobe", "-v", "error", "-show_streams", "-of", "json", path])
    return {s["codec_type"]: s for s in json.loads(data)["streams"]}


def deliver():
    for f in range(END):
        if not (BOARDS / f"{f:04d}.png").is_file():
            raise SystemExit(f"Frame {f} missing. fix: run finish.py frames")
    mix = OUT / "mix.wav"
    audio = streams(mix)["audio"] if mix.is_file() else {}
    if (
        audio.get("sample_rate") != str(RATE)
        or audio.get("channels") != 2
        or audio.get("duration_ts") != END * SAMPLES
    ):
        raise SystemExit("Missing or incomplete stereo mix. fix: run music.py followed by mix.py")
    target = OUT / DEST.name
    subprocess.run(
        [
            "ffmpeg",
            "-v",
            "error",
            "-xerror",
            "-y",
            "-framerate",
            str(FPS),
            "-start_number",
            "0",
            "-threads",
            "3",
            "-t",
            str(END / FPS),
            "-i",
            BOARDS / "%04d.png",
            "-i",
            mix,
            "-map",
            "0:v",
            "-map",
            "1:a",
            "-vf",
            (
                "scale=out_color_matrix=bt709:flags=lanczos+accurate_rnd,format=yuv420p,"
                "setparams=color_primaries=bt709:color_trc=bt709:colorspace=bt709"
            ),
            "-colorspace",
            "bt709",
            "-color_trc",
            "bt709",
            "-color_primaries",
            "bt709",
            "-c:v",
            "libx264",
            "-profile:v",
            "high",
            "-level:v",
            "4.2",
            "-preset",
            "slow",
            "-crf",
            "17",
            "-maxrate",
            "23M",
            "-bufsize",
            "32M",
            "-g",
            "120",
            "-threads",
            "6",
            "-c:a",
            "aac",
            "-b:a",
            "320k",
            "-movflags",
            "+faststart",
            "-metadata",
            "title=OVERSLOP | Aftershock",
            "-metadata",
            "comment=Captured in OVERSLOP on Expo Exact3. Device scenes rendered in Blender.",
            target,
        ],
        check=True,
    )
    tracks = streams(target)
    if any(tracks["video"].get(k) != "bt709" for k in ("color_space", "color_transfer", "color_primaries")):
        raise SystemExit("Incomplete BT.709 metadata. fix: check the output filter and libx264 settings")
    if int(tracks["video"]["nb_frames"]) != END or any(
        abs(float(s["duration"]) - END / FPS) > 1 / RATE for s in tracks.values()
    ):
        raise SystemExit("Incomplete export. fix: check the frame sequence and stereo mix and re-encode")
    target.replace(DEST)
    print(DEST, DEST.stat().st_size, "bytes")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("step", choices=("frames", "encode", "all"), nargs="?", default="all")
    parser.add_argument("--range", nargs=2, type=int, metavar=("FIRST", "END"), default=[0, END])
    args = parser.parse_args()
    check()
    if not 0 <= args.range[0] < args.range[1] <= END:
        parser.error(f"fix: use zero-based frame bounds in [0, {END}]")
    if args.step != "encode":
        composite(*args.range)
    if args.step != "frames":
        deliver()
