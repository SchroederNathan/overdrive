"""Encode both streaming formats from the checked-in film without rebuilding Blender or the game."""

import json
import shutil
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FILM = ROOT / "video/OVERSLOP-Aftershock.mp4"
OUT = ROOT / "target/relay/site/trailer"


def encode(source, path, *options, first_pass=False):
    cmd = ["ffmpeg", "-nostdin", "-v", "error", "-xerror", "-y", "-threads", "3", "-i"]
    cmd.extend([source, "-map", "0:v:0", *options])
    if first_pass:
        cmd.extend(["-an", "-f", "null", "-"])
    else:
        cmd.extend(["-map", "0:a:0", "-c:a", "copy", "-movflags", "+faststart", path])
    subprocess.run(cmd, check=True)


def validate(path, codec, height, *, frames=1890):
    result = subprocess.check_output(["ffprobe", "-v", "error", "-show_streams", "-of", "json", path])
    video, audio = json.loads(result)["streams"]
    if not (
        video["codec_name"] == codec
        and video["height"] == height
        and video["width"] * 9 == height * 16
        and int(video["nb_frames"]) == frames
        and video["avg_frame_rate"] == "60/1"
        and all(video.get(k) == "bt709" for k in ("color_space", "color_transfer", "color_primaries"))
        and audio["codec_name"] == "aac"
        and audio["sample_rate"] == "48000"
        and audio["channels"] == 2
        and float(audio["duration"]) == float(video["duration"]) == frames / 60
    ):
        raise SystemExit(f"Invalid {path.name}. fix: check the master and FFmpeg codecs")
    size = path.stat().st_size
    if size > 25 * 1024**2:
        raise SystemExit(f"{path.name} exceeds the Pages file limit. fix: lower the {codec} bitrate")
    print(path.name, size, "bytes")


def pages():
    """Publish the player and pin both movie sizes for seeking on Pages."""
    shutil.copyfile(ROOT / "docs/aftershock.jpg", OUT / "poster.jpg")
    for name in ("index.html", "sound.vtt"):
        shutil.copyfile(Path(__file__).with_name(name), OUT / name)
    source = Path(__file__).with_name("pages")
    routes = source / "_routes.json"
    shutil.copyfile(routes, OUT.parent / routes.name)
    paths = json.loads(routes.read_text())["include"]
    sizes = {url: (OUT.parent / url.lstrip("/")).stat().st_size for url in paths}
    worker = (source / "ranges.mjs").read_text() + f"\nexport default trailer({json.dumps(sizes)});\n"
    (OUT.parent / "_worker.js").write_text(worker)
    print(OUT.parent)


def renditions(source, out, stem, *, frames=1890):
    """Fit the two fallback formats into separate Pages assets."""
    out.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(dir=out.parent) as tmp:
        avc = Path(tmp) / f"{stem}.mp4"
        av1 = Path(tmp) / f"{stem}-av1.mp4"
        scale = (
            "scale=1280:720:flags=lanczos+accurate_rnd,format=yuv420p,"
            "setparams=color_primaries=bt709:color_trc=bt709:colorspace=bt709"
        )
        h264 = [
            "-c:v",
            "libx264",
            "-threads",
            "4",
            "-preset",
            "slow",
            "-profile:v",
            "high",
            "-level:v",
            "4.2",
        ]
        rate = ["-b:v", "5910k", "-maxrate", "10500k", "-bufsize", "12500k", "-g", "120"]
        opts = ["-vf", scale, *h264, *rate, "-passlogfile", Path(tmp) / "pass"]
        encode(source, avc, *opts, "-pass", "1", first_pass=True)
        encode(source, avc, *opts, "-pass", "2")
        validate(avc, "h264", 720, frames=frames)
        svt = ["-c:v", "libsvtav1", "-b:v", "5800k", "-preset", "5", "-g", "120"]
        encode(source, av1, *svt, "-svtav1-params", "lp=2:tune=0")
        validate(av1, "av1", 1080, frames=frames)
        for movie in (avc, av1):
            movie.replace(out / movie.name)


def build():
    renditions(FILM, OUT, "aftershock")
    pages()


if __name__ == "__main__":
    build()
