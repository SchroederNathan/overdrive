"""Reservoir life for OVERSLOP. Run this script in Blender.

The XY plane is the waterline on the lily and the root line on the bank.
The footprint under each leaf receives the local water reflection in game.
"""

import sys
from math import cos, sin, tau
from pathlib import Path
from random import Random

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bpy
import frontier as kit
from frontier import begin, finish, loft, solid, tube

rng = Random(25273)
rand = rng.uniform


def pad(x, y, radius, turn, color, curl):
    # A nearly closed fan. The notch ends at the petiole, rather than
    # cutting right through to the opposite edge of the pad.
    steps = 17
    arc = tau - rand(0.27, 0.57)
    phase = rand(0, tau)
    outline = []
    for i in range(steps + 1):
        a = turn + arc * i / steps
        r = radius * (1 + 0.08 * cos(a - turn) + rand(-0.027, 0.028))
        outline.append(
            (r * cos(a), r * 0.916 * sin(a), curl * (0.59 + 0.36 * sin(a * 4 + phase)))
        )
    kit.joint = 1
    # Wet, dark meniscus extends slightly beyond the leaf. The shader
    # offsets this footprint toward the shadow without moving the stem.
    fan = [(0, i + 1, i + 2) for i in range(steps)]
    solid(
        [(x, y, 0.007)]
        + [(x + u * 1.081, y + v * 1.081, 0.007) for u, v, _ in outline],
        fan,
        "18575B",
    )
    kit.joint = 0
    pts = [(x, y, 0.022)]
    for k in [0.86, 1]:
        pts.extend(
            (x + u * k, y + v * k, 0.028 + rise * k**3) for u, v, rise in outline
        )
    rim = [(i + 1, i + 2 + steps, i + 3 + steps, i + 2) for i in range(steps)]
    colors = [color[i % 3] for i in range(steps)]
    colors += [color[3]] * steps
    solid(pts, fan + rim, colors)


def bloom(x, y, z):
    kit.joint = 2
    tube((x, y, -0.0), (x, y, z), 0.012, "537746", 0.019, n=6)
    for row, (n, length, height, width) in enumerate(
        [
            (11, 0.154, 0.064, 0.044),
            (9, 0.121, 0.112, 0.038),
            (7, 0.070, 0.131, 0.024),
        ]
    ):
        for i in range(n):
            a = tau * (i / n + row * 0.17)
            r = length * rand(0.86, 1.12)
            h = height * rand(0.82, 1.08)
            pts = []
            for u, w, t in [
                (0.041, 0, 0.0),
                (0.45, 1, 0.19),
                (0.78, 0.62, 0.56),
                (1, 0, 1.0),
            ]:
                for s in [0] if w == 0 else [-1, 0, 1]:
                    radial = 0.013 + r * u
                    v = s * w * width
                    pts.append(
                        (
                            x + radial * cos(a) - v * sin(a),
                            y + radial * sin(a) + v * cos(a),
                            z + row * 0.008 + h * t + abs(s) * 0.013 * w,
                        )
                    )
            # Two bowed halves per petal with a warm rolled edge.
            solid(
                pts,
                [
                    (0, 1, 2),
                    (0, 2, 3),
                    (1, 4, 5, 2),
                    (2, 5, 6, 3),
                    (4, 7, 5),
                    (5, 7, 6),
                ],
                ["E95D5C", "F29168", "FFB483", "FFD999", "FFF5C3", "FFFCE0"],
            )
    kit.joint = 3
    tube((x, y, z + 0.014), (x, y, z + 0.087), 0.021, "E16923", 0.032, n=9)
    for i in range(9):
        a = tau * i / 9
        u, v = 0.031 * cos(a), 0.031 * sin(a)
        tube(
            (x + u, y + v, z + 0.062),
            (x + u * 1.12, y + v * 1.12, z + rand(0.092, 0.111)),
            0.0052,
            "FFE348",
            0.0039,
            n=4,
        )


def raft():
    begin("Drift • honey star lily")
    jade = ["689444", "A0BA46", "93AE40", "D4CD64"]
    russet = ["966035", "B88135", "B68745", "F2AF50"]
    moss = ["476B40", "759949", "728B36", "ABC553"]
    pad(-0.118, 0.048, 0.246, -0.42, jade, 0.021)
    pad(0.391, 0.124, 0.195, 2.35, moss, 0.023)
    pad(0.117, -0.348, 0.171, 0.46, jade, 0.035)
    pad(-0.353, 0.412, 0.144, 0.98, moss, 0.029)
    pad(-0.49, -0.204, 0.143, 2.23, russet, 0.036)
    pad(0.048, 0.473, 0.116, 4.33, russet, 0.027)
    bloom(-0.108, 0.082, 0.071)
    kit.joint = 2
    tube((0.36, 0.11, 0.0), (0.415, 0.144, 0.172), 0.011, "8BC364", 0.007, n=5)
    loft(
        [
            [
                (0.415 + r * cos(tau * i / 7), 0.144 + r * sin(tau * i / 7), z)
                for i in range(7)
            ]
            for z, r in [(0.143, 0.014), (0.186, 0.041), (0.241, 0.021), (0.25, 0.003)]
        ],
        ["9BA940"] * 7 + ["F6A966"] * 7 + ["FFEDC2"] * 7 + ["C06747", "FDFACF"],
    )
    finish()


def rushes():
    begin("Strand • copper bulrush")
    for j in range(26):
        angle = tau * j * 0.381966011
        c, s = cos(angle), sin(angle)
        height = rand(0.47, 1.04)
        reach = rand(0.11, 0.47)
        width = rand(0.017, 0.039)
        foot = rand(0.012, 0.096)
        pts = []
        for t, w in [(0.0, 0.64), (0.28, 1.0), (0.7, 0.68), (1.0, 0.0)]:
            for side in [0] if w == 0 else [-1, 0, 1]:
                r = foot + reach * t**2 - abs(side) * 0.011 * w
                v = width * side * w
                pts.append(
                    (
                        c * r - s * v,
                        s * r + c * v,
                        height * (1.52 * t - 0.52 * t * t) - 0.116 * (1 - t) ** 3,
                    )
                )
        faces = [
            (0, 3, 4, 1),
            (1, 4, 5, 2),
            (3, 6, 7, 4),
            (4, 7, 8, 5),
            (6, 9, 7),
            (7, 9, 8),
        ]
        solid(pts, faces, ["263C3A", "426035", "4D7534", "92AF3F", "749139", "CDDB65"])
    for j in range(4):
        a = 2.4 * j + 1
        h = rand(0.78, 1.15)
        u, v = cos(a) * rand(0.122, 0.211), sin(a) * rand(0.166, 0.29)

        def stem(z, h=h, u=u, v=v):
            return (u * z / h, v * z / h, z)

        tube(stem(-0.121), stem(h + 0.215), 0.009, "867848", 0.006, n=5)
        tube(stem(h - 0.04), stem(h), 0.014, "744422", 0.032, n=6)
        tube(stem(h), stem(h + 0.139), 0.032, "D4631F", 0.029, n=6)
        tube(stem(h + 0.139), stem(h + 0.171), 0.029, "FFBB48", 0.016, n=6)
    finish()


def cobbles():
    begin("Strand • wave polished shale")
    for j, (x, y, w, d, h) in enumerate(
        [
            (-0.065, 0.078, 0.241, 0.178, 0.209),
            (0.297, -0.08, 0.16, 0.21, 0.137),
            (-0.328, -0.128, 0.149, 0.183, 0.103),
            (0.121, 0.279, 0.087, 0.09, 0.067),
            (-0.172, 0.318, 0.122, 0.089, 0.086),
            (-0.068, -0.224, 0.104, 0.083, 0.067),
            (0.484, 0.082, 0.05, 0.073, 0.051),
        ]
    ):
        n = 8 if j < 3 else 6
        phase = rand(0, tau)
        seed = [
            (
                w * rand(0.9, 1.09) * cos(phase + tau * i / n),
                d * rand(0.86, 1.13) * sin(phase + tau * i / n),
            )
            for i in range(n)
        ]
        rings = []
        for k, z in [(0.67, -0.239), (1.0, 0.013), (0.86, h * 0.67), (0.54, h)]:
            rings.append([(x + u * k, y + v * k, z + u * 0.112) for u, v in seed])
        colors = (
            ["474F5C", "787982", "B2A793", "DDD0AF"]
            if j % 3
            else ["2F474D", "526970", "879996", "B7BFA7"]
        )
        loft(rings, [c for c in colors[:3] for _ in range(n)] + [colors[0], colors[3]])
    finish()


def bake():
    scene = bpy.data.scenes.new("OVERSLOP • Stillwater")
    scene.display.shading.color_type = "MATERIAL"
    raft()
    rushes()
    cobbles()
    assert len(kit.models) == 3
    for i, (_, obj) in enumerate(kit.objects):
        obj["model_id"] = 157 + i
        obj.location = (1.7 * i, 0, 0)
        scene.collection.objects.link(obj)
    scene.view_layers[0].update()
    bpy.data.libraries.write(str(kit.OUT / "Strand.blend"), {scene}, compress=True)
    (kit.OUT / "strand.bin").write_bytes(b"".join(kit.models))


if __name__ == "__main__":
    bake()
