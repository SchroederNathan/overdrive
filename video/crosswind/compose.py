# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "Pillow"]
# ///
"""Recreate the Crosswind gameplay reel and two-browser match from original captures."""

import argparse
import json
import os
import re
import subprocess as sp
import sys
import wave
from bisect import bisect_right
from pathlib import Path
from tempfile import TemporaryDirectory

import numpy as np
from PIL import Image, ImageDraw

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parent / "duo"))
from compose import FFMPEG, check, label, require

root = here.parents[1]
output = root / "target/crosswind"
tracks = output / "takes"
results = output / "results"
fps = 60
ink, gold, teal, paper = "#091424", "#ffcc32", "#64e4df", "#fffae9"
# Inclusive tick ranges. No change of camera, movement speed or field of view.
cuts = [
    ("glasshouse", 208, 381, "01   GLASSHOUSE", "LAUNCH PAD   /   CABLE SWING"),
    ("bridge", 190, 352, "02   SUN BRIDGE", "SPEED STRIP   /   CLOCK SWING"),
    ("market", 286, 406, "03   MARKET", "UPDRAFT   /   AWNINGS"),
    ("teams", 2109, 2214, "TEAM DEATHMATCH", "4 v 4   /   FIRST TO 40"),
    ("teams", 3767, 3967, "TEAM DEATHMATCH", "4 v 4   /   FIRST TO 40"),
    ("teams", 8560, 8813, "TEAM DEATHMATCH", "4 v 4   /   FIRST TO 40"),
    ("free", 2266, 2523, "FREE FOR ALL", "8 PLAYERS   /   FIRST TO 20"),
    ("free", 2610, 2756, "FREE FOR ALL", "8 PLAYERS   /   FIRST TO 20"),
    ("teams", 9979, 10184, "TEAM DEATHMATCH", "4 v 4   /   GLASSHOUSE"),
    ("teams", 15764, 15933, "TEAM DEATHMATCH", "4 v 4   /   FINAL SCORE"),
]
bt709 = (
    "scale=out_color_matrix=bt709:out_range=limited,format=yuv420p,"
    "setparams=range=limited:color_primaries=bt709:color_trc=bt709:colorspace=bt709"
)
tags = [
    "-colorspace",
    "bt709",
    "-color_trc",
    "bt709",
    "-color_primaries",
    "bt709",
    "-color_range",
    "tv",
]


def capture():
    rev = re.search(
        '^engine = "([0-9a-f]{40})"', (root / "Cargo.toml").read_text(), re.MULTILINE
    )[1]
    binary = Path(
        os.environ.get(
            "OVERSLOP_CAPTURE", root / "target" / rev / "debug/examples/capture"
        )
    )
    require(
        binary.is_file(),
        "Missing capture. fix: build the native capture example and set OVERSLOP_CAPTURE.",
    )
    tracks.mkdir(exist_ok=True, parents=True)
    for name in dict.fromkeys(row[0] for row in cuts):
        script = here / (name + ".script")
        order = sorted(
            t for source, a, b, *_ in cuts if name == source for t in range(a, b + 1)
        )
        last = max(int(line.split()[0]) + 1 for line in script.read_text().splitlines())
        require(
            len(order) == len(set(order)),
            "Overlapping shots. fix: select each source tick once.",
        )
        print(name, len(order), "frames", flush=True)
        with (
            (tracks / (name + ".log")).open("w") as log,
            sp.Popen(
                [
                    binary,
                    "1600",
                    "900",
                    str(max(order[-1], last)),
                    script,
                    tracks / (name + ".wav"),
                    "--at",
                    ",".join(map(str, order)),
                ],
                stdout=sp.PIPE,
                stderr=log,
            ) as source,
        ):
            sp.run(
                [
                    *FFMPEG,
                    "-f",
                    "rawvideo",
                    "-pix_fmt",
                    "rgba",
                    "-video_size",
                    "1600x900",
                    "-framerate",
                    str(fps),
                    "-i",
                    "pipe:0",
                    "-vf",
                    bt709,
                    "-an",
                    "-c:v",
                    "libx264",
                    "-threads",
                    "3",
                    "-crf",
                    "13",
                    "-preset",
                    "veryfast",
                    *tags,
                    tracks / (name + ".mp4"),
                ],
                stdin=source.stdout,
                check=True,
            )
            require(source.wait() == 0, "Capture failed. fix: check the take log.")
        logged = [
            int(x)
            for x in re.findall(
                r"^tick (\d+) ", (tracks / (name + ".log")).read_text(), re.MULTILINE
            )
        ]
        require(
            logged == order,
            "Missing source frame. fix: capture the entire selected range.",
        )


def strip(width, title, detail, source):
    banner = Image.new("RGB", (width, 80), ink)
    draw = ImageDraw.Draw(banner)
    draw.polygon([(0, 0), (258, 0), (240, 80), (0, 80)], gold)
    for x in (261, 273, 285):
        draw.polygon([(x, 0), (x + 5, 0), (x - 13, 80), (x - 18, 80)], gold)
    label(banner, (124, 39), "CROSSWIND", 42, ink, "center")
    label(banner, (316, 39), title, 35, paper)
    label(
        banner,
        (width * 0.59, 40),
        detail,
        26,
        teal,
        "center",
        face="DIN Alternate Bold",
        skew=0,
    )
    label(
        banner,
        (width - 26, 40),
        source,
        23,
        paper,
        "right",
        face="DIN Alternate Bold",
        skew=0,
    )
    return banner


def softened(sound, fade=550):
    samples = sound.astype("float32")
    ramp = np.sin(np.linspace(0, np.pi / 2, fade))[:, None] ** 2
    samples[:fade] *= ramp
    samples[-fade:] *= ramp[::-1]
    return np.rint(samples * 0.935).astype("<i2")


def movie(name, size, frames, sound):
    results.mkdir(parents=True, exist_ok=True)
    count = len(sound) // 800
    require(
        len(sound) == count * 800, "Audio is off the tick grid. fix: cut on full ticks."
    )
    with TemporaryDirectory(dir=results) as tmp:
        dest = Path(tmp) / name
        audio = Path(tmp) / "mix.wav"
        with wave.open(str(audio), "wb") as handle:
            handle.setparams((2, 2, 48000, 0, "NONE", ""))
            handle.writeframes(sound.astype("<i2").tobytes())
        command = [
            *FFMPEG,
            "-f",
            "rawvideo",
            "-pixel_format",
            "rgb24",
            "-video_size",
            f"{size[0]}x{size[1]}",
            "-framerate",
            "60",
            "-i",
            "pipe:0",
            "-i",
            audio,
            "-vf",
            bt709,
            "-c:v",
            "libx264",
            "-crf",
            "16",
            "-threads",
            "4",
            "-preset",
            "fast",
            *tags,
            "-c:a",
            "aac",
            "-b:a",
            "192k",
            "-movflags",
            "+faststart",
            dest,
        ]
        with sp.Popen(command, stdin=sp.PIPE) as proc:
            with proc.stdin:
                for pixels in frames:
                    require(
                        len(pixels) == size[0] * size[1] * 3,
                        "Unexpected dimensions. fix: repeat the source capture.",
                    )
                    proc.stdin.write(pixels)
            require(
                proc.wait() == 0,
                "Encode failed. fix: check FFmpeg audio and video support.",
            )
        check(dest, count, size)
        dest.replace(results / name)
        print(name, count, "frames", round(count / fps, 2), "seconds", flush=True)


def native_frames():
    banner = strip(
        1600,
        "HARBOR FESTIVAL",
        "THREE LANES    /    78 x 52 M",
        "BLENDER    /    FLYTHROUGH",
    ).tobytes()
    for i in range(1, 151):
        with Image.open(output / "crane" / f"{i:04}.png") as src:
            frame = src.convert("RGB").tobytes() + banner
        yield frame
        yield frame
    offsets = {}
    for name, a, b, title, detail in cuts:
        start = offsets.get(name, 0)
        offsets[name] = start + b - a + 1
        bar = strip(1600, title, detail, "PRACTICE    /    7 BOTS").tobytes()
        cmd = [
            *FFMPEG,
            "-threads",
            "2",
            "-i",
            tracks / (name + ".mp4"),
            "-vf",
            f"trim=start_frame={start}:end_frame={offsets[name]},scale=in_color_matrix=bt709:out_range=full",
            "-fps_mode",
            "passthrough",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgb24",
            "pipe:1",
        ]
        with sp.Popen(cmd, stdout=sp.PIPE) as src:
            for _ in range(a, b + 1):
                yield src.stdout.read(1600 * 900 * 3) + bar
            require(src.wait() == 0, "Decoding failed. fix: capture fresh takes.")


def native():
    audio = []
    for name, a, b, *_ in [("bridge", 1, 300), *cuts]:
        with wave.open(str(tracks / (name + ".wav")), "rb") as src:
            require(
                (src.getframerate(), src.getnchannels(), src.getsampwidth())
                == (48000, 2, 2),
                "Unexpected sample format. fix: record stereo 48 kHz WAV files.",
            )
            src.setpos((a - 1) * 800)
            part = np.frombuffer(src.readframes((b - a + 1) * 800), "<i2").reshape(
                -1, 2
            )
            require(
                len(part) == (b - a + 1) * 800,
                "Short soundtrack. fix: capture the full turn.",
            )
            audio.append(softened(part))
    movie("Crosswind.mp4", (1600, 980), native_frames(), np.concatenate(audio))


def match(path, teams):
    def read(p):
        return json.loads((path / p).read_text())

    report = read("browser.json")
    require(
        report["mode"] == ("teams" if teams else "free")
        and report.get("finish")
        and report["browsers"] == 2
        and report["pilots"] == 6
        and all(c["round"] == 2 for c in report["clients"]),
        "Incomplete match. fix: record two browsers and six pilots through the rematch.",
    )
    # Sort on the browser presentation clock. Keep each JPEG's original index.
    cameras = [
        sorted((t, i) for i, t in enumerate(read(f"film/{slot}/times.json")))
        for slot in (0, 1)
    ]
    sound = next(t for t, state, _ in read("film/0/audio.json") if state == "running")
    start = max(camera[0][0] for camera in cameras)
    stop = min(camera[-1][0] for camera in cameras)
    audio = sp.check_output(
        [
            *FFMPEG,
            "-i",
            path / "film/0/audio.webm",
            "-af",
            "aresample=async=1:first_pts=0",
            "-ac",
            "2",
            "-ar",
            "48000",
            "-f",
            "s16le",
            "pipe:1",
        ]
    )
    data = np.frombuffer(audio, "<i2").reshape((-1, 2))
    # The team cameras meet under the dial. Cut from the first solo rush to the next life.
    slices = [(0, 425)] if teams else [(0, 162), (348, 213)]
    width = 1920
    header = Image.new("RGB", (width, 60), ink)
    draw = ImageDraw.Draw(header)
    for i, (name, side, color) in enumerate(
        [("SOL", "SUN", gold), ("TIDE", "SURF", teal)]
    ):
        x = 960 * i
        draw.polygon([(x, 0), (x + 80, 0), (x + 66, 60), (x, 60)], color)
        draw.rectangle((x, 56, x + 960, 60), color)
        label(header, (x + 35, 28), f"{i + 1:02}", 28, ink, "center")
        label(header, (x + 94, 28), name, 35, color)
        label(
            header, (x + 930, 28), side if teams else "FREE FOR ALL", 26, paper, "right"
        )
    title = (
        "4 v 4    /    TEAM DEATHMATCH" if teams else "8 PLAYER    /    FREE FOR ALL"
    )
    banner = strip(
        width,
        title,
        "TWO WEBGPU VIEWS   +   SIX SOCKET PILOTS",
        "LOCAL SERVER    /    GAME AUDIO",
    )
    clock = []
    mix = []
    for offset, count in slices:
        a = start + offset / fps
        b = a + count / fps
        first = round((a - sound) * 48000)
        end = first + 800 * count
        require(
            sound <= a and b <= stop and end <= len(data),
            "Short recording. fix: record both cameras with at least 10 seconds of audio.",
        )
        clock.extend(a + j / fps for j in range(count))
        mix.append(softened(data[first:end], 2100))

    def replay():
        image = Image.new("RGB", (width, 680), ink)
        image.paste(header)
        image.paste(banner, (0, 600))
        for t in clock:
            for slot, camera in enumerate(cameras):
                _, index = camera[bisect_right(camera, (t, len(camera))) - 1]
                with Image.open(path / f"film/{slot}/{index}.jpg") as frame:
                    require(
                        frame.size == (1280, 720),
                        "Wrong viewport. fix: use two desktop cameras.",
                    )
                    image.paste(
                        frame.resize((960, 540), Image.Resampling.LANCZOS),
                        (slot * 960, 60),
                    )
            yield image.tobytes()

    return replay(), np.concatenate(mix)


def online(teams, free):
    from itertools import chain, repeat

    openings = [match(teams, True), match(free, False)]
    # The two final standings come from the same rooms as the excerpts.
    end = Image.new("RGB", (1920, 680), ink)
    for i, (folder, title) in enumerate(
        ((teams, "TEAM DEATHMATCH"), (free, "FREE FOR ALL"))
    ):
        label(end, (480 + i * 960, 30), title, 34, (gold, teal)[i], "center")
        with Image.open(folder / "result.png") as shot:
            end.paste(shot.resize((960, 540), Image.Resampling.LANCZOS), (i * 960, 60))
    end.paste(
        strip(
            1920,
            "FINAL SCORES",
            "BOTH ROOMS REACHED THE REMATCH",
            "LOCAL SERVER    /    TWO MATCHES",
        ),
        (0, 600),
    )
    tail = 160
    movie(
        "Crosswind-online.mp4",
        (1920, 680),
        chain(*(part for part, _ in openings), repeat(end.tobytes(), tail)),
        np.concatenate(
            [*(mix for _, mix in openings), np.zeros((800 * tail, 2), dtype="<i2")]
        ),
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument(
        "--capture", action="store_true", help="Record native gameplay and audio."
    )
    cli.add_argument(
        "--native",
        action="store_true",
        help="Join the Blender camera and native gameplay.",
    )
    cli.add_argument(
        "--online",
        type=Path,
        nargs=2,
        metavar=("TEAMS", "FREE"),
        help="Two completed browser recordings.",
    )
    args = cli.parse_args()
    if not (args.capture or args.native or args.online):
        cli.error("No tracks selected. fix: use --capture, --native or --online.")
    if args.capture:
        capture()
    if args.native:
        native()
    if args.online:
        online(*args.online)
