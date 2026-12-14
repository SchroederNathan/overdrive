"""Street lights carried on the two roof lines of the pressure works.

Run in Blender. The run is one unit along X. Only that axis stretches
between the two crests. Lanterns and ornaments have their own origins at
the pins, so every bracket, knot and glass pane keeps its dimensions.
"""

import sys
from math import cos, sin, tau
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bpy
import frontier as kit
from actors.enamel import COAL, COPPER, GOLD, HONEY, INK, MILK, OX, SEA, X, pipe, ring
from frontier import begin, box, finish, loft, solid, tube

MOSS = "649F7C"
VERDIGRIS = "336769"
WAX = "FFED9C"
SKY = "90F5B3"
PANEL = "497480"
WIRE = "1B202D"
PALE = "C3CCB2"


def lathe(x, y, profile, colors, n=9):
    loops = [
        [(x + r * cos(tau * i / n), y + r * sin(tau * i / n), z) for i in range(n)]
        for z, r in profile
    ]
    assert len(colors) == len(profile) - 1
    loft(loops, [c for c in colors for i in range(n)] + [colors[0], colors[-1]])


def service():
    begin("Relay • twin bottle bracket")
    # Two cast feet and an oxidized yoke, with a small enamel lamp panel.
    for sign in [-1, 1]:
        y = sign * 0.465
        box(0, y, 0.041, 0.451, 0.289, 0.082, OX, 0.054)
        box(0, y, 0.093, 0.419, 0.26, 0.044, COPPER, 0.043)
        for x in [-0.146, 0.146]:
            tube((x, y, 0.103), (x, y, 0.139), 0.041, INK, n=6)
            tube((x, y, 0.124), (x, y, 0.151), 0.029, GOLD, n=6)
        box(0, y, 0.317, 0.143, 0.121, 0.42, VERDIGRIS, 0.013)
        box(0.074, y, 0.325, 0.009, 0.042, 0.387, MOSS)
        tube((0, y, 0.301), (0, y * 0.557, 0.516), 0.049, VERDIGRIS, n=5)
    box(0, 0, 0.536, 0.228, 1.224, 0.147, VERDIGRIS, 0.032)
    box(0, 0, 0.604, 0.246, 1.239, 0.045, MOSS, 0.024)
    box(-0.115, 0, 0.541, 0.021, 1.146, 0.06, SEA)
    box(0, 0, 0.323, 0.29, 0.426, 0.415, INK, 0.056)
    box(0, 0, 0.342, 0.326, 0.41, 0.355, PANEL, 0.043)
    box(0.171, 0, 0.299, 0.041, 0.301, 0.164, SEA, 0.016)
    box(0.199, 0, 0.308, 0.024, 0.207, 0.091, PALE)
    for y in [-0.124, 0.124]:
        for z in [0.202, 0.46]:
            tube((0.157, y, z), (0.181, y, z), 0.015, COPPER, n=6)
    for j in range(3):
        box(0.17, 0, 0.437 + j * 0.024, 0.029, 0.173, 0.012, INK)
        box(-0.168, 0, 0.273 + j * 0.057, 0.026, 0.197, 0.031, VERDIGRIS)
    pipe(
        [
            (-0.14, 0, 0.206),
            (-0.235, 0.01, 0.184),
            (-0.294, 0.01, 0.114),
            (-0.294, 0.01, 0.017),
        ],
        0.033,
        WIRE,
    )
    tube((-0.294, 0.01, 0), (-0.294, 0.01, 0.062), 0.069, COPPER, n=8)
    # The stepped shoulders make alternating glints at rooftop height.
    for j, (sign, glaze) in enumerate(
        [
            (-1, ["1B5151", "388A69", "8ADB93", "C6F6AD"]),
            (1, ["81391D", "D97418", "FCAF29", "FFE88A"]),
        ]
    ):
        y = sign * 0.402
        tube((0, y, 0.601), (0, y, 1.438), 0.078, INK, n=8)
        lathe(0, y, [(0.61, 0.146), (0.673, 0.143), (0.714, 0.107)], [COAL, COPPER])
        kit.joint = j + 1
        for i in range(4):
            z = 0.686 + i * 0.154
            r = 0.181 - i * 0.006
            lathe(
                0,
                y,
                [
                    (z, 0.08),
                    (z + 0.022, r),
                    (z + 0.054, r),
                    (z + 0.115, r * 0.534),
                    (z + 0.156, r * 0.514),
                ],
                [glaze[0], glaze[3], glaze[2], glaze[1]],
            )
        kit.joint = 0
        lathe(0, y, [(1.297, 0.113), (1.328, 0.118), (1.397, 0.067)], [GOLD, COPPER])
        ring((0, y, 1.44), X, 0.033, 0.088, 0.116, OX, n=9)
        tube((-0.096, y, 1.44), (0.096, y, 1.44), 0.043, WIRE, n=8)
        for x in [-0.069, 0.045]:
            tube((x, y, 1.44), (x + 0.024, y, 1.44), 0.061, GOLD, n=8)
    finish()


def leads():
    begin("Relay • twin spans")
    # The same 32 samples are used for the clamps in landscape/mains.rs.
    for j, side in enumerate([-1, 1]):
        kit.joint = j
        r = 0.039 if j == 0 else 0.026
        loft(
            [
                [
                    (i / 32, side * 0.402 + r * cos(tau * k / 5), r * sin(tau * k / 5))
                    for k in range(5)
                ]
                for i in range(33)
            ],
            [s for _ in range(32) for s in [COAL, "4F464B", WIRE, INK, WIRE]]
            + [INK, INK],
        )
    finish()


def lantern():
    begin("Relay • amber cage light")
    tube((-0.119, 0, 0), (0.119, 0, 0), 0.065, OX, n=8)
    for sign in [-1, 1]:
        x = sign * 0.071
        tube((x - 0.016, 0, 0), (x + 0.016, 0, 0), 0.074, GOLD, n=8)
    tube((0, 0, -0.223), (0, 0, -0.019), 0.033, INK, n=6)
    lathe(
        0,
        0,
        [
            (-0.334, 0.238),
            (-0.296, 0.251),
            (-0.261, 0.186),
            (-0.184, 0.086),
            (-0.162, 0.069),
        ],
        [OX, GOLD, COPPER, COAL],
        8,
    )
    lathe(
        0,
        0,
        [
            (-0.872, 0.056),
            (-0.796, 0.097),
            (-0.768, 0.178),
            (-0.727, 0.201),
            (-0.702, 0.184),
        ],
        [GOLD, INK, COPPER, GOLD],
        8,
    )
    kit.joint = 4
    lathe(
        0,
        0,
        [(-0.736, 0.129), (-0.641, 0.168), (-0.433, 0.168), (-0.307, 0.13)],
        ["FF9528", WAX, "FFB322"],
        8,
    )
    kit.joint = 0
    for j in range(4):
        a = tau * j / 4
        tube(
            (0.176 * cos(a), 0.176 * sin(a), -0.756),
            (0.204 * cos(a), 0.204 * sin(a), -0.313),
            0.019,
            INK,
            n=5,
        )
    ring((0, 0, -0.56), (0, 0, 1), 0.163, 0.18, 0.023, COPPER, n=8)
    finish()


def pennant():
    begin("Relay • embroidered festival kite")
    ring((0, 0, -0.019), X, 0.043, 0.078, 0.084, COPPER, n=8)
    tube((0, 0, -0.102), (0, 0, -0.039), 0.023, INK, n=5)
    tube((-0.312, 0, -0.54), (0, 0, -0.087), 0.016, COAL, n=5)
    tube((0.312, 0, -0.54), (0, 0, -0.087), 0.016, COAL, n=5)
    # A pair of folded diamond panels. No coplanar appliqué.
    kit.joint = 1
    rows = []
    for r in [1, 0.924, 0.856, 0.77, 0.648, 0.52, 0.37, 0.245, 0.158]:
        rows.append(
            [
                (0, -0.04, -0.569 + 0.481 * r),
                (-0.32 * r, 0, -0.57),
                (0, -0.04, -0.576 - 0.481 * r),
                (0.32 * r, 0, -0.57),
            ]
        )
    colors = [INK, HONEY, "B73E2C", MILK, "F06721", SEA, GOLD, SEA]
    quads = []
    paint = []
    for j, c in enumerate(colors):
        for i in range(4):
            a, b = j * 4 + i, j * 4 + (i + 1) % 4
            quads.append((a, b, b + 4, a + 4))
            paint.append(c)
    quads.extend([(32, 33, 34), (34, 35, 32)])
    solid([point for row in rows for point in row], quads, paint + [MILK, HONEY])
    kit.joint = 2
    for i in [-1, 0, 1]:
        x = i * 0.032
        tube(
            (0, -0.04, -1.035),
            (x, -0.04, -1.19 - 0.04 * (i == 0)),
            0.016,
            GOLD,
            0.009,
            n=4,
        )
    finish()


def bake():
    scene = bpy.data.scenes.new("OVERSLOP • Festival of Light")
    scene.display.shading.color_type = "MATERIAL"
    service()
    leads()
    lantern()
    pennant()
    assert len(kit.models) == 4
    for i, (_, obj) in enumerate(kit.objects):
        obj["model_id"] = 160 + i
        obj.location = [
            (0, 0, 0),
            (0, 0, 1.44),
            (1.97, -0.402, 1.44),
            (3, 0.402, 1.44),
        ][i]
        if i == 1:
            obj.scale.x = 4
        scene.collection.objects.link(obj)
    copy = kit.objects[0][1].copy()
    copy.location = (4, 0, 0)
    scene.collection.objects.link(copy)
    scene.view_layers[0].update()
    bpy.data.libraries.write(str(kit.OUT / "Mains.blend"), {scene}, compress=True)
    (kit.OUT / "mains.bin").write_bytes(b"".join(kit.models))


if __name__ == "__main__":
    bake()
