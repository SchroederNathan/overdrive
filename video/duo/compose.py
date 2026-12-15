# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.5.5", "Pillow==13.0.0"]
# ///
"""Cut synchronized browser captures or up to four native cameras from a checked game replay."""

import argparse
from bisect import bisect_right
from hashlib import sha256
import json
from math import isfinite
import os
from pathlib import Path
import subprocess as sp
from tempfile import TemporaryDirectory
import wave

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
FPS = 60
W, HEADER, CAPTION = 2240, 62, 56
INK, FOG, MUTED = "#0b121f", "#f6f2e8", "#adbacb"
NAMES = ["SOL", "TIDE", "GALE", "EMBER"]
COLORS = ["#ffd05e", "#5be6dc", "#d4abff", "#ff8775"]
# The three pilots finish the same encounters at different times.
HIGHLIGHTS = {
    2: ("duo", "5589259e3700d54ca665b9320645a88e600c03b640f1611f163a60e404a8484d",
        [(14, 205), (1130, 1409), (6380, 6789), (10325, 10714), (11025, 11264), (11487, 11606)]),
    3: ("squad/trio", "e40f719a5fd9c5b95168c9c7e113e3670ccc94c0f161bb6257ad09d7e348a78f",
        [(8, 187), (1107, 1414), (6117, 6506), (9789, 10148), (10459, 10878), (10879, 11088)]),
    4: ("squad", "ba4baee75d5ff6122bce3c8bef661c32cb4ca6074b3413963045c48a8209c6b8",
        [(8, 187), (1021, 1260), (5724, 6113), (8891, 9250), (9534, 9953), (9954, 10163)]),
}
TITLES = [
    "ROUND 01   /   OASIS FALLS",
    "ROUND 05   /   GOLIATH",
    "ROUND 20   /   WORLD-BREAKER",
    "INTO THE HOLLOW COURT",
    "ROUND 30   /   THE HOLLOW KING",
    "RETURN TO THE BASIN",
]
FFMPEG = ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y"]


def require(ok, reason):
    if not ok:
        raise SystemExit(reason)


def label(image, point, text, size, color, align="left", face="Impact", skew=0.15):
    fonts = Path("/System/Library/Fonts/Supplemental")
    path = os.environ.get("DUO_FONT", str(fonts / (face + ".ttf")))
    font = ImageFont.truetype(path, size * 3)
    l, t, r, b = font.getbbox(text)
    canvas = Image.new("RGBA", (r - l + size * 2, b - t + 10))
    ImageDraw.Draw(canvas).text((size - l, 4 - t), text, font=font, fill=color)
    canvas = canvas.transform(
        canvas.size, Image.Transform.AFFINE, (1, skew, -skew * canvas.height / 2, 0, 1, 0),
        Image.Resampling.BICUBIC,
    )
    canvas = canvas.crop(canvas.getbbox())
    canvas = canvas.resize((round(canvas.width / 3), round(canvas.height / 3)), Image.Resampling.LANCZOS)
    x = int(point[0] - canvas.width * {"left": 0, "center": 0.5, "right": 1}[align])
    y = round(point[1] - 0.5 * canvas.height)
    image.paste(canvas, (x, y), canvas.getchannel("A"))


def recording(seats):
    directory, digest, ranges = HIGHLIGHTS[seats]
    cuts = [(a, b, title) for (a, b), title in zip(ranges, TITLES, strict=True)]
    return ROOT / "target" / directory / "court.duo", digest, cuts


def dimensions(seats):
    return W, ((seats + 1) // 2) * (HEADER + 630) + CAPTION


def header(path, row, seats):
    image = Image.new("RGB", (W, HEADER), INK)
    draw = ImageDraw.Draw(image)
    portraits = Image.open(ROOT / "web/couriers.webp").convert("RGBA")
    columns = min(seats - 2 * row, 2)
    for col in range(columns):
        i = 2 * row + col
        color = COLORS[i]
        left = col * W // 2 if columns == 2 else W // 4
        draw.rectangle((left, HEADER - 4, left + W // 2, HEADER), fill=color)
        x = left + 20
        draw.polygon([(x, 51), (x + 7, 9), (x + 68, 9), (x + 61, 51)], color)
        label(image, (x + 34, 30), f"{i+1:02}", 27, INK, "center")
        label(image, (x + 84, 30), NAMES[i], 36, color)
        label(image, (x + 224, 30), "HOST" if i == 0 else f"GUEST {i}", 18, MUTED, face="Arial Black")
        head = portraits.crop((240 * i, 0, 240 * (i+1), 216)).resize((74, 67), Image.Resampling.LANCZOS)
        x = left + W // 2 - 105
        label(image, (x - 10, 30), "OVERSLOP", 25, FOG, "right")
        image.paste(head, (x, 0), head)
    image.save(path)


def caption(path, text, live, seats):
    image = Image.new("RGB", (W, CAPTION), INK)
    mode = "LIVE CO-OP   /   CHROMIUM + WEBGPU" if live else "CO-OP REPLAY    /    AUTOMATED PLAYERS"
    right = f"LOOPBACK   /   {seats} BROWSERS" if live else "60 FPS   /   EXACT 3"
    label(image, (25, 28), mode, 19, MUTED, face="DIN Alternate Bold", skew=0)
    label(image, (W / 2, 28), text, 27, FOG, "center")
    label(image, (W - 25, 28), right, 20, MUTED, "right", face="DIN Alternate Bold", skew=0)
    image.save(path)


def native_tracks(folder, seats, replay, cuts):
    frames = ",".join(str(i) for a, b, _ in cuts for i in range(a, b + 1))
    build = sp.check_output(["cargo", "build", "--locked", "--example", "capture", "--message-format=json"],
                            cwd=ROOT, text=True)
    exe = next(it["executable"] for it in map(json.loads, build.splitlines())
               if it.get("executable") and it["target"]["name"] == "capture")
    for seat in range(seats):
        cmd = [exe, "1280", "720", str(cuts[-1][1]), replay, folder / f"player{seat}.wav",
               "--at", frames, "--seat", str(seat)]
        with (folder / f"capture-{seat}.log").open("w") as log, sp.Popen(
            cmd, cwd=ROOT, stdout=sp.PIPE, stderr=log
        ) as process:
            try:
                sp.run([*FFMPEG, "-f", "rawvideo", "-pixel_format", "rgba", "-video_size", "1280x720",
                        "-framerate", str(FPS), "-i", "-", "-c:v", "libx264", "-pix_fmt", "yuv420p",
                        "-preset", "veryfast", "-crf", "14", "-threads", "4", folder / f"court-{seat}.mp4"],
                       stdin=process.stdout, check=True)
            finally:
                process.stdout.close()
            require(process.wait() == 0, f"Capture failed. fix: inspect {log.name}")


def native_edit(folder, work, seats, cuts):
    voices = []
    for seat in range(seats):
        with wave.open(str(folder / f"player{seat}.wav"), "rb") as src:
            require((src.getnchannels(), src.getsampwidth(), src.getframerate(), src.getnframes())
                    == (2, 2, 48000, cuts[-1][1] * 800),
                    "Incompatible soundtrack. fix: regenerate all cameras from the same replay.")
            voices.append(np.frombuffer(src.readframes(src.getnframes()), "<i2").reshape((-1, 2)))
    # Match the grid with a gentle stereo bias. Cap the sum per channel.
    levels = np.array([[1.4, 0.8] if i % 2 == 0 else [0.8, 1.4] for i in range(seats)])
    if seats == 3:
        levels[-1] = 1.
    levels *= 0.94 / levels.sum(axis=0)
    count = 0
    with wave.open(str(work / "mix.wav"), "wb") as dest:
        dest.setparams((2, 2, 48000, 0, "NONE", ""))
        for index, (a, b, text) in enumerate(cuts):
            part = slice((a - 1) * 800, b * 800)
            values = sum(track[part] * gain for track, gain in zip(voices, levels, strict=True))
            ramp = np.sin(np.linspace(0, np.pi / 2, 520))[:, None] ** 2
            values[:len(ramp)] *= ramp
            values[-len(ramp):] *= ramp[::-1]
            dest.writeframes(np.around(values).astype("<i2").tobytes())
            bar = work / f"bar-{index}.png"
            caption(bar, text, False, seats)
            for _ in range(a, b + 1):
                (work / f"caption-{count}.png").symlink_to(bar)
                count += 1
    inputs = []
    for seat in range(seats):
        inputs.extend(["-i", folder / f"court-{seat}.mp4"])
    return [*inputs, "-i", work / "mix.wav"], count, None


def browser_edit(folder, work, seats):
    def read(name):
        return json.loads((folder / name).read_text())

    marks = read("marks.json")
    positions = [at for at, _ in marks]
    # Chromium may finish the JPEG for the next frame first. Order by
    # presentation time and keep the original delivery index as the filename.
    tracks = [sorted((at, j) for j, at in enumerate(read(f"{i}/times.json"))) for i in range(seats)]
    sound = next(at for at, state, _ in read("0/audio.json") if state == "running")
    require(len(positions) >= 2 and positions == sorted(positions) and all(map(isfinite, positions))
            and all(len(t) >= 2 and all(isfinite(at) for at, _ in t) for t in tracks),
            "Bad time series. fix: record a fresh set of clients.")
    start = max(positions[0], *(t[0][0] for t in tracks))
    end = min(positions[-1], *(t[-1][0] for t in tracks))
    count = int((end - start) * FPS)
    require(count > FPS and start >= sound, "Missing capture overlap. fix: start the game audio before recording.")
    for j, (_, name) in enumerate(marks):
        caption(work / f"bar-{j}.png", name, True, seats)
    for i in range(count):
        # Use the last compositor frame actually visible at this instant. A
        # held camera must stay still when the other browser keeps drawing.
        at = start + i / FPS
        for slot, track in enumerate(tracks):
            _, frame = track[bisect_right(track, (at, len(track))) - 1]
            (work / f"{slot}-{i}.jpg").symlink_to(folder / str(slot) / f"{frame}.jpg")
        j = bisect_right(positions, at) - 1
        (work / f"caption-{i}.png").symlink_to(work / f"bar-{j}.png")
    inputs = []
    for seat in range(seats):
        inputs.extend(["-framerate", str(FPS), "-i", work / f"{seat}-%d.jpg"])
    inputs.extend(["-i", folder / "0/audio.webm"])
    return inputs, count, start - sound


def check(movie, count, seats):
    streams = json.loads(sp.check_output(
        ["ffprobe", "-v", "error", "-show_streams", "-of", "json", movie]
    ))["streams"]
    video, audio = streams
    require((video["codec_name"], video["width"], video["height"], video["pix_fmt"],
             video["avg_frame_rate"], int(video["nb_frames"])) == ("h264", *dimensions(seats), "yuv420p", "60/1", count),
            "Frame count or format changed. fix: check all source timelines and the FFmpeg log.")
    require(video.get("color_range") == "tv"
            and all(video.get(k) == "bt709" for k in ("color_space", "color_primaries", "color_transfer")),
            "Unexpected color tags. fix: use FFmpeg with BT.709 support.")
    require((audio["codec_name"], audio["channels"], audio["sample_rate"]) == ("aac", 2, "48000")
            and abs(float(audio["duration"]) - count / FPS) < 0.025,
            "Audio duration or format changed. fix: re-record the matching sound mix.")


def compose(args):
    live = args.live is not None
    if live:
        clients = json.loads((args.live / "clients.json").read_text())
        seats = len(clients)
        require(seats in HIGHLIGHTS and (not args.players or args.players == seats)
                and [c["slot"] for c in clients] == list(range(seats)),
                "Wrong roster. fix: supply a complete capture for this group.")
    else:
        seats = args.players or 4
    replay, digest, cuts = recording(seats)
    folder = replay.parent / "reel"
    folder.mkdir(parents=True, exist_ok=True)
    results = replay.parent / "results"
    results.mkdir(exist_ok=True)
    if not live:
        require(sha256(replay.read_bytes()).hexdigest() == digest,
                "Run changed. fix: verify the replay and update the cuts and digest together.")
        if not args.reuse_tracks:
            native_tracks(folder, seats, replay, cuts)
    with TemporaryDirectory(dir=results) as scratch:
        work = Path(scratch)
        if live:
            inputs, count, offset = browser_edit(args.live.resolve() / "film", work, seats)
        else:
            inputs, count, offset = native_edit(folder, work, seats, cuts)
        rows = (seats + 1) // 2
        for row in range(rows):
            strip = work / f"header-{row}.png"
            header(strip, row, seats)
            inputs.extend(["-framerate", str(FPS), "-loop", "1", "-i", strip])
        # The compositor sends full-range JPEGs. The intermediate native
        # tracks use the default limited-range conversion from raw RGBA.
        scale = ("scale=1120:630:flags=lanczos:in_color_matrix=bt601:out_color_matrix=bt709:"
                 f"in_range={'full' if live else 'limited'}:out_range=limited,format=yuv420p")
        bar = "scale=iw:ih:out_color_matrix=bt709:out_range=limited,format=yuv420p"
        filters = "".join(f"[{i}:v]{scale}[p{i}];" for i in range(seats))
        panels = ""
        for row in range(rows):
            filters += f"[{seats+1+row}:v]{bar}[h{row}];"
            if row * 2 + 1 < seats:
                filters += (f"[p{row*2}][p{row*2+1}]hstack=inputs=2:shortest=1,"
                            f"drawbox=x=1118:y=0:w=4:h=ih:c=0x0b121f:t=fill[r{row}];")
            else:
                filters += f"[p{row*2}]pad={W}:630:{W//4}:0:0x0b121f[r{row}];"
            panels += f"[h{row}][r{row}]"
        filters += (f"[{seats+1+rows}:v]{bar}[bottom];"
                    f"{panels}[bottom]vstack=inputs={rows*2+1}:shortest=1,"
                    "setparams=range=limited:color_primaries=bt709:color_trc=bt709:colorspace=bt709[out]")
        if live:
            filters += (f";[{seats}:a]aresample=async=1:first_pts=0,atrim=start={offset},asetpts=N/SR/TB,"
                        f"apad=whole_dur={count/FPS},afade=t=in:st=0:d=0.07,"
                        f"afade=t=out:st={count/FPS-0.17}:d=0.15[aud]")
        title = f"Live co-op in {seats} web browsers" if live else f"Co-op replay • {seats} players"
        movie = work / ("overslop-live.mp4" if live else "overslop-court.mp4")
        sp.run([
            *FFMPEG, *inputs,
            "-framerate", str(FPS), "-i", work / "caption-%d.png", "-filter_complex", filters,
            "-map", "[out]", "-map", "[aud]" if live else f"{seats}:a:0",
            "-map_metadata", "-1", "-metadata", "title=OVERSLOP | " + title,
            "-c:v", "libx264", "-threads", "5", "-preset", "medium", "-crf", "20" if live else "21.5",
            "-color_range", "tv", "-colorspace", "bt709", "-color_trc", "bt709", "-color_primaries", "bt709",
            "-pix_fmt", "yuv420p", "-r", str(FPS), "-c:a", "aac", "-b:a", "192k", "-t", str(count / FPS),
            "-movflags", "+faststart", movie,
        ], check=True)
        check(movie, count, seats)
        out = results / movie.name
        movie.replace(out)
        print(f"{out} · {count} frames · {count/FPS:.2f} seconds")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--players", type=int, choices=(2, 3, 4), help="default to four players or use the recorded roster")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--live", type=Path, help="CAPTURE directory from web/check-duo.mjs")
    mode.add_argument("--reuse-tracks", action="store_true", help="remix the native captures for this roster")
    compose(parser.parse_args())
