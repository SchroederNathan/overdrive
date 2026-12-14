# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "scipy"]
# ///
"""Game footage for Daybreak. Source frames are zero-based with an exclusive end."""

import sys
from collections.abc import Callable
from dataclasses import dataclass
from math import cos, sin
from pathlib import Path

import numpy as np
from scipy.interpolate import CubicSpline

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "aftershock"))
from capture import INPUT, VICTORY, cam, clip, coronation, lerp, portal, record

OUT = Path("target/daybreak/out")
HOLD, TITLE, END = 1702, 1710, 1890

# Follow the second coppercollar on the Cloud-Reach circuit. Clear the
# handrail, then bank out past the moored trader to reveal the high line.
flight = CubicSpline(
    np.linspace(0, 1, 9),
    [
        (-223.716497, 289.468446, 60.309192, 0.689502, -0.436453, 0.0, 0.536000),
        (-221.917630, 292.355014, 61.807802, 0.901411, -0.365661, -0.073826, 0.587367),
        (-218.275378, 294.001204, 64.797966, 1.195816, -0.279176, -0.127384, 0.715640),
        (-212.908891, 294.257160, 69.270827, 1.561048, -0.191677, -0.145972, 0.882076),
        (-205.968977, 293.013487, 75.221704, 1.919287, -0.141343, -0.124485, 1.047935),
        (-197.624868, 290.197102, 82.649446, 2.220972, -0.160084, -0.068824, 1.174473),
        (-188.054869, 285.770427, 91.555634, 2.435015, -0.265262, 0.005732, 1.223000),
        (-177.436174, 279.730764, 101.943747, 2.542538, -0.446990, 0.078714, 1.223000),
        (-165.933981, 272.107132, 113.818378, 2.604548, -0.672422, 0.130087, 1.223000),
    ],
)


def follow(first, last, heading, height, offset):
    # Two 45-frame cuts from separate 83-tick runs across the freight yard.
    def path(u):
        t = (offset + 44 * u) / 82
        center = lerp(first, last, t)
        a = heading + 0.96 * (t - 0.52)
        r = 2.13 * (1.14 - 0.287 * t)
        return cam(
            center + [r * sin(a), r * cos(a), height * (1.08 - 0.81 * t)],
            center + [0, 0, 0.51 * height],
            -0.094 + 0.211 * t,
            1.108 - 0.12 * t,
        )

    return path


freight = follow(
    (-373.480, 496.064, -15.039), (-369.904, 484.040, -14.305), 2.85252, 1.25, 32
)
crawler = follow(
    (-366.454, 468.595, -12.349), (-368.354, 477.849, -13.563), -0.2024, 1.10, 19
)


def brass(t):
    c = np.array([-0.10, 13.42, 0.02])
    a = -0.648 + 0.935 * t
    r = 6.79 + 0.68 * t * t
    return cam(
        c + [r * sin(a), -r * cos(a), 2.52 + 3.78 * t * t],
        c + [-0.21, -0.71, 3.86 - 0.87 * t],
        0.076 - 0.191 * t,
        1.162 + 0.147 * t,
    )


def breaker(t):
    c = np.array([27.94, -8.41, 0.0])
    a = -2.435 + 1.066 * t
    r = 19.43 - 6.73 * t
    return cam(
        c + [r * sin(a), -r * cos(a), 13.6 - 7.6 * t],
        c + [-1.78, -0.26, 7.84 + 3.63 * t],
        -0.109 + 0.26 * t,
        1.097 - 0.068 * t,
    )


def orbit(t):
    c = np.array([4.75, 737.0, 20.2])
    a = -1.41 + 1.44 * t
    r = 22 + 8.4 * t * t * (3 - 2 * t)
    return cam(
        c + [r * sin(a), -r * cos(a), 2.2 + 15 * t],
        c + [-1.6, -2.4, 12.41 - 3.7 * t],
        -0.118 + 0.231 * t,
        1.044 + 0.176 * t,
    )


def eclipse(t):
    c = np.array([4.01, 732.53, 20.5])
    a = 0.09 - 0.719 * t
    r = 23.8 - 13.4 * t**1.37
    return cam(
        c + [r * sin(a), -r * cos(a), 5.9 + 16.5 * t],
        c + [-1.48, -2.36, 15.26 + 4.31 * t],
        -0.107 + 0.194 * t,
        1.089 - 0.282 * t,
    )


@dataclass(frozen=True)
class Cut:
    at: int
    name: str
    first: int
    level: float
    rail: Callable | None = None
    entry: int = 0
    script: Path | None = VICTORY

    @property
    def handles(self):
        # The wipe spans three frames on either side of the vault cuts.
        return (
            3 * int(self.name in ("vault4", "vault7")),
            3 * int(self.name in ("vault2", "vault4")),
        )

    def events(self, end):
        text = clip(self.script, end) if self.script else ""
        if self.name.startswith("vault"):
            text = text.replace("Digit7", f"Digit{self.name[-1]}")
        return text


VAULT = HERE.parent / "aftershock/vault.script"
EDIT = [
    Cut(0, "flight", 31, -42, flight, 0, None),
    Cut(180, "headgate", 356, -23, None, 0, HERE / "headgate.script"),
    Cut(405, "swing", 64, -24, None, 7, INPUT / "double-hook.script"),
    Cut(585, "vault2", 11, -23, None, 4, VAULT),
    Cut(645, "vault4", 71, -23, None, 4, VAULT),
    Cut(705, "vault7", 131, -22, None, 4, VAULT),
    Cut(765, "freight", 118, -33, freight, 4, None),
    Cut(810, "crawler", 132, -33, crawler, 4, None),
    Cut(855, "well", 115, -22, None, 5, INPUT / "gravity-bomb.script"),
    Cut(945, "brass", 1499, -26, brass),
    Cut(990, "jump", 1544, -23),
    Cut(1035, "breaker", 7687, -26, breaker),
    Cut(1095, "salvo", 7963, -22),
    Cut(1170, "gate", 12887, -22, portal),
    Cut(1260, "rise", 13066, -25, coronation),
    Cut(1328, "royal", 13415, -22),
    Cut(1440, "orbit", 13701, -25, orbit),
    Cut(1530, "sweep", 14039, -22),
    Cut(1650, "eclipse", 14159, -26, eclipse),
]


def sequence():
    for i, cut in enumerate(EDIT):
        stop = EDIT[i + 1].at if i + 1 < len(EDIT) else HOLD
        yield cut, cut.first + stop - cut.at


def check():
    if VICTORY.with_suffix(".hash").read_text().split()[:2] != [
        "14487",
        "2f63c424167c9382",
    ]:
        raise SystemExit(
            "Pilot timing changed. fix: resurvey the boss cues before rendering"
        )
    assert EDIT[0].at == 0 and HOLD < TITLE < END
    for i, (cut, end) in enumerate(sequence()):
        assert cut.first < end
        if cut.name in ("vault2", "vault4", "brass", "sweep"):
            assert end == EDIT[i + 1].first
        if cut.rail is not None:
            points = np.array([cut.rail(t) for t in np.linspace(0, 1, end - cut.first)])
            assert points.shape == (end - cut.first, 7) and np.isfinite(points).all()
        assert "Digit6" not in cut.events(end)
    assert end == 14211  # 61 ticks before the King falls.


if __name__ == "__main__":
    check()
    selected = set(sys.argv[1:])
    unknown = selected - {cut.name for cut in EDIT}
    if unknown:
        raise SystemExit(f"Unknown cuts {sorted(unknown)}. fix: use a name from EDIT")
    for cut, end in sequence():
        if not selected or cut.name in selected:
            before, after = cut.handles
            record(
                cut.name,
                cut.first - before,
                end + after,
                cut.rail,
                cut.events(end + after),
                cut.entry,
                OUT,
            )
