"""A flock shares this mesh. Face groups follow the inner wing, primary
feathers beyond the wrist, and both tail streamers. +Y is the beak.
"""

from math import cos, sin, tau

import frontier as kit
from frontier import V, begin, finish, loft, solid, tube

NIGHT = "161A32"
CAP = "263250"
INDIGO = "374568"
SLATE = "52658A"
RAIN = "187E94"
JADE = "23B3BE"
MINT = "8AE4D1"
BRASS = "E68337"
RUSSET = "AD502B"
CREAM = "FFE8B7"
MILK = "FFFCE1"
BUFF = "DAAF7F"
DOWN = "A17866"


def plume(start, tip, half, color, shade, inset=False):
    """Fold a vane over its shaft. Coverts lie against the wing itself."""
    a, b = V(start), V(tip)
    mid = a.lerp(b, 0.45)
    side = V((a.y - b.y, b.x - a.x, 0)).normalized() * half
    ridge = V((0, 0, half * 0.312))
    cover = [(i, (i + 1) % 4, 4) for i in range(4)]
    if not inset:
        cover.append((3, 2, 1, 0))
    solid(
        [a, mid - side, b, mid + side, mid + ridge],
        cover,
        [color, color, shade, shade, shade][: len(cover)],
    )


def head():
    # Cross sections from rump to brow, with a dark cap, pale mask, copper
    # gorget under the chin and a bright saddle between the shoulders.
    sections = [
        (-0.299, -0.007, 0.04, 0.022),
        (-0.192, 0.000, 0.073, 0.053),
        (-0.061, 0.007, 0.099, 0.091),
        (0.061, 0.008, 0.092, 0.093),
        (0.124, 0.018, 0.078, 0.075),
        (0.152, 0.029, 0.069, 0.063),
        (0.205, 0.045, 0.073, 0.065),
        (0.254, 0.036, 0.054, 0.044),
        (0.272, 0.023, 0.031, 0.02),
    ]
    tones = [
        (RAIN, INDIGO, DOWN, BUFF),
        (JADE, RAIN, BUFF, CREAM),
        (RAIN, CAP, CREAM, MILK),
        (CAP, INDIGO, CREAM, MILK),
        (BRASS, RUSSET, RUSSET, BRASS),
        (CAP, INDIGO, CREAM, MILK),
        (INDIGO, NIGHT, CREAM, MILK),
        (CAP, CREAM, BUFF, CREAM),
    ]
    loops = [
        [(w * sin(tau * i / 8), y, z + h * cos(tau * i / 8)) for i in range(8)]
        for y, z, w, h in sections
    ]
    loft(loops, [c for row in tones for c in (*row, *reversed(row))] + [CAP, BUFF])
    tube((0, 0.245, 0.028), (0, 0.337, 0.009), 0.031, NIGHT, 0.003, 5)
    for s in [-1, 1]:
        # A cream eyebrow and small highlight frame the dark eye.
        plume((0.06 * s, 0.177, 0.079), (0.033 * s, 0.265, 0.056), 0.016, MILK, CREAM)
        tube(
            (s * 0.046, 0.216, 0.047),
            (s * 0.072, 0.225, 0.046),
            0.024,
            "0F1426",
            0.015,
            6,
        )
        tube((s * 0.073, 0.229, 0.051), (s * 0.075, 0.23, 0.052), 0.005, MILK, 0.003, 4)
        plume((s * 0.032, -0.122, 0.081), (s * 0.017, -0.276, 0.014), 0.026, JADE, RAIN)


def wing(s):
    # At the fold, both sections end on the same ring. All of its points
    # stay together when the outer flight feathers twist on the upstroke.
    def section(x, lead, back, z, h):
        return [
            (s * x, lead, z),
            (s * x, 0.69 * lead + 0.31 * back, z + h),
            (s * x, 0.34 * lead + 0.66 * back, z + h * 0.8),
            (s * x, back, z - 0.009),
            (s * x, 0.45 * lead + 0.55 * back, z - h * 0.51),
        ]

    def shell(loops, colors):
        if s < 0:
            loops = list(reversed(loops))
            colors = list(reversed(colors))
        loft(loops, [c for row in colors for c in row] + [INDIGO, INDIGO])

    shoulder = section(0.042, 0.117, -0.138, 0.015, 0.044)
    wrist = section(0.39, 0.168, -0.027, 0.057, 0.025)
    kit.joint = 1
    shell(
        [
            shoulder,
            section(0.157, 0.129, -0.108, 0.017, 0.055),
            section(0.272, 0.161, -0.077, 0.038, 0.039),
            wrist,
        ],
        [
            (CAP, RAIN, JADE, BUFF, CREAM),
            (INDIGO, JADE, RAIN, BUFF, CREAM),
            (CAP, RAIN, INDIGO, DOWN, BUFF),
        ],
    )
    for i in range(8):
        t = i / 7
        root = (s * (0.086 + 0.284 * t), 0.024 + 0.043 * t, 0.045 + 0.037 * t)
        tip = (s * (0.123 + 0.257 * t), -0.172 + 0.085 * t, -0.017 + 0.039 * t)
        plume(root, tip, 0.038, [INDIGO, SLATE, CAP][i % 3], NIGHT)
        plume(
            (root[0], root[1] + 0.027, root[2] + 0.012),
            (tip[0], tip[1] + 0.078, tip[2] + 0.032),
            0.031,
            [RAIN, JADE, MINT, JADE, RAIN, JADE, RAIN, SLATE][i],
            INDIGO,
            inset=True,
        )
    kit.joint = 2
    shell(
        [
            wrist,
            section(0.53, 0.153, -0.014, 0.069, 0.021),
            section(0.699, 0.092, 0.014, 0.057, 0.013),
            section(0.81, 0.023, 0.012, 0.022, 0.005),
        ],
        [
            (CAP, INDIGO, SLATE, DOWN, BUFF),
            (INDIGO, SLATE, CAP, CAP, DOWN),
            (CAP, INDIGO, NIGHT, CAP, INDIGO),
        ],
    )
    for i in range(8):
        t = i / 7
        root = (s * (0.391 + 0.223 * t), 0.049 + 0.058 * t, 0.067)
        tip = (
            s * (0.408 + 0.496 * t),
            -0.084 - 0.029 * sin(t * tau * 0.79) - 0.017 * t,
            -0.009 + 0.041 * sin(t * 2.92),
        )
        plume(root, tip, 0.035 + 0.009 * t, [INDIGO, SLATE, INDIGO, CAP][i % 4], NIGHT)
    kit.joint = 3
    for i in range(4):
        t = i / 3
        plume(
            (s * (0.005 + 0.043 * t), -0.174, 0.006),
            (s * (0.016 + 0.186 * t), -0.392 - 0.325 * t**3, 0.002 - 0.036 * t),
            0.032,
            [SLATE, INDIGO, CAP, INDIGO][i],
            NIGHT,
        )


def swift():
    begin("19   Coppercollar • Cliff swift")
    head()
    wing(-1)
    wing(1)
    finish()
    kit.objects[-1][1]["flight_groups"] = (
        "0 head and body, 1 inner wing, 2 outer wing, 3 tail"
    )
