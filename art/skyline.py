"""OVERSLOP • the rim of the caldera. Run from Blender 5.2 via Blender MCP.

The mounting plane is the bottom of the gorge. -Y faces into the basin.
The two great works are continuous meshes with their own foundations, so
their broken spans and rigging stay together even from the opposite rim.
"""

import sys
from math import cos, sin, tau
from pathlib import Path
from random import Random

sys.path.insert(0, str(Path(__file__).resolve().parent))

import bpy
import frontier as kit
from frontier import begin, box, finish, loft, tube
from mathutils import Euler
from mathutils import Vector as V
from mathutils.bvhtree import BVHTree
from wilds import rings

# Ground, face, mineral seam, reflected shadow, sunward lip, grass/snow.
CHALK = ("726376", "CB9976", "F8DFAC", "946A69", "F7DDA0", "9FB755")
RED = ("76384A", "C66035", "FDCC8F", "933739", "F1924A", "FFAF58")
ICE = ("423A61", "776D90", "BBAFC7", "564966", "CEB69E", "FFF5DB")
INK, BRASS, TEAL, LIGHT = "292438", "C4793C", "277B80", "FFD37A"

# Ring height, width, pigment below. Narrow setbacks interrupt the strata.
BLUFF = [
    (0, 1.52, 0),
    (0.23, 1.04, 0),
    (0.33, 0.87, 1),
    (0.355, 0.9, 2),
    (0.38, 0.83, 3),
    (0.635, 0.768, 1),
    (0.704, 0.74, 3),
    (0.76, 0.868, 2),
    (0.92, 0.92, 4),
    (0.957, 0.91, 2),
    (1, 0.86, 5),
]
FIN = [
    (0, 2, 0),
    (0.197, 1.33, 1),
    (0.4, 0.87, 3),
    (0.71, 0.73, 1),
    (0.913, 0.455, 4),
    (1, 0.17, 5),
]
SLAB = [
    (0, 1.51, 0),
    (0.19, 1.08, 1),
    (0.35, 0.815, 3),
    (0.47, 0.77, 1),
    (0.526, 0.839, 2),
    (0.78, 0.684, 1),
    (0.843, 0.682, 2),
    (0.951, 0.606, 4),
    (1, 0.47, 5),
]
HOODOO = [
    (0, 1.48, 0),
    (0.21, 1.09, 1),
    (0.5, 0.575, 3),
    (0.552, 0.52, 2),
    (0.754, 0.384, 1),
    (0.815, 0.624, 3),
    (0.92, 0.764, 4),
    (0.949, 0.764, 2),
    (1, 0.664, 4),
]


def tint(hex_color, value):
    return bytes(
        max(0, min(255, round(c * value))) for c in bytes.fromhex(hex_color)
    ).hex()


def carve(rng, palette, profile, pos, h, w, depth, run, slope=0.0, sides=8):
    """Keep cracks aligned through each bed and angle the exposed crown."""
    origin = V((*pos, 0))
    edge = []
    for i in range(sides):
        a = (i + rng.uniform(-0.138, 0.138)) * tau / sides
        k = rng.uniform(0.81, 1.09)
        edge.append(
            (
                w * k * cos(a),
                depth * k * sin(a),
                rng.uniform(-0.025, 0.019),
                rng.uniform(0.76, 1.14),
            )
        )
    rows, paints = [], []
    for t, scale, band in profile:
        row = []
        line = []
        for x, y, dz, light in edge:
            k = scale * (1 + rng.uniform(-0.038, 0.038))
            z = h * (t + min(1, t * 2) * dz) + t * (x * slope - y * 0.09)
            row.append(origin + V((x * k + run * t, y * k, z)))
            line.append(tint(palette[band], light * rng.uniform(0.945, 1.036)))
        rows.append(row)
        if t > 0:
            paints.append(line)
    rings(rows, paints, True)


def flank(seed, colors, z, count):
    # Cracked fins surround the lower slopes. Lower, wider aprons sit on
    # alternating sides to keep the first few metres from forming a wall.
    rng = Random(seed)
    for j in range(count):
        x = 166 * (j / (count - 1) - 0.5)
        y = (24 + rng.uniform(0.0, 13.0)) * (1 if j % 2 == seed % 2 else -1)
        w = rng.uniform(8.0, 21.0)
        carve(
            rng,
            colors,
            FIN if j % 2 else SLAB,
            (x, y),
            z * rng.uniform(0.5, 1.17),
            w,
            w * 0.83,
            rng.uniform(-11, 13),
            0.34,
            5,
        )


def orchard(rng, trees, season):
    ground = BVHTree.FromPolygons(kit.points, kit.faces)
    for x, y, k in trees:
        hit, _, _, _ = ground.ray_cast((x, y, 200.0), (0, 0, -1))
        assert hit, "fix: place each root inside its stone crown"
        grove(rng, (x, y, hit.z - 0.155 * k), k, season)


def grove(rng, pos, size, season):
    # Shaped like the near-bank fig and thorn trees, visible in silhouette
    # even once the light has turned the colour of the valley air.
    dark, mid, top = season
    tube(
        pos,
        V(pos) + V((size * 0.18, 0, size * 0.79)),
        size * 0.09,
        dark,
        size * 0.042,
        4,
    )
    edge = [(cos(i * tau / 7), sin(i * tau / 7)) for i in range(7)]
    rings(
        [
            [
                V(pos)
                + V((0.18 + r * u, 0.83 * r * v, h + rng.uniform(-0.064, 0.064))) * size
                for u, v in edge
            ]
            for h, r in [(0.65, 0.141), (0.787, 0.59), (0.968, 0.49), (1.072, 0.163)]
        ],
        [[dark], [mid, top, mid], [top]],
        True,
    )


def beds():
    rng = Random(8736)
    begin("01 • Hanging orchard")
    carve(rng, CHALK, BLUFF, (-24, 8), 119, 59, 46, -19, 0.26, 11)
    carve(rng, CHALK, BLUFF, (44, -2), 81, 55, 36, 20, 0.23, 9)
    for x, y, h, w, r in [
        (-69, -7, 97, 17, -15),
        (-49, -19, 65, 23, -12),
        (-7, -21, 98, 16, -12),
        (15, -26, 49, 23, -1),
        (34, -13, 65, 16, 3),
        (81, 5, 73, 21, 8),
    ]:
        carve(rng, CHALK, SLAB, (x, y), h, w, w * 0.87, r, 0.16, 6)
    flank(891, CHALK, 50, 7)
    orchard(
        rng,
        [
            (-55, 6, 11),
            (-34, 13, 17),
            (-24, 8, 9),
            (55, -8, 11),
            (69, 1, 9),
            (78, 3, 6),
        ],
        ("354638", "739842", "DBC34C"),
    )
    finish()

    begin("02 • Knife edge")
    for x, y, h, w, r in [
        (-72, 2, 68, 25, 29),
        (-41, 1, 110, 49, 19),
        (14, 13, 136, 41, 31),
        (40, -3, 93, 25, 32),
        (62, 5, 42, 23, 41),
        (5, -11, 61, 19, 37),
        (-81, -4, 51, 28, 26),
        (-29, -17, 59, 12, 23),
    ]:
        carve(rng, CHALK, FIN, (x, y), h, w, 0.8 * w, r, 0.48, 6)
    flank(444, CHALK, 75, 8)
    finish()

    begin("03 • The flutes")
    for j, (x, y, h, w, r) in enumerate(
        [
            (-74, 7, 65, 27, -5),
            (-37, 11, 86, 28, -23),
            (7, 8, 123, 45, -8),
            (45, 2, 64, 26, -6),
            (78, 7, 77, 22, -2),
            (-65, -12, 43, 14, -9),
            (-26, -19, 64, 19, -6),
            (17, -28, 111, 16, -13),
            (37, -12, 53, 15, 3),
        ]
    ):
        carve(
            rng,
            RED,
            HOODOO if j in (0, 4) else BLUFF if j == 2 else SLAB,
            (x, y),
            h,
            w,
            w * 0.823,
            r,
            -0.14,
            7,
        )
    flank(1983, RED, 63, 10)
    orchard(
        rng,
        [(-21, 4, 8), (-9, 13, 12), (1, 9, 7), (76, 7, 9)],
        ("662C30", "D45C24", "FFB227"),
    )
    finish()

    begin("04 • Glacier")
    for x, y, h, w, r in [
        (-75, 5, 88, 29, 27),
        (-52, 14, 108, 32, 28),
        (-14, 8, 145, 53, 22),
        (24, 8, 95, 30, -3),
        (65, 0, 83, 32, 10),
        (-37, -15, 68, 27, 28),
        (13, -16, 79, 26, 9),
        (31, -12, 48, 18, 12),
    ]:
        carve(rng, ICE, FIN, (x, y), h, w, w * 0.64, r, 0.67, 7)
    for x, y, h in [(-18, -17, 129), (19, 20, 111), (47, -16, 64), (-59, -8, 98)]:
        carve(rng, ICE, FIN, (x, y), h, 14, 12, 26, 0.83, 5)
    finish()


def broken_span():
    rng = Random(7952)
    begin("05 • Last run of the high line")
    # Broad hollow arch, fluted abutments, lighter stripe across the underside.
    # Each section goes round its outside viewed along X.
    rows = []
    for x, bottom, top, width in [
        (-70, 8, 116, 33),
        (-56, 32, 113, 29),
        (-49, 57, 111, 25),
        (-41, 76, 110, 21),
        (-24, 88, 109, 20),
        (-13, 91, 108, 18),
        (5, 89, 108, 17),
        (21, 85, 106, 17),
        (32, 76, 105, 22),
        (41, 58, 103, 24),
        (48, 19, 102, 28),
        (68, 5, 98, 29),
    ]:
        rows.append(
            [
                (
                    x + rng.uniform(-1.75, 1.75),
                    -width * ky,
                    bottom + (top - bottom) * k + rng.uniform(-0.81, 0.81),
                )
                for ky, k in [
                    (0.57, 0),
                    (0.964, 0.148),
                    (1, 0.587),
                    (0.963, 0.718),
                    (0.987, 0.846),
                    (0.78, 1),
                    (-0.78, 1),
                    (-1, 0.81),
                    (-1, 0.182),
                    (-0.5, 0),
                ][::-1]
            ]
        )
    rings(
        rows,
        [
            [
                tint(RED[b], rng.uniform(0.874, 1.046))
                for b in (3, 1, 4, 5, 4, 2, 1, 3, 0, 0)
            ]
            for _ in rows[1:]
        ],
    )
    for x, y, h, w, r in [
        (-114, 7, 138, 54, -7),
        (-82, 11, 127, 49, -3),
        (-68, -5, 119, 35, 0),
        (67, 9, 104, 46, -4),
        (90, 6, 87, 43, 12),
        (126, 6, 65, 27, -3),
        (-104, -24, 113, 19, -4),
        (-84, -27, 70, 15, -3),
        (-64, -19, 92, 13, 4),
        (-56, -9, 63, 13, 1),
        (59, -11, 75, 14, -4),
        (72, -18, 89, 16, 8),
        (97, -25, 54, 14, 5),
    ]:
        carve(rng, RED, SLAB, (x, y), h, w, 0.89 * w, r, -0.23, 7)
    orchard(
        rng,
        [
            (-85, -9, 8),
            (-60, 6, 7),
            (78, -8, 10),
            (91, 1, 6),
            (101, 7, 8),
            (-107, -19, 9),
        ],
        ("662C30", "D45C24", "FFB227"),
    )

    kit.joint = 1
    # A trestle with one bay knocked out. Broken rails jut into the gap.
    for a, b, n in [(-116.0, -4.0, 5), (16.0, 83.0, 3)]:
        span = b - a
        box((a + b) / 2, 0, 128, span + 3, 8, 4, INK)
        for v in [-3, 3]:
            box((a + b) / 2, v, 130, span + 4, 0.84, 1.1, BRASS)
            box((a + b) / 2, v, 133, span, 0.62, 0.79, INK)
            for i in range(n + 1):
                x = a + span * i / n
                tube((x, v, 129), (x, v, 133), 0.47, INK, n=4)
                for side in [-1, 1]:
                    tube(
                        (x + side * 3.5, v * 1.64, 98 if abs(x) < 52 else 63),
                        (x, v, 127),
                        1.29,
                        INK,
                        n=4,
                    )
                if i < n:
                    tube((x, v, 110), (x + span / n, v, 127), 0.71, INK, n=4)
        for v in [-3, 0, 3]:
            k = b + 2 if b < 0 else a - 2
            tube(
                (k, v, 128),
                (
                    k + rng.uniform(2, 7) * (1 if k < 0 else -1),
                    v,
                    rng.uniform(119, 129),
                ),
                0.67,
                INK,
                n=4,
            )
    finish()


def clock():
    rng = Random(1973)
    begin("06 • Sundered sun clock")
    for x, y, h, w, r in [
        (-102, 0, 78, 29, 8),
        (-69, 13, 62, 27, 18),
        (-31, 21, 95, 32, 23),
        (-18, 17, 138, 36, 18),
        (19, 10, 98, 33, 4),
        (47, 9, 69, 25, 14),
        (89, 0, 72, 32, 8),
        (-18, -21, 56, 27, 10),
        (54, -8, 44, 23, 12),
        (-84, -11, 44, 16, 6),
    ]:
        carve(rng, ICE, FIN, (x, y), h, w, 0.83 * w, r, 0.21, 6)
    for x, y, h in [(-116, -12, 62), (112, -11, 56), (42, -59, 43)]:
        carve(rng, CHALK, BLUFF, (x, y), h, 28, 26, 1, 0.06, 7)
        box(x, y, h, 16, 14, 5, INK, 2)
        box(x, y, h + 3, 14, 10, 3, BRASS, 2)
    kit.joint = 1
    mat = Euler((-0.46, 0.314, 0.075)).to_matrix()

    def at(a, r, d=0.0):
        return V((0, -7, 131)) + mat @ V((cos(a) * r, d, sin(a) * r))

    def arc(lo, hi, step, r, w, depth, paint):
        loft(
            [
                [
                    at(a, r + dr, d)
                    for dr, d in [
                        (0, -depth / 2),
                        (0, depth / 2),
                        (-w, depth / 2),
                        (-w, -depth / 2),
                    ]
                ]
                for a in [lo + (hi - lo) * i / step for i in range(step + 1)]
            ],
            paint,
        )

    for a, b in [(0.27, 1.09), (1.54, 3.83), (4.119, 6.55)]:
        n = round((b - a) * 7)
        arc(a, b, n, 62, 9, 8, INK)
        arc(a, b, n, 60, 5, 8.5, TEAL)
        arc(a, b, n, 62.6, 1.4, 9, LIGHT)
        arc(a, b, n, 54, 1.4, 9, BRASS)
        for side, edge in [(-1, a), (1, b)]:
            arc(edge, edge + side * 0.117, 1, 60, 3, 4, BRASS)
    for i in range(8):
        a = i * tau / 8
        if i in (1, 4, 7):
            tube(at(a, 21), at(a, 56), 1.65, BRASS, n=6)
        elif i != 5:  # The entire fifth spoke is gone with that bite of the rim.
            tube(at(a, 33), at(a, 56), 1.49, INK, n=5)
        tube(at(a, 7), at(a, 30 if i % 2 == 0 else 22), 6.5, BRASS, 0.77, 5)
    for r, d, c in [(15, 6, INK), (12, 7, BRASS), (9, 8, TEAL)]:
        tube(at(0, 0, -d), at(0, 0, d), r, c, n=12)
    tube(at(0, 0, -5), at(0, 0, -61), 6.7, LIGHT, 0.34, 7)
    tube(at(0, 0, 7), at(0, 0, 29), 7, INK, 4, 6)
    for a, x, y, z in [
        (3.498, -116, -12, 65),
        (6.12, 112, -11, 59),
        (4.64, 42, -59, 46),
    ]:
        arc(a - 0.087, a + 0.087, 3, 64, 13, 12, BRASS)
        tube(at(a, 58, -4), at(a, 58, -8), 2.57, INK, n=8)
        tube(at(a, 58, -8), at(a, 58, -9), 1.79, LIGHT, n=6)
        start = at(a, 59, -5)
        end = V((x, y, z))
        tube(end - V((0, 3, 0)), end + V((0, 3, 0)), 5, INK, n=8)
        last = start
        for i in range(1, 13):
            t = i / 12
            point = start.lerp(end, t) - V((0, 0, 33 * t * (1 - t)))
            tube(last, point, 1.6 if i % 2 else 0.92, INK, n=4)
            last = point
    finish()


def bake():
    beds()
    broken_span()
    clock()
    scene = bpy.data.scenes.new("OVERSLOP • Beyond the gorge")
    scene.display.shading.color_type = "MATERIAL"
    for i, (_, obj) in enumerate(kit.objects):
        obj["model_id"] = 122 + i
        obj.location = (354 * (i % 3), 280 * (i // 3), 0)
        scene.collection.objects.link(obj)
    scene.view_layers[0].update()
    bpy.data.libraries.write(str(kit.OUT / "Skyline.blend"), {scene}, compress=True)
    (kit.OUT / "skyline.bin").write_bytes(b"".join(kit.models))


if __name__ == "__main__":
    bake()
