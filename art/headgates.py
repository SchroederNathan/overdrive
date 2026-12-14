"""Four portals over the pressure lifts. Run once in Blender with an empty scene.

The runner travels towards -Y. Dress both sides, since the front faces the
pool. Keep the central five metres clear to a height of at least 8.5 m.
"""

import sys
from math import cos, pi, sin, tau
from pathlib import Path
from random import Random

sys.path.insert(0, str(Path(__file__).resolve().parent))

import bpy
import frontier as kit
from actors.enamel import SIDES, ball, pipe, ring, shell
from basin import (
    BEAM,
    BRASS,
    GOLD,
    ICE,
    INDIGO,
    INK,
    IRON,
    JADE,
    NIGHT,
    OAK,
    ORANGE,
    OX,
    PEARL,
    RED,
    RIM,
    ROSE,
    RUST,
    SEA,
    TURQ,
)
from frontier import begin, box, fin, finish, loft, tube, wheel

IVORY, CHALK, SAND, TEA = "F5DEB5", "E1C6A0", "BE9271", "987159"
FERN, LIME, BUD, PETAL = "478152", "B3CF4B", "DB3670", "FF96AE"
STEEL, BLUEBLACK, DARK = "49769A", "26384D", "201F32"


def band(z, inner, width, depth, paint, steps=18, section=(0, pi), y=0):
    # Closed wedge per voussoir. Separate courses can take separate colours.
    def face(a):
        return [
            (r * cos(a), y + v, z + r * sin(a))
            for r, v in [
                (inner, -depth * 0.5),
                (inner + width, -depth * 0.5),
                (inner + width, depth * 0.5),
                (inner, depth * 0.5),
            ]
        ]

    a, b = section
    d = (b - a) / steps
    for i in range(steps):
        loft(
            [face(a + d * i), face(a + d * (i + 1))],
            paint[i % len(paint)] if isinstance(paint, tuple) else paint,
        )


def diamond(x, y, z, w, h, depth, paint):
    fin([(x - w, z), (x, z + h), (x + w, z), (x, z - h)], y, depth, paint)


def cups(x, z):
    tube((x, 0, z - 0.57), (x, 0, z + 0.1), 0.072, BRASS, n=6)
    kit.joint = 2
    for i in range(4):
        a = i * pi / 2
        u, v = cos(a), sin(a)
        c = (x + 0.582 * u, 0.582 * v, z)
        tube((x, 0, z), c, 0.031, IRON, n=5)
        tube(
            (c[0] - 0.123 * v, c[1] + 0.123 * u, z),
            (c[0] + 0.119 * v, c[1] - 0.119 * u, z),
            0.065,
            GOLD,
            0.176,
            n=8,
        )
        tube(
            (c[0] + 0.118 * v, c[1] - 0.118 * u, z),
            (c[0] + 0.134 * v, c[1] - 0.134 * u, z),
            0.149,
            OX,
            n=8,
        )
    kit.joint = 0


def garden(x, y, z, seed):
    # Bloom clusters and alternating leaves attached to a common vine.
    roll = Random(seed).uniform
    for strand in range(3):
        k = roll(0.21, 0.35)
        p = (x + (strand - 1) * 0.45, y * 0.72, z - 0.23)
        n = 5 + (strand + seed) % 4
        for j in range(n):
            t = (j + 1) / n
            a, b, h = p
            q = (
                a + roll(-0.19, 0.19),
                y * (1.08 if j > 0 else 1.023),
                z + 0.14 - j * k,
            )
            tube(p, q, 0.052, FERN, 0.035, n=4)
            p = q
            a, b, h = p
            dx = roll(0.176, 0.323) * (-1 if (strand + j) % 2 else 1)
            fin(
                [
                    (a, h),
                    (a + dx * 0.53, h + 0.127),
                    (a + dx, h - 0.091),
                    (a + dx * 0.54, h - 0.207),
                ],
                b,
                0.071,
                LIME if j % 3 == 0 else FERN,
            )
            if t < 0.8 and (j + strand) % 2 == 0:
                for m in range(4):
                    angle = m * pi / 2 + 0.34
                    cx = a + 0.118 * cos(angle)
                    cz = h + 0.117 * sin(angle)
                    diamond(
                        cx, b * 1.063, cz, 0.102, 0.123, 0.133, PETAL if m % 2 else BUD
                    )
                wheel(a, b * 1.13, h, 0.072, 0.083, GOLD, 6)


def lotus():
    begin("Canal • garden of the rising sun")
    for s in SIDES:
        x = 4.02 * s
        box(x, 0, 5.62, 1.874, 1.812, 11.32, SAND, 0.15)
        for j in range(11):
            box(
                x,
                0,
                0.531 + j * 1.016,
                1.934,
                1.921,
                0.995,
                [CHALK, IVORY, CHALK][j % 3],
                0.103,
            )
        for z, h, w, c in [
            (0.27, 0.68, 2.344, SAND),
            (0.727, 0.276, 2.266, CHALK),
            (1.025, 0.33, 2.191, SEA),
            (1.253, 0.156, 2.25, BRASS),
            (6.52, 0.232, 2.144, GOLD),
            (6.79, 0.314, 2.278, CHALK),
            (10.35, 0.28, 2.238, SAND),
            (10.64, 0.324, 2.217, GOLD),
            (11.4, 0.733, 2.243, TURQ),
            (11.871, 0.287, 2.434, SAND),
            (12.212, 0.431, 2.491, IVORY),
        ]:
            box(x, 0, z, w, w * 0.944, h, c, 0.126)
        box(x, 0, 10.985, 2.121, 2.12, 0.465, IVORY, 0.087)
        for side in SIDES:
            for a in SIDES:
                box(x + 0.328 * a, side * 0.994, 3.87, 0.098, 0.103, 5.04, BRASS)
            box(x, side * 0.981, 3.87, 0.598, 0.089, 5.03, SEA)
            for j in range(7):
                diamond(x, side * 1.039, 1.743 + j * 0.714, 0.282, 0.343, 0.069, TURQ)
            box(x, side * 0.994, 8.656, 0.852, 0.118, 3.142, TURQ, 0.061)
            for j in range(3):
                diamond(x, side * 1.074, 7.66 + 0.972 * j, 0.362, 0.414, 0.11, SEA)
            garden(x, side * 1.21, 12.394, 41 + 17 * s + side)
    # The arch keystone and the mosaic continue onto its soffit.
    band(6.992, 3.09, 0.806, 1.84, (CHALK, IVORY, CHALK, SAND, IVORY))
    band(6.992, 3.022, 0.132, 1.969, BRASS)
    band(6.992, 3.363, 0.292, 1.919, (TURQ, SEA, TURQ))
    band(6.992, 3.697, 0.09, 1.965, GOLD)
    for s in SIDES:
        fin(
            [
                (s * 3.48, 7.33),
                (s * 3.48, 10.79),
                (0.0, 10.79),
                (s * 1.536, 10.113),
                (s * 2.768, 9.116),
            ],
            0,
            1.594,
            CHALK,
        )
    for z, w, h, d, c in [
        (10.68, 7.11, 0.334, 1.891, BRASS),
        (11.13, 7.631, 0.662, 1.938, SEA),
        (11.62, 7.611, 0.336, 1.976, GOLD),
        (11.938, 7.748, 0.463, 2.141, IVORY),
    ]:
        box(0, 0, z, w, d, h, c, 0.06)
    for s in SIDES:
        for i in range(-5, 6):
            diamond(i * 0.579, s * 0.983, 11.13, 0.276, 0.281, 0.08, TURQ)
        fin(
            [(-0.86, 11.94), (0.86, 11.94), (0.635, 9.841), (0, 9.55), (-0.635, 9.841)],
            s * 1.061,
            0.239,
            SAND,
        )
        fin(
            [
                (-0.724, 11.806),
                (0.724, 11.806),
                (0.527, 9.951),
                (0, 9.708),
                (-0.527, 9.951),
            ],
            s * 1.21,
            0.141,
            IVORY,
        )
        for t in SIDES:
            fin(
                [
                    (0, 10.212),
                    (t * 0.1, 10.848),
                    (t * 0.601, 11.2),
                    (t * 0.489, 10.554),
                ],
                s * 1.334,
                0.136,
                BRASS,
            )
        diamond(0, s * 1.393, 10.918, 0.219, 0.632, 0.136, GOLD)
        kit.joint = 4
        diamond(0, s * 1.479, 10.958, 0.096, 0.303, 0.076, ICE)
        kit.joint = 0
    finish()


def truss(x0, x1, z0, z1, y, n, vertical=False, paint=RIM):
    for i in range(n):
        a, b = i / n, (i + 1) / n
        if vertical:
            x, xx = x0, x1
            z, zz = z0 + (z1 - z0) * a, z0 + (z1 - z0) * b
        else:
            x, xx = x0 + (x1 - x0) * a, x0 + (x1 - x0) * b
            z, zz = z0, z1
        tube((x, y, z), (xx, y, zz), 0.088, paint, n=4)
        tube((x, y, zz), (xx, y, z), 0.084, paint, n=4)


def weather():
    begin("Cloud Reach • meridian observatory")
    for s in SIDES:
        x = s * 4.046
        for j in range(7):
            w = 2.297 - 0.099 * j
            box(
                x,
                0,
                0.43 + 0.843 * j,
                w,
                w * 0.925,
                0.827,
                (CHALK, SAND, IVORY, CHALK)[j % 4],
                0.104,
            )
        for z, h, w, c in [
            (0.143, 0.38, 2.374, TEA),
            (0.735, 0.297, 2.29, SAND),
            (5.62, 0.288, 2.08, SEA),
            (5.94, 0.363, 2.112, IVORY),
            (6.28, 0.288, 1.813, IRON),
        ]:
            box(x, 0, z, w, w * 0.938, h, c, 0.07)
        for d in SIDES:
            for u in SIDES:
                box(x + 0.624 * u, d * 0.651, 8.871, 0.179, 0.17, 5.487, SEA)
            for z in [6.42, 7.69, 8.96, 10.23, 11.52]:
                box(x, d * 0.644, z, 1.544, 0.241, 0.169, STEEL)
                for u in SIDES:
                    wheel(x + 0.623 * u, d * 0.781, z, 0.066, 0.07, GOLD, 6)
            truss(x - 0.615, x + 0.615, 6.4, 11.51, d * 0.612, 4, True)
        box(x, 0, 11.659, 1.611, 1.789, 0.184, IRON, 0.075)
    for s in SIDES:
        band(6.38, 3.34, 0.35, 0.237, OAK, y=0.499 * s)
        for j in range(1, 10):
            a = pi * j / 10
            box(
                cos(a) * 3.652,
                0.51 * s,
                6.38 + sin(a) * 3.665,
                0.237,
                0.36,
                0.266,
                STEEL,
                0.033,
            )
        truss(-3.412, 3.412, 10.19, 11.533, 0.677 * s, 5, False, STEEL)
        for u in range(-5, 6, 2):
            box(u * 0.687, s * 0.676, 10.871, 0.146, 0.134, 1.39, IRON)
        for z in [10.167, 11.553]:
            box(0, s * 0.666, z, 7.34, 0.253, 0.198, SEA)
        for j in range(-3, 4):
            a = pi / 2 + pi * j / 8
            t = 10.13 - (6.38 + 3.592 * sin(a))
            box(3.595 * cos(a), s * 0.48, 10.167 - t / 2, 0.116, 0.145, t + 0.134, IRON)
        # The eight-point rose is separate from the compass needle.
        for y, r, k, c in [
            (0.837, 1.382, 0.295, BEAM),
            (0.991, 1.267, 0.165, BRASS),
            (1.083, 1.092, 0.105, BLUEBLACK),
        ]:
            wheel(0, s * y, 10.939, r, k, c, 20)
        for j in range(8):
            a = j * pi / 4
            q = 1.16 if j % 2 else 1.619
            u, v = cos(a), sin(a)
            for t in SIDES:
                fin(
                    [
                        (0, 10.939),
                        (q * u, 10.939 + q * v),
                        (0.48 * u - 0.206 * t * v, 10.939 + 0.48 * v + 0.206 * t * u),
                    ],
                    s * 1.18,
                    0.079,
                    GOLD if t == 1 else BRASS,
                )
        wheel(0, s * 1.24, 10.939, 0.328, 0.151, RUST, 12)
        wheel(0, s * 1.335, 10.939, 0.192, 0.135, ICE, 10)
    tube((-3.99, 0, 11.68), (-3.99, 0, 14.73), 0.065, IRON, n=7)
    for s in SIDES:
        tube((-3.99, 0, 12.917), (-3.99 + 0.714 * s, 0, 11.71), 0.041, INK, n=4)
    tube((-3.99, 0, 14.25), (-3.624, 0, 14.25), 0.043, RIM, n=6)
    # A tapered fabric cone, with a steel hoop on the mast.
    ring((-3.596, 0, 14.25), (1, 0, 0), 0.409, 0.472, 0.097, BRASS)
    kit.joint = 1
    for i in range(6):

        def loop(j):
            x = -3.561 + 0.493 * j
            z = 14.25 - 0.135 * j + 0.017 * j * j
            r = 0.446 - 0.05 * j
            return [
                (x, r * cos(a * tau / 10), z + r * sin(a * tau / 10)) for a in range(10)
            ]

        loft([loop(i), loop(i + 1)], RED if i % 2 == 0 else PEARL)
    kit.joint = 0
    box(4.046, 0, 11.928, 0.37, 0.37, 0.52, BRASS, 0.061)
    cups(4.046, 12.67)
    finish()


def hoist():
    begin("Rust Ridge • twin drum hoist")
    # The steelwork carries the load. Riveted enamel covers and flues
    # share the same outline as the furnace fronts at street level.
    for s in SIDES:
        x = 4.04 * s
        box(x, 0, 0.423, 2.289, 2.572, 1.014, TEA, 0.184)
        box(x, 0, 1.051, 2.184, 2.481, 0.296, BRASS, 0.207)
        box(x, 0, 1.87, 1.905, 2.28, 1.332, OX, 0.217)
        box(x, 0, 2.539, 1.914, 2.14, 0.256, RUST, 0.128)
        for dy in SIDES:
            for dx in SIDES:
                box(x + dx * 0.638, dy * 0.737, 6.392, 0.244, 0.25, 8.502, BLUEBLACK)
                box(x + dx * 0.638, dy * 0.871, 6.392, 0.102, 0.058, 8.412, ORANGE)
            truss(x - 0.64, x + 0.64, 2.552, 9.758, dy * 0.732, 5, True, IRON)
            fin(
                [
                    (x - 0.892, 1.197),
                    (x + 0.892, 1.197),
                    (x + 0.572, 2.97),
                    (x - 0.572, 2.97),
                ],
                dy * 1.096,
                0.143,
                ORANGE,
            )
            for j in range(-2, 3):
                box(x + j * 0.206, dy * 1.182, 1.996, 0.118, 0.075, 1.109, OX)
            for z in (2.581, 4.01, 5.44, 6.878, 8.34):
                box(x, dy * 0.861, z, 1.529, 0.235, 0.174, IRON)
                for t in SIDES:
                    wheel(x + t * 0.637, dy * 0.995, z, 0.071, 0.084, BRASS, 6)
            tube(
                (x - s * 0.616, dy * 0.73, 7.721),
                (x - s * 1.987, dy * 0.73, 9.817),
                0.163,
                RUST,
                n=6,
            )
        box(x, 0, 10.124, 1.952, 2.109, 2.851, ORANGE, 0.149)
        for dy in SIDES:
            box(x, dy * 1.086, 10.124, 1.435, 0.149, 2.52, INK)
            for j in range(4):
                dz = 9.15 + j * 0.534
                fin(
                    [
                        (x - 0.619, dz - 0.207),
                        (x - 0.619, dz + 0.075),
                        (x + 0.619, dz + 0.587),
                        (x + 0.619, dz + 0.305),
                    ],
                    dy * 1.18,
                    0.062,
                    GOLD,
                )
            for dx in SIDES:
                for j in range(5):
                    wheel(
                        x + dx * 0.798,
                        dy * 1.095,
                        9.062 + 0.524 * j,
                        0.061,
                        0.117,
                        PEARL,
                        7,
                    )
        # A curved chimney and a maintenance valve on opposite sides.
        u = 5.23 * s
        pipe(
            [
                (x, 0, 2.016),
                (x + s * 0.843, 0, 2.016),
                (u, 0, 2.427),
                (u, 0, 6.993),
                (u + 0.088 * s, 0, 7.269),
                (u + 0.321 * s, 0, 7.502),
            ],
            0.221,
            BRASS,
            9,
        )
        for z in (2.861, 3.161, 5.244, 6.758):
            tube((u, 0, z - 0.077), (u, 0, z + 0.077), 0.298, RUST, n=8)
            box(x + s * 0.893, 0, z, 0.553, 0.414, 0.167, IRON)
        # The grooved wire drum turns about X, between bolted A frames.
        x = s * 2.419
        for dx in SIDES:
            xx = x + dx * 0.992
            for dy in SIDES:
                tube((xx, dy * 0.798, 11.546), (xx, 0, 12.36), 0.138, IRON, n=5)
            tube((xx - 0.11, 0, 12.34), (xx + 0.11, 0, 12.34), 0.251, BRASS, n=8)
        tube((x - 1.164, 0, 12.34), (x + 1.164, 0, 12.34), 0.143, OX, n=9)
        kit.joint = 2
        for j in range(-5, 6):
            u = x + j * 0.149
            tube(
                (u - 0.0745, 0, 12.34),
                (u + 0.0745, 0, 12.34),
                0.671 if abs(j) == 5 else 0.526,
                [RUST, IRON, INK][0 if abs(j) == 5 else 1 + j % 2],
                n=12,
            )
        for j in range(6):
            a = j * pi / 3
            for dx in SIDES:
                tube(
                    (x + dx * 0.845, 0.196 * sin(a), 12.34 + 0.196 * cos(a)),
                    (x + dx * 0.845, 0.591 * sin(a), 12.34 + 0.591 * cos(a)),
                    0.073,
                    BRASS,
                    n=5,
                )
        kit.joint = 0
    for s in SIDES:
        tube((-2.451, s * 0.512, 12.37), (2.451, s * 0.512, 12.37), 0.045, INK, n=6)
        truss(-3.37, 3.37, 9.78, 11.45, 0.744 * s, 5)
        for z in (9.654, 11.515):
            box(0, 0.743 * s, z, 8.821, 0.369, 0.327, IRON)
            box(0, 0.924 * s, z, 8.66, 0.095, 0.093, BRASS)
        for i, c in enumerate([INK, GOLD, OX, BRASS, INK, ORANGE]):
            diamond(
                0,
                s * (0.988 + i * 0.072),
                10.601,
                1.568 - i * 0.251,
                1.451 - i * 0.247,
                0.127,
                c,
            )
        kit.joint = 4
        diamond(0, s * 1.438, 10.601, 0.133, 0.337, 0.088, ICE)
        kit.joint = 0
    finish()


def shrine():
    begin("Titan Gate • eclipse chimes")
    for s in SIDES:
        x = 3.962 * s
        box(x, 0, 5.314, 1.977, 2.14, 10.74, NIGHT, 0.154)
        for j in range(11):
            box(
                x,
                0,
                0.47 + j * 0.97,
                2.061,
                2.202,
                0.929,
                [INDIGO, BLUEBLACK, "443865"][j % 3],
                0.179,
            )
        for z, w, h, c in [
            (0.184, 2.522, 0.494, NIGHT),
            (0.581, 2.396, 0.316, BRASS),
            (0.942, 2.27, 0.416, IRON),
            (1.27, 2.231, 0.201, GOLD),
            (6.78, 2.186, 0.258, BRASS),
            (7.165, 2.277, 0.581, NIGHT),
            (7.563, 2.437, 0.237, GOLD),
            (10.649, 2.472, 0.427, BRASS),
        ]:
            box(x, 0, z, w, w * 0.96, h, c, 0.143)
        fin(
            [
                (s * 2.949, 8.304),
                (s * 3.358, 10.628),
                (s * 0.421, 10.628),
                (s * 1.761, 9.672),
            ],
            0,
            1.952,
            NIGHT,
        )
        for side in SIDES:
            tube(
                (s * 2.962, side * 1.003, 8.397),
                (s * 1.399, side * 1.003, 9.854),
                0.164,
                BRASS,
                n=6,
            )
            for t in SIDES:
                box(x + 0.778 * t, side * 1.121, 4.009, 0.087, 0.109, 5.338, BRASS)
            box(x, side * 1.19, 6.304, 1.539, 0.164, 0.183, GOLD)
            kit.joint = 1
            for k, c in enumerate([GOLD, ROSE, "9C2F60"]):
                w = 0.629 - 0.117 * k
                z = 2.309 + 0.173 * k
                fin(
                    [
                        (x - w, 6.29),
                        (x + w, 6.29),
                        (x + w * 0.861, z + 0.584),
                        (x, z),
                        (x - w * 0.861, z + 0.584),
                    ],
                    side * (1.207 + 0.053 * k),
                    0.064,
                    c,
                )
            diamond(x, side * 1.363, 4.09, 0.386, 1.16, 0.085, GOLD)
            diamond(x, side * 1.422, 4.09, 0.21, 0.76, 0.083, ROSE)
            kit.joint = 0
        # Rods are suspended from a common crown and turn as one group.
        x = s * 5.841
        tube((x, 0, 10.652), (x, 0, 10.007), 0.063, BRASS, n=6)
        kit.joint = 2
        shell(
            (x, 0, 9.42),
            [
                (0, 0.548, 0.548, 0),
                (0.103, 0.531, 0.531, 0),
                (0.392, 0.314, 0.314, 0),
                (0.64, 0.11, 0.11, 0),
            ],
            GOLD,
            10,
        )
        for i in range(6):
            a = i * pi / 3
            u, v = x + 0.369 * cos(a), 0.369 * sin(a)
            z = 7.87 + 0.39 * cos(a)
            tube((u, v, z), (u, v, 9.499), 0.074, BRASS, n=6)
            tube((u, v, z - 0.067), (u, v, z + 0.105), 0.108, GOLD, n=7)
        tube((x, 0, 9.42), (x, 0, 6.657), 0.033, OX, n=6)
        diamond(x, 0, 6.624, 0.231, 0.451, 0.163, GOLD)
        kit.joint = 0
    for z, w, d, h, c in [
        (10.047, 7.653, 2.073, 0.914, NIGHT),
        (9.754, 4.222, 2.15, 0.193, BRASS),
        (10.681, 11.051, 2.372, 0.578, INDIGO),
        (11.039, 12.388, 2.668, 0.337, BRASS),
        (11.326, 12.817, 2.86, 0.263, GOLD),
        (11.701, 10.974, 2.296, 0.532, NIGHT),
        (12.206, 9.097, 2.116, 0.501, INDIGO),
        (12.647, 7.235, 2.182, 0.415, NIGHT),
        (12.993, 7.632, 2.379, 0.297, GOLD),
    ]:
        box(0, 0, z, w, d, h, c, 0.13)
    for s in SIDES:
        wheel(0, s * 1.39, 11.722, 1.471, 0.359, NIGHT, 20)
        wheel(0, s * 1.602, 11.722, 1.327, 0.168, BRASS, 20)
        wheel(0, s * 1.739, 11.722, 1.13, 0.173, INK, 20)
        # A two-sided lunar crescent. The horn ends turn away from the pupil.
        band(11.729, 1.244, 0.307, 0.171, GOLD, 16, (pi * 0.764, pi * 2.236), s * 1.866)
        kit.joint = 4
        ball((0, s * 1.811, 11.824), (0.897, 0.427, 0.906), JADE, 12, 6)
        kit.joint = 0
        diamond(0, s * 2.242, 11.828, 0.213, 0.701, 0.142, NIGHT)
        diamond(0, s * 1.921, 10.096, 0.356, 0.529, 0.198, BRASS)
        for u in SIDES:

            def pin(t, u=u, s=s):
                return (u * (1.48 + 3.807 * t), s * 1.338, 10.833 - 0.579 * sin(t * pi))

            pipe([pin(j / 8) for j in range(9)], 0.044, GOLD)
            for i in range(7):
                x, y, z = pin((i + 0.5) / 7)
                fin(
                    [
                        (x - 0.199, z + 0.016),
                        (x + 0.199, z + 0.016),
                        (x + 0.161, z - 0.624),
                        (x, z - 0.516),
                        (x - 0.161, z - 0.624),
                    ],
                    y,
                    0.055,
                    [ROSE, PETAL][i % 2],
                )
    finish()


def bake():
    scene = bpy.data.scenes.new("OVERSLOP • High water")
    scene.display.shading.color_type = "MATERIAL"
    for i, make in enumerate([lotus, weather, hoist, shrine]):
        make()
        _, obj = kit.objects[-1]
        obj.location = (17.0 * i, 0.0, 0.0)
        obj["model_id"] = 141 + i
        scene.collection.objects.link(obj)
    scene.view_layers[0].update()
    bpy.data.libraries.write(str(kit.OUT / "Headgates.blend"), {scene}, compress=True)
    (kit.OUT / "headgates.bin").write_bytes(b"".join(kit.models))


if __name__ == "__main__":
    bake()
