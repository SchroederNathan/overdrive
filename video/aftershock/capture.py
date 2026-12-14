# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy"]
# ///
"""Render the Aftershock game takes to target/relay/video.

Capture full speed at 2880 by 1620. Downsample the color planes together
to keep the ink strokes intact until the final 4:2:0 delivery encode.
"""

import os
import subprocess
import sys
from math import atan2, cos, hypot, pi, sin
from pathlib import Path

import numpy as np

OUT = Path("target/relay")
VICTORY = Path("target/pilot/victory.script")
INPUT = Path("video/slipstream")
VIDEO = OUT / "video"


def lerp(a, b, t):
    return np.array(a) * (1 - t) + np.array(b) * t


def arc(a, b, c, t):
    return lerp(lerp(a, b, t), lerp(b, c, t), t)


def cubic(a, b, c, d, t):
    return lerp(arc(a, b, c, t), arc(b, c, d, t), t)


def soft(t):
    t = max(0, min(1, t))
    return t * t * (3 - 2 * t)


def cam(e, u, roll=0, f=0.97):
    x, y, z = np.subtract(u, e)
    return [*e, atan2(x, y), atan2(z, hypot(x, y)), roll, f]


def aerial(t):
    # Glide across the shipyard, thread the two suspended bridges, turn to the double arch.
    p = 0.66 * t + 0.34 * t * t
    return cam(
        cubic((-198, 249, 110), (-160, 183, 103), (-90, 140, 68), (-52, 93, 53), p),
        arc((-72, 158, 61), (-5, 162, 33), (40, 52, 16), t),
        0.071 - 0.225 * soft(t),
        1.014 + 0.147 * t,
    )


def hook(t):
    p = t**1.15
    c = np.array([-13.4, 0.77, 3.55])
    a = 0.42 + 1.27 * t
    r = 10.9 + 10.0 * p
    return cam(
        c + [r * sin(a), -r * cos(a), -2.44 + 10.78 * p],
        c + [0.0, -1.83 * p, 1.56 - 2.15 * p],
        -0.066 + 0.155 * t,
        1.053 + 0.128 * t,
    )


def portal(t):
    p = 0.53 * t + 0.47 * t * t
    return cam(
        arc((4, 664, 28), (-2, 672, 34), (0, 704, 25), p),
        [0, 690 + 55 * p, 32.98 - 6.0 * p],
        -0.13 * cos(pi * t),
        0.984 + 0.025 * t,
    )


def spin(t):
    c = np.array([5.65, 735.1, 30.7])
    a = -1.39 + 1.57 * t
    r = 32.5 - 6.0 * t
    return cam(
        c + [r * sin(a), -r * cos(a), -7.0 + 24.0 * t],
        c + [0.0, -3.1, 1.65 - 4.0 * t],
        0.145 - 0.28 * t,
        1.075 + 0.19 * t,
    )


def incoming(t):
    p = 0.45 * t + 0.55 * t * t
    c = np.array([0.0, -23.4, 7.0])
    a = 2.16 + 1.13 * soft(t)
    r = 32 - 14 * p
    return cam(
        c + [r * sin(a), -r * cos(a), 17.0 - 19.0 * t],
        c + [1.5, 3.0 * (1 - t), 0.1],
        -0.116 + 0.267 * t,
        1.08,
    )


def coronation(t):
    p = t**0.89
    c = np.array([0.0, 757.0, 36.6])
    a = -0.71 + 0.99 * t
    r = 36.0 - 13.0 * p
    return cam(
        c + [r * sin(a), -r * cos(a), -11.7 + 6.2 * t],
        c + [0.0, 0.0, -1.0 - 0.74 * p],
        -0.092 + 0.213 * t,
        1.038 + 0.086 * t,
    )


def crown(t):
    # Travel up past the chest as the eclipse clears the King's crown.
    p = 0.91 * t + 0.09 * t * t
    c = np.array([5.60252, 732.836, 19.8625])
    a = 0.224 - 0.701 * p
    r = 20.1 - 10.01 * p
    return cam(
        c + [r * sin(a), -r * cos(a), 7.3 + 12.9 * p],
        c + [-1.13, -2.7, 16.86 + 3.12 * p],
        -0.167 + 0.291 * p,
        1.004 - 0.176 * p,
    )


def finale(t):
    p = t**1.83
    c = np.array([11.33, 734.05, 35.6])
    a = -1.43 + 0.704 * soft(t)
    r = 26 - 11.74 * p
    return cam(
        c + [r * sin(a), -r * cos(a), -13.5 + 11.6 * p],
        c + [0.2 * p, -2.62 * p, -1.55 + 2.0 * p],
        0.19 - 0.14 * t,
        1.017 - 0.089 * p,
    )


# The launch, turn and landing are the same in the three vault recordings.
# The inventory choice changes at the start, while the shop is open.
TAKES = {
    "stretch": (0, 171, aerial),
    "skimmer": (17, 242, None),
    "double-hook": (25, 286, None),
    "vault5": (16, 166, None),
    "vault4": (16, 166, None),
    "vault7": (16, 166, None),
    "shock": (1413, 1486, hook),
    "jump": (1476, 1548, None),
    "incoming": (8470, 8560, incoming),
    "overhead": (8533, 8627, None),
    "portal": (13405, 13565, portal),
    "ascend": (13590, 13683, coronation),
    "royal": (14391, 14531, None),
    "spin": (14490, 14580, spin),
    "leap": (14544, 14664, None),
    "crown": (14685, 14734, crown),
    "finish": (14754, 14854, None),
    "finale": (14812, 14854, finale),
}


def clip(source, end):
    return "".join(
        row + "\n" for row in source.read_text().splitlines() if row.strip() and int(row.split()[0]) < end
    )


def events(name, first, end):
    if name == "stretch":
        return "", 0
    if name in ("skimmer", "double-hook"):
        return clip(INPUT / (name + ".script"), end), 7 if name == "double-hook" else 0
    if name.startswith("vault"):
        return clip(Path(__file__).with_name("vault.script"), end).replace("Digit7", "Digit" + name[-1]), 4
    if name == "royal":
        return clip(VICTORY, first) + clip(Path(__file__).with_name("royal.tail"), end), 0
    return clip(VICTORY, end), 0


def capture(name):
    first, end, path = TAKES[name]
    text, entry = events(name, first, end)
    record(name, first, end, path, text, entry, OUT)


def record(name, first, end, path, text, entry, out):
    """Replay through end and record [first, end). Audio retains the pre-roll."""
    tracks, video = out / "tracks", out / "video"
    tracks.mkdir(exist_ok=True, parents=True)
    video.mkdir(exist_ok=True, parents=True)
    script = tracks / f"{name}.script"
    script.write_text(text)
    env = dict(os.environ, FIRST=str(first))
    for k in ("CAMERA", "SHOW_HUD"):
        env.pop(k, None)
    if path:
        camera = tracks / f"{name}.txt"
        np.savetxt(camera, [path(t) for t in np.linspace(0, 1, end - first)], fmt="%.7f")
        env["CAMERA"] = str(camera)
    cmd = [
        "target/release/examples/director",
        "2880",
        "1620",
        str(end),
        script,
        video / f"{name}.wav",
        "--entry",
        str(entry),
    ]
    encode = [
        "ffmpeg",
        "-v",
        "error",
        "-y",
        "-f",
        "rawvideo",
        "-framerate",
        "60",
        "-pixel_format",
        "rgba",
        "-video_size",
        "2880x1620",
        "-i",
        "pipe:0",
        "-an",
        "-vf",
        "scale=1920:1080:flags=lanczos:out_color_matrix=bt709,format=yuv444p",
        "-colorspace",
        "bt709",
        "-color_trc",
        "bt709",
        "-color_primaries",
        "bt709",
        "-c:v",
        "libx264",
        "-preset",
        "veryfast",
        "-crf",
        "9",
        "-threads",
        "6",
        video / f"{name}.mp4",
    ]
    with (
        subprocess.Popen(cmd, env=env, stdout=subprocess.PIPE) as source,
        subprocess.Popen(encode, stdin=source.stdout) as encoder,
    ):
        source.stdout.close()
        if encoder.wait() or source.wait():
            raise SystemExit(f"Failed to capture {name}. fix: check the game build and FFmpeg")
    print(name, end - first, "frames", flush=True)


if __name__ == "__main__":
    for take in sys.argv[1:] or TAKES:
        capture(take)
