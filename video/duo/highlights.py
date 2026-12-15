# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.5.5", "Pillow==13.0.0"]
# ///
"""A smaller single-camera edit of the checked four-player replay."""

from hashlib import sha256
from pathlib import Path
import subprocess as sp
from tempfile import TemporaryDirectory
import wave

import numpy as np
from PIL import Image, ImageDraw

from compose import COLORS, FFMPEG, FOG, FPS, INK, MUTED, NAMES, ROOT, check, label, recording, require

# Seat, inclusive first frame and exclusive end in the native camera tracks.
SHOTS = (
    (0, 0, 84), (1, 84, 180), (3, 180, 300), (2, 300, 420),
    (0, 420, 570), (1, 585, 765), (3, 930, 1170),
    (2, 1170, 1320), (1, 1320, 1440), (0, 1440, 1590), (0, 1590, 1620),
)


def timeline(cuts):
    for seat, start, end in SHOTS:
        offset = 0
        for first, last, title in cuts:
            length = last - first + 1
            if offset <= start < end <= offset + length:
                yield seat, start, first + start - offset, end - start, title
                break
            offset += length
        else:
            raise SystemExit("Shot crosses an edit. fix: choose a continuous range in one scene.")


def strip(path, seat, title):
    image = Image.new("RGB", (1280, 64), INK)
    draw = ImageDraw.Draw(image)
    color = COLORS[seat]
    draw.polygon([(0, 0), (213, 0), (199, 64), (0, 64)], color)
    heads = Image.open(ROOT / "web/couriers.webp").convert("RGBA")
    head = heads.crop((240 * seat, 0, 240 * (seat + 1), 216)).resize((76, 68), Image.Resampling.LANCZOS)
    image.paste(head, (8, 0), head)
    label(image, (92, 32), NAMES[seat], 32, INK)
    label(image, (242, 32), title, 25, FOG)
    label(image, (1090, 32), "4-PLAYER REPLAY", 18, MUTED, "right", face="DIN Alternate Bold", skew=0)
    label(image, (1256, 32), "OVERSLOP", 30, color, "right")
    image.save(path)


def compose():
    tape, digest, cuts = recording(4)
    require(sha256(tape.read_bytes()).hexdigest() == digest,
            "Run changed. fix: update both Court edits together.")
    reel, results = tape.parent / "reel", tape.parent / "results"
    require(all((reel / f"court-{i}.mp4").exists() and (reel / f"player{i}.wav").exists()
                for i in range(4)),
            "Missing camera track. fix: run uv run video/duo/compose.py first.")
    with TemporaryDirectory(dir=results) as tmp:
        work = Path(tmp)
        args, filters = [], []
        count = 0
        ramp = np.sin(np.linspace(0, np.pi / 2, 520))[:, None] ** 2
        with wave.open(str(work / "mix.wav"), "wb") as mix:
            mix.setparams((2, 2, 48000, 0, "NONE", ""))
            for i, (seat, start, tick, frames, title) in enumerate(timeline(cuts)):
                args.extend(["-threads", "1", "-ss", str(start / FPS), "-i", reel / f"court-{seat}.mp4"])
                filters.append(f"[{i}:v]trim=end_frame={frames},setpts=PTS-STARTPTS[s{i}];")
                with wave.open(str(reel / f"player{seat}.wav"), "rb") as src:
                    require((src.getnchannels(), src.getsampwidth(), src.getframerate(), src.getnframes())
                            == (2, 2, 48000, cuts[-1][1] * 800),
                            "Incompatible soundtrack. fix: run uv run video/duo/compose.py first.")
                    src.setpos((tick - 1) * 800)
                    pcm = np.frombuffer(src.readframes(frames * 800), "<i2").reshape((-1, 2)).astype(float)
                    pcm[:len(ramp)] *= ramp
                    pcm[-len(ramp):] *= ramp[::-1]
                    mix.writeframes(np.around(pcm).astype("<i2").tobytes())
                bar = work / f"title-{i}.png"
                strip(bar, seat, title)
                for _ in range(frames):
                    (work / f"bar-{count}.png").symlink_to(bar)
                    count += 1
        n = len(SHOTS)
        movie = work / "overslop-highlights.mp4"
        graph = "".join(filters) + "".join(f"[s{i}]" for i in range(n))
        graph += (f"concat=n={n}:v=1:a=0,scale=iw:ih:in_color_matrix=bt601:out_color_matrix=bt709:"
                  "in_range=limited:out_range=limited,format=yuv420p[scene];"
                  f"[{n}:v]scale=iw:ih:out_color_matrix=bt709:out_range=limited,format=yuv420p[bar];"
                  "[bar][scene]vstack=inputs=2:shortest=1,"
                  "setparams=range=limited:color_primaries=bt709:color_trc=bt709:colorspace=bt709[out]")
        sp.run([*FFMPEG, *args, "-framerate", str(FPS), "-i", work / "bar-%d.png", "-i", work / "mix.wav",
                "-filter_complex", graph, "-map", "[out]", "-map", f"{n+1}:a", "-map_metadata", "-1",
                "-metadata", "title=OVERSLOP | Four couriers", "-r", str(FPS), "-pix_fmt", "yuv420p",
                "-c:v", "libx264", "-preset", "medium", "-threads", "4", "-crf", "23", "-maxrate", "9M",
                "-bufsize", "12M", "-color_range", "tv", "-colorspace", "bt709", "-color_trc", "bt709",
                "-color_primaries", "bt709", "-c:a", "aac", "-b:a", "160k", "-t", str(count / FPS),
                "-movflags", "+faststart", movie], check=True)
        check(movie, count, (1280, 784))
        movie.replace(results / movie.name)
        print(f"{results / movie.name} · {count} frames · {count/FPS:.2f} seconds")


if __name__ == "__main__":
    compose()
