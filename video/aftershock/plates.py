"""Conform the four game displays. Blender frames start at one, cuts at zero."""

import os
import subprocess
from pathlib import Path

ROOT = Path("target/relay")
FRAMES = ROOT / "screens"
PLATES = ROOT / "plates"


def decode(name):
    folder = FRAMES / name
    folder.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        [
            "ffmpeg",
            "-loglevel",
            "error",
            "-y",
            "-i",
            ROOT / "video" / f"{name}.mp4",
            "-threads",
            "4",
            "-vf",
            "scale=in_color_matrix=bt709,format=rgb24",
            "-compression_level",
            "1",
            folder / "%04d.png",
        ],
        check=True,
    )


def frame(device, tick):
    if device == "monitor":
        if tick < 171:
            return "stretch", tick
        if tick >= 1710:
            return "spin", min(89, (tick - 1710) // 2)
        return "skimmer", tick - 157
    if device == "apple":
        if tick >= 1710:
            return "singularity", tick - 1710 + 6
        return "rush", max(0, tick - 148)
    if device == "droid":
        if tick >= 1710:
            return "sunset", tick - 1710 + 83
        return "sunset", max(0, tick - 358)
    if device == "pad":
        if tick >= 1710:
            return "flash", min(165, tick - 1710)
        return "furnace", max(0, tick - 748)
    raise ValueError(device)


def conform():
    for name in ("stretch", "skimmer", "spin"):
        decode(name)
    for device, preview in [("monitor", 117), ("apple", 213), ("droid", 408), ("pad", 862)]:
        target = PLATES / device
        target.mkdir(parents=True, exist_ok=True)
        first, end = {"monitor": (0, 270), "apple": (0, 270), "droid": (360, 480), "pad": (765, 900)}[
            device
        ]
        # Cycles checks textures on out-of-frame objects too.
        for tick in range(1890):
            active = first <= tick < end or tick >= 1710
            source, offset = frame(device, tick if active else preview)
            file = FRAMES / source / f"{offset + 1:04}.png"
            assert file.exists(), file
            path = target / f"{tick + 1:04}.png"
            if not path.exists() or not path.samefile(file):
                path.unlink(missing_ok=True)
                os.link(file, path)
        print(device, len(list(target.glob("*.png"))))


if __name__ == "__main__":
    conform()
