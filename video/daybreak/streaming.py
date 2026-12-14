"""Assemble the two films and the exact byte ranges for a single Pages deployment."""

import argparse
import json
import shutil
import sys
from pathlib import Path

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "aftershock"))
from stream import OUT as LAUNCH
from stream import ROOT, renditions, validate

SITE = ROOT / "target/daybreak/site"
MOVIE = SITE.parent / "OVERSLOP-Daybreak.mp4"


def assemble(extra=()):
    source = HERE.parent / "aftershock/pages"
    routes = json.loads((source / "_routes.json").read_text())
    for folder, stem, frames in (
        ("trailer", "aftershock", 1890),
        ("daybreak", "daybreak", 1890),
        *extra,
    ):
        dest = SITE / folder
        dest.mkdir(exist_ok=True, parents=True)
        for ext, codec, height in ((".mp4", "h264", 720), ("-av1.mp4", "av1", 1080)):
            path = dest / (stem + ext)
            if folder == "trailer":
                shutil.copyfile(LAUNCH / path.name, path)
            else:
                routes["include"].append(f"/{folder}/{path.name}")
            validate(path, codec, height, frames=frames)
        for name in ("index.html", "sound.vtt"):
            shutil.copyfile(HERE.parent / stem / name, dest / name)
        shutil.copyfile(ROOT / "docs" / f"{stem}.jpg", dest / "poster.jpg")

    sizes = {url: (SITE / url.lstrip("/")).stat().st_size for url in routes["include"]}
    worker = (
        source / "ranges.mjs"
    ).read_text() + f"\nexport default trailer({json.dumps(sizes)});\n"
    (SITE / "_routes.json").write_text(json.dumps(routes, indent=2) + "\n")
    (SITE / "_worker.js").write_text(worker)
    print(SITE)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--reuse", action="store_true", help="Reuse both checked Daybreak encodes"
    )
    if (
        not (LAUNCH / "aftershock-av1.mp4").exists()
        or not (LAUNCH / "aftershock.mp4").exists()
    ):
        raise SystemExit(
            "Missing launch streams. fix: run python3 video/aftershock/stream.py"
        )
    if not parser.parse_args().reuse:
        renditions(MOVIE, SITE / "daybreak", "daybreak")
    assemble()
