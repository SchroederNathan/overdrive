# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy"]
# ///
"""Voltage, 30 seconds at 60 fps. All interval ends are exclusive."""

import sys
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
OUT = Path("target/voltage/out")
MOVIE = OUT.parent / "OVERSLOP-Voltage.mp4"
HOLD, TITLE, END = 1632, 1640, 1800

sys.dont_write_bytecode = True
sys.path.insert(0, str(HERE.parent / "aftershock"))
import rails
from capture import VICTORY, clip, record

# Late takes fork the same recorded pilot using a new sequence of device
# events. The rest of each take, including purchases, is recorded from boot.
BRANCH = {"spark": 9430, "rushdown": 5479, "ascend": 13540, "crown": 13970}
CIRCUIT = VICTORY.with_name("circuit.script")


@dataclass(frozen=True)
class Take:
    at: int
    name: str
    source: str
    first: int
    db: float
    entry: int = 0
    camera: Callable | None = None
    handle: int = 0

    def inputs(self, stop):
        if self.source in ("victory", "circuit"):
            return clip(VICTORY if self.source == "victory" else CIRCUIT, stop)
        path = HERE / "inputs" / f"{self.source}.script"
        prefix = clip(VICTORY, BRANCH[self.source]) if self.source in BRANCH else ""
        return prefix + clip(path, stop)


# Each shot uses the in-game camera unless a rail is given. The extra pulse
# and prism frames continue behind the three live panels from 700 to 740.
EDIT = [
    Take(0, "rotor", "rush", 222, -30, 0, rails.rush),
    Take(32, "slide", "rush", 254, -21),
    Take(80, "rail", "rail", 174, -21, 4),
    Take(180, "climb", "circuit", 62, -26),
    Take(260, "thermal", "thermal", 184, -21, 3),
    Take(360, "wall", "circuit", 269, -25),
    Take(420, "lift", "lift", 402, -21),
    Take(520, "pulse", "pulse", 291, -21, 4, handle=40),
    Take(580, "prism", "prism", 318, -21, 7, handle=40),
    Take(640, "breach", "breach", 241, -21, 7),
    Take(740, "collapse", "collapse", 154, -21, 4),
    Take(840, "spark", "spark", 9452, -21),
    Take(920, "iron", "rushdown", 5494, -27, 0, rails.goliath),
    Take(960, "rushdown", "rushdown", 5502, -21),
    Take(1040, "breaker", "victory", 7906, -26, 0, rails.breaker),
    Take(1080, "volley", "victory", 7946, -21),
    Take(1160, "reign", "victory", 13076, -27, 0, rails.reign),
    Take(1220, "ascend", "ascend", 13598, -21),
    Take(1320, "rim", "ascend", 13698, -24, 0, rails.parallax),
    Take(1362, "swarm", "victory", 13838, -21),
    Take(1460, "crown", "crown", 14024, -21),
    Take(1540, "storm", "victory", 14108, -21),
    Take(1600, "eclipse", "victory", 14179, -24, 0, rails.eclipse),
]


def sequence():
    for take, stop in zip(EDIT, [c.at for c in EDIT[1:]] + [HOLD]):
        yield take, take.first + stop - take.at


def check():
    for path, pin in [
        (VICTORY, "14487 d693da883f997e7d"),
        (CIRCUIT, "510 3ec2999a54dc7d74"),
    ]:
        if path.with_suffix(".hash").read_text().strip() != pin:
            raise SystemExit(
                "Pilot changed. fix: use the Voltage revision in the film README"
            )
    assert (
        EDIT[0].at == 0
        and HOLD < TITLE < END
        and len({t.name for t in EDIT}) == len(EDIT)
    )
    for take, stop in sequence():
        assert take.first < stop
        rows = take.inputs(stop + take.handle).splitlines()
        at = [int(r.split()[0]) for r in rows]
        assert at == sorted(at) and at[0] == 0 and at[-1] < stop + take.handle
        assert not any("Digit6" in row for row in rows)
        if take.camera:
            poses = np.array(
                [take.camera(t) for t in np.linspace(0, 1, stop - take.first)]
            )
            assert poses.shape == (stop - take.first, 7) and np.isfinite(poses).all()
    assert stop == 14211
    assert [
        t.first + 720 - (700 if t.handle else t.at) + (60 if t.handle else 0)
        for t in EDIT[7:10]
    ] == [371, 398, 321]


if __name__ == "__main__":
    check()
    names = set(sys.argv[1:])
    if names - {t.name for t in EDIT}:
        raise SystemExit("Unknown take. fix: use names from EDIT")
    for take, stop in sequence():
        if not names or take.name in names:
            end = stop + take.handle
            record(
                take.name,
                take.first,
                end,
                take.camera,
                take.inputs(end),
                take.entry,
                OUT,
            )
