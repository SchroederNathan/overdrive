# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.5.5", "Pillow==13.0.0"]
# ///
"""Cut synchronized browser captures or two native cameras from a checked game replay."""

import argparse
from bisect import bisect_right
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess as sp
from tempfile import TemporaryDirectory
import wave

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
DUO = ROOT / "target/duo"
REPLAY = DUO / "court.duo"
TAPE_HASH = "be4003eff66fb8cf9e3b55fbad08edc75032f04d0224432d5e07ef739b4e5346"
FPS = 60
W, H = 2240, 762
INK, GOLD, TEAL, FOG, MUTED = "#0b121f", "#ffd05e", "#5be6dc", "#f6f2e8", "#adbacb"
CUTS = [
    (14, 205, "ROUND 01   /   OASIS FALLS"),
    (1130, 1409, "ROUND 05   /   GOLIATH"),
    (6380, 6789, "ROUND 20   /   WORLD-BREAKER"),
    (10325, 10714, "INTO THE HOLLOW COURT"),
    (11025, 11264, "ROUND 30   /   THE HOLLOW KING"),
    (11487, 11606, "RETURN TO THE BASIN"),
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


def header(path):
    image = Image.new("RGB", (W, 78), INK)
    draw = ImageDraw.Draw(image)
    for i, color in enumerate([GOLD, TEAL]):
        left = i * W // 2
        draw.rectangle((left, 73, left + W // 2, 78), fill=color)
        x = left + 24
        draw.polygon([(x, 58), (x + 8, 15), (x + 75, 15), (x + 67, 58)], color)
        label(image, (x + 38, 37), "0" + str(i + 1), 28, INK, "center")
        label(image, (x + 88, 37), ["SOL", "TIDE"][i], 42, color)
        label(image, (x + 174, 37), ["HOST", "GUEST"][i], 19, MUTED, face="Arial Black")
        for k in range(3):
            x = left + W // 2 - 58 + k * 13
            draw.polygon([(x, 55), (x + 8, 16), (x + 14, 16), (x + 6, 55)], color)
        label(image, (left + W // 2 - 79, 37), "OVERSLOP", 30, FOG, "right")
    image.save(path)


def caption(path, text, live):
    image = Image.new("RGB", (W, 54), INK)
    mode = "LIVE CO-OP   /   CHROMIUM + WEBGPU" if live else "CO-OP REPLAY    /    AUTOMATED PLAYERS"
    right = "LOOPBACK   /   TWO BROWSERS" if live else "60 FPS   /   EXACT 3"
    label(image, (25, 28), mode, 19, MUTED, face="DIN Alternate Bold", skew=0)
    label(image, (W / 2, 28), text, 27, FOG, "center")
    label(image, (W - 25, 28), right, 20, MUTED, "right", face="DIN Alternate Bold", skew=0)
    image.save(path)


def native_tracks(folder):
    require(sha256(REPLAY.read_bytes()).hexdigest() == TAPE_HASH,
            "Run changed. fix: verify the replay and update the cuts and digest together.")
    frames = ",".join(str(i) for a, b, _ in CUTS for i in range(a, b + 1))
    build = sp.check_output(["cargo", "build", "--locked", "--example", "capture", "--message-format=json"],
                            cwd=ROOT, text=True)
    exe = next(it["executable"] for it in map(json.loads, build.splitlines())
               if it.get("executable") and it["target"]["name"] == "capture")
    for seat in range(2):
        cmd = [exe, "1280", "720", str(CUTS[-1][1]), REPLAY, folder / f"player{seat}.wav",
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


def native_edit(folder, work):
    voices = []
    for seat in range(2):
        with wave.open(str(folder / f"player{seat}.wav"), "rb") as src:
            require((src.getnchannels(), src.getsampwidth(), src.getframerate(), src.getnframes())
                    == (2, 2, 48000, CUTS[-1][1] * 800),
                    "Incompatible soundtrack. fix: regenerate both cameras from the same replay.")
            voices.append(np.frombuffer(src.readframes(src.getnframes()), "<i2").reshape((-1, 2)))
    # Bias the left channel toward Sol's camera and the right toward Tide's.
    count = 0
    with wave.open(str(work / "mix.wav"), "wb") as dest:
        dest.setparams((2, 2, 48000, 0, "NONE", ""))
        for index, (a, b, text) in enumerate(CUTS):
            part = slice((a - 1) * 800, b * 800)
            values = voices[0][part] * [0.59, 0.35] + voices[1][part] * [0.35, 0.59]
            ramp = np.sin(np.linspace(0, np.pi / 2, 520))[:, None] ** 2
            values[:len(ramp)] *= ramp
            values[-len(ramp):] *= ramp[::-1]
            dest.writeframes(np.around(values).astype("<i2").tobytes())
            bar = work / f"bar-{index}.png"
            caption(bar, text, False)
            for _ in range(a, b + 1):
                (work / f"caption-{count}.png").symlink_to(bar)
                count += 1
    return ["-i", folder / "court-0.mp4", "-i", folder / "court-1.mp4", "-i", work / "mix.wav"], count, None


def browser_edit(folder, work):
    def read(name):
        return json.loads((folder / name).read_text())

    marks = read("marks.json")
    positions = [at for at, _ in marks]
    times = [read(f"{i}/times.json") for i in range(2)]
    sound = next(at for at, state, _ in read("0/audio.json") if state == "running")
    for track in [positions, *times]:
        require(len(track) >= 2 and track == sorted(track),
                "Bad time series. fix: record a fresh pair of clients.")
    start = max(positions[0], *(t[0] for t in times))
    end = min(positions[-1], *(t[-1] for t in times))
    count = int((end - start) * FPS)
    require(count > FPS and start >= sound, "Missing capture overlap. fix: start the game audio before recording.")
    for j, (_, name) in enumerate(marks):
        caption(work / f"bar-{j}.png", name, True)
    for i in range(count):
        # Use the last compositor frame actually visible at this instant. A
        # held camera must stay still when the other browser keeps drawing.
        at = start + i / FPS
        for slot, track in enumerate(times):
            frame = bisect_right(track, at) - 1
            (work / f"{slot}-{i}.jpg").symlink_to(folder / str(slot) / f"{frame}.jpg")
        j = bisect_right(positions, at) - 1
        (work / f"caption-{i}.png").symlink_to(work / f"bar-{j}.png")
    inputs = []
    for seat in range(2):
        inputs.extend(["-framerate", str(FPS), "-i", work / f"{seat}-%d.jpg"])
    inputs.extend(["-i", folder / "0/audio.webm"])
    return inputs, count, start - sound


def check(movie, count):
    streams = json.loads(sp.check_output(
        ["ffprobe", "-v", "error", "-show_streams", "-of", "json", movie]
    ))["streams"]
    video, audio = streams
    require((video["codec_name"], video["width"], video["height"], video["pix_fmt"],
             video["avg_frame_rate"], int(video["nb_frames"])) == ("h264", W, H, "yuv420p", "60/1", count),
            "Frame count or format changed. fix: check both source timelines and the FFmpeg log.")
    require(video.get("color_range") == "tv"
            and all(video.get(k) == "bt709" for k in ("color_space", "color_primaries", "color_transfer")),
            "Unexpected color tags. fix: use FFmpeg with BT.709 support.")
    require((audio["codec_name"], audio["channels"], audio["sample_rate"]) == ("aac", 2, "48000")
            and abs(float(audio["duration"]) - count / FPS) < 0.025,
            "Audio duration or format changed. fix: re-record the matching sound mix.")


def compose(args):
    folder = DUO / "reel"
    folder.mkdir(parents=True, exist_ok=True)
    results = DUO / "results"
    results.mkdir(exist_ok=True)
    live = args.live is not None
    if not live and not args.reuse_tracks:
        native_tracks(folder)
    with TemporaryDirectory(dir=results) as scratch:
        work = Path(scratch)
        if live:
            inputs, count, offset = browser_edit(args.live.resolve() / "film", work)
        else:
            inputs, count, offset = native_edit(folder, work)
        header(work / "header.png")
        # The compositor sends full-range JPEGs. The intermediate native
        # tracks use the default limited-range conversion from raw RGBA.
        scale = ("scale=1120:630:flags=lanczos:in_color_matrix=bt601:out_color_matrix=bt709:"
                 f"in_range={'full' if live else 'limited'}:out_range=limited,format=yuv420p")
        bar = "scale=iw:ih:out_color_matrix=bt709:out_range=limited,format=yuv420p"
        filters = (
            f"[0:v]{scale}[a];[1:v]{scale}[b];[3:v]{bar}[top];[4:v]{bar}[bottom];"
            "[a][b]hstack=inputs=2:shortest=1,drawbox=x=1118:y=0:w=4:h=ih:c=0x0b121f:t=fill[pair];"
            "[top][pair][bottom]vstack=inputs=3:shortest=1,"
            "setparams=range=limited:color_primaries=bt709:color_trc=bt709:colorspace=bt709[out]"
        )
        if live:
            filters += (f";[2:a]aresample=async=1:first_pts=0,atrim=start={offset},asetpts=N/SR/TB,"
                        f"apad=whole_dur={count/FPS},afade=t=in:st=0:d=0.07,"
                        f"afade=t=out:st={count/FPS-0.17}:d=0.15[aud]")
        title = "Live co-op in two web browsers" if live else "Sol + Tide • Co-op replay"
        movie = work / ("overslop-live.mp4" if live else "overslop-court.mp4")
        sp.run([
            *FFMPEG, *inputs, "-framerate", str(FPS), "-loop", "1", "-i", work / "header.png",
            "-framerate", str(FPS), "-i", work / "caption-%d.png", "-filter_complex", filters,
            "-map", "[out]", "-map", "[aud]" if live else "2:a:0",
            "-map_metadata", "-1", "-metadata", "title=OVERSLOP | " + title,
            "-c:v", "libx264", "-threads", "5", "-preset", "medium", "-crf", "20" if live else "21.5",
            "-color_range", "tv", "-colorspace", "bt709", "-color_trc", "bt709", "-color_primaries", "bt709",
            "-pix_fmt", "yuv420p", "-r", str(FPS), "-c:a", "aac", "-b:a", "192k", "-t", str(count / FPS),
            "-movflags", "+faststart", movie,
        ], check=True)
        check(movie, count)
        out = results / movie.name
        movie.replace(out)
        print(f"{out} · {count} frames · {count/FPS:.2f} seconds")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--live", type=Path, help="CAPTURE directory from web/check-duo.mjs")
    mode.add_argument("--reuse-tracks", action="store_true", help="remix the last two native captures")
    compose(parser.parse_args())
