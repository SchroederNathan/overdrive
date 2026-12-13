"""The Cloud Reach fruit traders. -X is the bow, Z -8.52 the mooring axis.

The same clasp spacing works for the three ship sizes. The envelope seam
positions, swivels and pilot flags also appear in ink.wgsl and basin.wgsl.
"""

from math import cos, pi, sin, tau

import frontier as kit
from actors.enamel import X, Y, Z, ball, pipe, ring
from frontier import begin, box, fin, finish, loft, solid, tube, wheel
from mathutils import Vector as V
from wilds import rings

INK, BEAM, WOOD, OAK = "242435", "522836", "964635", "CA723B"
GOLD, LIGHT, IVORY = "F3AB37", "FFDC75", "FFEDBE"
SEA, AQUA, PANE = "14697A", "47D6C2", "85F2EE"
SCARLET = "DC3E25"
SIDES = (-1, 1)


def canopy():
    # A separate bulge between every pair of bands. Move the stitches with
    # the canvas instead of drawing threads over the edges of the silhouette.
    ribs = [
        (-11.4, 0.31),
        (-10, 2.28),
        (-7.5, 3.41),
        (-5, 3.95),
        (-2.5, 4.2),
        (0, 4.27),
        (2.5, 4.19),
        (5, 3.91),
        (7.5, 3.31),
        (10, 2.08),
        (11.46, 0.29),
    ]

    def point(x, r, a):
        return (x, r * cos(a), r * sin(a))

    rows, colors = [], []
    n = 20
    for i, (x, r) in enumerate(ribs):
        if i:
            u, v = ribs[i - 1]
            crimp = 0.228 if i in (1, 10) else 0.158
            rows.append(
                [
                    point((x + u) * 0.5, (r + v) * 0.5 + crimp, tau * j / n)
                    for j in range(n)
                ]
            )
            color = SCARLET if i in (1, 2, 4, 6, 8, 10) else IVORY
            colors.extend([[color] * n] * 2)
        rows.append([point(x, r, tau * j / n) for j in range(n)])
    rings(rows, colors)
    for i, (x, r) in enumerate(ribs):
        if i in (0, 10):
            a = 1 if i == 10 else -1
            tube((x - 0.26 * a, 0, 0), (x + 0.37 * a, 0, 0), 0.68, BEAM, 0.31, 10)
            tube((x + 0.36 * a, 0, 0), (x + 0.5 * a, 0, 0), 0.28, GOLD, n=8)
        else:
            ring((x, 0, 0), X, r - 0.21, r + 0.063, 0.105, BEAM, 20)
            if 2 <= i <= 8:
                for side in SIDES:
                    wheel(x, side * r, 0, 0.235, 0.19, INK, 8)
                    wheel(x, side * (r + 0.096), 0, 0.151, 0.12, GOLD, 7)
    for side in SIDES:
        # Scallops and rope ladders are tensioned between real band fasteners.
        for i in (2, 3, 4, 5, 6, 7):
            a, b = ribs[i : i + 2]
            pipe(
                [
                    (a[0], side * (a[1] + 0.12), 0),
                    ((a[0] + b[0]) * 0.5, side * ((a[1] + b[1]) * 0.5 + 0.107), -0.93),
                    (b[0], side * (b[1] + 0.12), 0),
                ],
                0.04,
                BEAM,
                4,
            )
        for left in (2, 7):
            ladders = []
            for i in [left, left + 1]:
                x, r = ribs[i]
                a = V((x, side * (r + 0.105), 0))
                b = V((x * 0.562, side * 1.42, -5.98))
                mid = V((x * 0.743, side * 3.08, -3.61))
                pipe([a, (x * 0.96, side * (r + 0.17), -1.19), mid, b], 0.067, BEAM, 5)
                ladders.append((mid, b))
                if i in [2, 8]:
                    tube(a, (x * 1.036, 0, -5.37), 0.049, BEAM, n=4)
            for j in range(1, 6):
                a, b = (start.lerp(end, j / 6) for start, end in ladders)
                tube(a, b, 0.043, OAK, n=4)


def keel():
    # Flat central cargo bay with upswept gunwales at both ends.
    stations = [
        (-9.8, 0.126, -3.86, -4.49),
        (-8.46, 0.78, -4.28, -6.56),
        (-6.39, 1.24, -4.88, -7.74),
        (-4.41, 1.51, -5.61, -8.17),
        (-2, 1.57, -5.84, -8.42),
        (2.81, 1.57, -5.84, -8.42),
        (4.52, 1.43, -5.51, -8.11),
        (6.74, 1.19, -5.18, -7.5),
        (8.28, 0.919, -4.96, -6.64),
    ]

    def cross(w, top, low):
        return [
            (k * w, low + (top - low) * a)
            for k, a in [
                (-1.0, 1.0),
                (-1.0, 0.8),
                (-0.92, 0.54),
                (-0.83, 0.44),
                (-0.64, 0.19),
                (-0.39, 0.04),
                (-0.17, 0.0),
                (0.17, 0.0),
                (0.39, 0.04),
                (0.64, 0.19),
                (0.83, 0.44),
                (0.92, 0.54),
                (1.0, 0.8),
                (1.0, 1.0),
            ]
        ]

    loft(
        [[(x, y, z) for y, z in cross(w, h, b)] for x, w, h, b in stations],
        [
            c
            for i in range(len(stations) - 1)
            for c in [
                OAK,
                WOOD,
                GOLD,
                WOOD,
                BEAM,
                WOOD,
                INK,
                WOOD,
                BEAM,
                WOOD,
                GOLD,
                WOOD,
                OAK,
                "753E35",
            ]
        ]
        + [BEAM, WOOD],
    )
    for side in SIDES:
        for dz, r, c in [(0, 0.12, BEAM), (0.45, 0.064, GOLD)]:
            pipe([(x, side * w, h + dz) for x, w, h, _ in stations], r, c)
        for x, w, h, b in stations:
            tube((x, side * w, h), (x, side * w, h + 0.46), 0.061, BEAM, n=4)

        # Twin glazed eye panels, enamel inlaid over the bow.
        def crest(u, v, t=0.05, side=side):
            x = -6.644 + u
            return (x, side * (1.24 + 0.196 * (x + 6.39) + t), -5.831 + v - 0.244 * u)

        for width, height, z, c in [
            (1.804, 0.975, 0.02, INK),
            (1.721, 0.87, 0.06, SEA),
            (1.301, 0.526, 0.109, AQUA),
            (1.12, 0.412, 0.161, IVORY),
        ]:
            a = [
                crest(width * cos(i * tau / 12), height * sin(i * tau / 12), z)
                for i in range(12)
            ]
            solid(a, [tuple(range(12)) if side < 0 else tuple(reversed(range(12)))], c)
        for r, t, c in [(0.451, 0.212, BEAM), (0.346, 0.293, AQUA), (0.19, 0.362, INK)]:
            wheel(*crest(0, 0, t), r, 0.112, c, 10)
        wheel(*crest(-0.048, 0.082, 0.429), 0.074, 0.05, IVORY, 7)
    tube((-8.96, 0, -4.41), (-11.31, 0, -3.38), 0.224, BEAM, 0.124)
    tube((-11.3, 0, -3.38), (-10.03, 0, -1.59), 0.056, BEAM, n=4)
    tube((-11.3, 0, -3.38), (-11.55, 0, -3.26), 0.19, GOLD, n=6)
    # Cargo nets and two ferrules fixed to the roll axis.
    for s in SIDES:
        x = s * 2.2
        box(x, 0, -8.354, 0.418, 0.68, 0.391, BEAM, 0.043)
        ring((x, 0, -8.52), Y, 0.091, 0.205, 0.138, GOLD, 10)
        for i in range(3):
            u = s * (0.52 + i * 2.83)
            z = (-8.94, -8.57, -7.88)[i]
            if i == 2:
                ball((u, 0, z), (0.544, 0.67, 0.71), GOLD, 7, 4)
                for d in [-1, 1]:
                    pipe(
                        [
                            (u + d * 0.46, 0, z + 0.813),
                            (u + d * 0.39, -0.548, z),
                            (u, 0, z - 0.686),
                            (u + d * 0.39, 0.548, z),
                            (u + d * 0.46, 0, z + 0.813),
                        ],
                        0.062,
                        BEAM,
                        4,
                    )
            else:
                box(u, 0, z, 0.893, 1.292, 1.123, "E2AF66", 0.131)
                for dz in (-0.416, 0.416):
                    box(u, 0, z + dz, 0.934, 1.34, 0.115, OAK, 0.122)
                for q in [-0.28, 0.28]:
                    box(u + q, 0, z, 0.094, 1.318, 1.148, BEAM, 0.022)


def pilot_house():
    box(6.34, 0, -4.991, 3.18, 2.046, 0.831, WOOD, 0.164)
    box(6.57, 0, -4.242, 2.64, 1.96, 0.772, INK, 0.142)
    box(6.57, 0, -3.804, 2.92, 2.219, 0.206, SEA, 0.128)
    box(6.57, 0, -3.676, 2.74, 2.143, 0.096, LIGHT, 0.128)
    for side in SIDES:
        for i in (-1, 0, 1):
            box(6.57 + 0.785 * i, side * 0.99, -4.223, 0.585, 0.056, 0.483, PANE)
            wheel(6.57 + 0.738 * i, side * 1.123, -5.021, 0.194, 0.27, BEAM, 8)
            wheel(6.57 + 0.738 * i, side * 1.289, -5.021, 0.129, 0.094, GOLD, 8)
        box(5.219, side * 0.371, -4.23, 0.098, 0.542, 0.493, PANE)
    tube((7.34, 0, -4.1), (9.46, 0, -1.861), 0.102, BEAM, 0.07, 6)
    tube((7.46, 0, -3.71), (8.934, 0, -3.71), 0.082, GOLD, n=6)
    tube((8.923, 0, -7.56), (8.923, 0, -3.72), 0.174, BEAM, n=8)
    for j in range(4):
        k = -7.52 + 0.832 * j
        left = 8.92 + 0.05 * j
        fin(
            [
                (left, k),
                (left + 1.1, k + 0.16),
                (left + 1.33, k + 0.871),
                (left, k + 0.753),
            ],
            0,
            0.28,
            OAK if j % 2 else WOOD,
        )
        tube((8.94, 0, k), (8.94, 0, k + 0.17), 0.241, GOLD, n=6)
    for side in SIDES:
        tube((7.58, 0.88 * side, -6.68), (9.12, 0.43 * side, -6.53), 0.093, GOLD, n=6)

    kit.joint = 4
    for z, c, h in [(-2.426, SCARLET, 0.57), (-2.953, AQUA, 0.372)]:
        start = 9.36 + (z + 2) * 0.93
        up = []
        for i in range(11):
            x = start + 0.408 * i
            dy = sin(i * 0.761) * 0.19
            up.extend(
                [
                    (x - h * 0.934, dy, z - h * (1 - 0.021 * i)),
                    (x, dy, z - 0.073 * i / 10),
                ]
            )
        solid(
            up,
            [(i, i + 2, i + 3, i + 1) for i in range(0, 20, 2)],
            [LIGHT if i == 1 else c for i in range(10)],
        )
    kit.joint = 0


def engines():
    # Each pair of paddle fans has a separate crank and a common bearing.
    for side in SIDES:
        for i in range(3):
            base = V(((i - 1) * 2.11, 0, -6.471))

            def axial(y, base=base, side=side):
                return base + Y * y * side

            for a, b, r, s, c in [
                (1.19, 1.64, 0.68, 0.68, INK),
                (1.64, 1.803, 0.596, 0.62, GOLD),
                (1.8, 2.082, 0.62, 0.385, WOOD),
                (2.079, 2.27, 0.386, 0.361, GOLD),
                (2.26, 2.61, 0.219, 0.124, BEAM),
                (2.576, 2.693, 0.153, 0.061, LIGHT),
            ]:
                tube(axial(a), axial(b), r, c, s, 10)
            kit.joint = i + 1
            for j in range(4):
                a = pi * 0.5 * j + i * 0.35
                r = X * cos(a) + Z * sin(a)
                t = X * sin(a) - Z * cos(a)
                loft(
                    [
                        [
                            axial(2.413) + r * u + t * v + Y * d
                            for u, v in [
                                (0.05, -0.044),
                                (0.43, -0.194),
                                (0.754, -0.125),
                                (0.812, 0.031),
                                (0.41, 0.043),
                            ]
                        ]
                        for d in [-0.036, 0.036]
                    ],
                    GOLD if j % 2 else IVORY,
                )
            kit.joint = 0


def build():
    begin("04   Windfish • the fruit run")
    canopy()
    keel()
    pilot_house()
    engines()
    finish()
