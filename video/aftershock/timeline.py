"""The edit is in whole frames. Frame zero starts at the first audio sample."""

from dataclasses import dataclass
from itertools import pairwise

import capture
import plates
import touch

FPS = 60
RATE = 48000
SAMPLES = RATE // FPS
END = 1890
HOLD = 1702
TITLE = 1710
RENDERS = [(72, 270), (360, 480), (780, 900), (TITLE, END)]


@dataclass(frozen=True)
class Cut:
    at: int
    name: str
    first: int  # Source tick, including pre-roll.
    level: float  # Game audio in dB RMS.


CUTS = [
    Cut(0, "stretch", 0, -39),
    Cut(171, "rush", 31, -26),
    Cut(270, "skimmer", 130, -22),
    Cut(360, "sunset", 9, -24),
    Cut(480, "double-hook", 129, -22.5),
    Cut(630, "vault5", 16, -24),
    Cut(675, "vault4", 61, -24),
    Cut(720, "vault7", 106, -21),
    Cut(780, "furnace", 68, -21.5),
    Cut(900, "shock", 1419, -24),
    Cut(967, "jump", 1479, -23),
    Cut(1035, "incoming", 8476, -25),
    Cut(1095, "overhead", 8536, -23),
    Cut(1170, "portal", 13436, -21),
    Cut(1260, "ascend", 13601, -24),
    Cut(1326, "royal", 14395, -22.5),
    Cut(1440, "spin", 14490, -24),
    Cut(1530, "leap", 14558, -22),
    Cut(1575, "crown", 14685, -28),
    Cut(1620, "finish", 14772, -22),
    Cut(1660, "finale", 14812, -24),
]


def shots():
    for i, cut in enumerate(CUTS):
        yield cut, CUTS[i + 1].at if i + 1 < len(CUTS) else HOLD


def check():
    assert CUTS[0].at == 0 and HOLD < TITLE < END
    for cut, stop in shots():
        first, end = touch.TAKES[cut.name][-2:] if cut.name in touch.TAKES else capture.TAKES[cut.name][:2]
        assert first <= cut.first < cut.first + stop - cut.at <= end, cut
        for f in range(cut.at, stop):
            if any(a <= f < b for a, b in RENDERS):
                device = {"stretch": "monitor", "rush": "apple", "sunset": "droid", "furnace": "pad"}[
                    cut.name
                ]
                assert plates.frame(device, f) == (cut.name, cut.first + f - cut.at - first), cut
                if device == "apple":
                    offset = cut.first + f - cut.at - capture.TAKES["skimmer"][0]
                    assert plates.frame("monitor", f) == ("skimmer", offset)
    # Avoid a jump when the shot crosses the glass or switches equipment.
    for left, right in pairwise(CUTS):
        if right.at in (270, 480, 675, 720, 1095, 1660):
            assert right.first - left.first == right.at - left.at, right
    assert CUTS[-1].first + HOLD - CUTS[-1].at == 14854


if __name__ == "__main__":
    check()
    print(
        f"{len(CUTS)} cuts, {sum(b - a for a, b in RENDERS)} Cycles frames, {END * SAMPLES} stereo samples"
    )
