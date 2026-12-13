"""Lay down finger gestures for the handheld displays in Aftershock.

Run from the repo root after compiling the native take example. Inputs go
through the app's actual gesture recognizer, including the shop hit targets.
"""

import math
import subprocess
import sys
from pathlib import Path

OUT = Path("target/relay/screens")
SOURCE = Path("video/slipstream")
SCREENS = {
    "ios": (1560, 720, 110, 38),
    "android": (1600, 720, 62, 18),
    "tablet": (1296, 900, 0, 24),
}


def gestures(path, screen, end):
    w, h, edge, bottom = SCREENS[screen]
    width = w * 900 / h
    right = width - edge
    k = min((width - 2 * edge) / 1280, (900 - bottom) / 900)
    keys = {
        "MouseLeft": (2, right - 228, 525),
        "KeyC": (3, right - 111, 666),
        "Space": (4, right - 85, 395),
        "KeyT": (5, right - 371, 655),
        "KeyQ": (6, right - 80, 531),
        "KeyE": (7, right - 234, 316),
    }
    lines = []

    def event(finger, phase, x, y):
        assert 0 <= x <= width and 0 <= y <= 900, (frame, x, y)
        lines.append(f"{frame} {finger} {phase} {x:.6f} {y:.6f}\n")

    def tap(x, y):
        event(0, "down", x, y)
        event(0, "up", x, y)

    def shop(x, y):
        tap(width / 2 + (x - 640) * k, (900 - bottom) / 2 + (y - 450) * k)

    frame = 0
    tap(width / 2, 632)
    stick = (edge + 195, 545 - bottom * 0.55)
    held = set()
    moving = False
    tab = None
    aim = None
    for row in path.read_text().splitlines():
        tick, kind, *args = row.split()
        frame = int(tick)
        if frame >= end:
            break
        if kind == "lock":
            continue
        if kind == "motion":
            dx, dy = (float(n) * 0.0025 / 0.0036 for n in args)
            if aim and not (edge + 32 < aim[0] + dx < right - 32 and 40 < aim[1] + dy < 860):
                event(8, "up", *aim)
                aim = None
            if aim is None:
                aim = (min(right - 334, max(width * 0.56, edge + 38 - dx)), 409)
                event(8, "down", *aim)
            aim = (aim[0] + dx, aim[1] + dy)
            event(8, "move", *aim)
            continue
        key, change = args
        down = change == "down"
        if key == "KeyB":
            if down:
                if tab is None:
                    tap(edge + 151, 141)
                    tab = 0
                else:
                    shop(1136, 80)
                    tab = None
        elif tab is not None:
            if not down:
                continue
            if key in ("KeyQ", "KeyE"):
                tab = (tab + (1 if key == "KeyE" else -1)) % 3
                shop(240 + 399 * tab, 184)
            else:
                index = int(key.removeprefix("Digit")) - 1
                if tab == 1:
                    shop(193 + 298 * (index % 4), 351 + 238 * (index // 4))
                elif tab == 2:
                    shop(240 + 399 * index, 469)
                else:
                    shop(240 + 399 * (index % 3), 303 + 147 * (index // 3))
        elif key in keys:
            finger, x, y = keys[key]
            event(finger, change, x, y)
        else:
            assert key in {"KeyW", "KeyS", "KeyD", "KeyA", "KeyV", "ShiftLeft"}, key
            (held.add if down else held.discard)(key)
            x = ("KeyD" in held) - ("KeyA" in held)
            y = ("KeyS" in held) - ("KeyW" in held)
            if x or y:
                if not moving:
                    event(1, "down", *stick)
                radius = 142 if "KeyV" in held else 112 if "ShiftLeft" in held else 71
                length = radius / math.hypot(x, y)
                event(1, "move", stick[0] + x * length, stick[1] + y * length)
                moving = True
            elif moving:
                event(1, "up", *stick)
                moving = False
    if aim:
        frame = end - 1
        event(8, "up", *aim)
    return "".join(lines)


def take(name, device, route, entry, start, stop, step=1):
    folder = OUT / name
    folder.mkdir(exist_ok=True, parents=True)
    touch = folder / "contacts.txt"
    touch.write_text(gestures(SOURCE / (route + ".script"), device, stop))
    size = SCREENS[device]
    with (folder / "state.log").open("w") as log:
        args = [
            "mobile/target/debug/examples/take",
            *size,
            entry,
            start,
            stop,
            step,
            touch,
            folder / "sound.f32",
        ]
        job = subprocess.Popen(list(map(str, args)), stdout=subprocess.PIPE, stderr=log)
        convert = subprocess.Popen(
            [
                "ffmpeg",
                "-v",
                "error",
                "-y",
                "-f",
                "rawvideo",
                "-pixel_format",
                "rgba",
                "-video_size",
                f"{size[0]}x{size[1]}",
                "-framerate",
                "60",
                "-i",
                "pipe:0",
                "-threads",
                "4",
                "-compression_level",
                "1",
                str(folder / "%04d.png"),
            ],
            stdin=job.stdout,
        )
        job.stdout.close()
        if convert.wait() or job.wait():
            raise SystemExit(f"Take {name} failed. fix: check {log.name}")
    assert (folder / f"{math.ceil((stop - start) / step):04d}.png").exists()
    assert (folder / "sound.f32").stat().st_size == (stop - start) * 1600 * 4
    print(name, stop - start, "ticks", flush=True)


TAKES = {
    "rush": ("ios", "skimmer", 0, 8, 219),
    "sunset": ("android", "double-hook", 7, 7, 286),
    "furnace": ("tablet", "fire-bomb", 1, 36, 188),
    "singularity": ("ios", "gravity-bomb", 5, 44, 230),
    "flash": ("android", "solar-flare", 5, 8, 174),
}

if __name__ == "__main__":
    for name in sys.argv[1:] or TAKES:
        take(name, *TAKES[name])
