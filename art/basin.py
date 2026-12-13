"""The pressure network. Run with Blender 5.2 in a clean scene via Blender MCP.

Local +Z is up, the customer side is -Y. Every model has its own origin at
its mounting point. Joint 1 lives in that model's animated coordinate frame.
"""

import sys
from math import cos, pi, sin, tau
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import itertools

import bpy
import frontier as kit
from frontier import begin, box, finish, loft, solid, tube, wheel

IRON, INK, RIM, SILVER = "35435A", "172035", "6A7D8A", "C4C7BA"
RUST, OX, BRASS, GOLD = "AD512D", "69313A", "E79535", "FFCE5A"
TURQ, BLUE, SEA, ICE = "23BBB9", "186389", "144557", "72FFFF"
PEARL, RED, ROSE, ORANGE = "FFF0C7", "DD3926", "D42153", "FF7925"
BEAM, CEDAR, OAK = "472336", "905134", "C9814D"
NIGHT, JADE, INDIGO, ORCHID = "23203E", "39FFDF", "544675", "BD6BEF"


def path(points, width, color, n=5):
    for a, b in itertools.pairwise(points):
        tube(a, b, width, color, n=n)


def arc_band(x, y, z, r, width, thickness, color, n=20, tilt=0.0, gap=0.0):
    # Flat annular steps give the wheel a cut-out silhouette. Shared faces
    # let the ink shader follow the entire rim without outlining every spoke.
    def vertex(a, radius, back):
        dx, dz = radius * cos(a), radius * sin(a)
        return (
            x + dx,
            y + back * cos(tilt) - dz * sin(tilt),
            z + back * sin(tilt) + dz * cos(tilt),
        )

    def section(a):
        b = thickness / 2
        return [
            vertex(a, radius, depth)
            for radius, depth in [(r, -b), (r, b), (r - width, b), (r - width, -b)]
        ]

    if gap:
        for k in range(n):
            loft([section(tau * (k + f) / n) for f in (0.0, 1.0 - gap)], color)
    else:
        pts = [p for k in range(n) for p in section(tau * k / n)]
        faces = []
        for i in range(n):
            for j in range(4):
                a, b = 4 * i + j, 4 * i + (j + 1) % 4
                faces.append((a, b, (b + 4) % (4 * n), (a + 4) % (4 * n)))
        solid(pts, faces, color)


def vessel(x, y, z, r, h, color, neck=0.45, sides=9):
    loft(
        [
            [
                (
                    x + r * k * cos(tau * j / sides),
                    y + r * k * sin(tau * j / sides),
                    z + h * t,
                )
                for j in range(sides)
            ]
            for k, t in (
                (0.62, 0.0),
                (0.98, 0.19),
                (1.0, 0.66),
                (neck, 0.88),
                (neck, 1.0),
            )
        ],
        color,
    )
    tube(
        (x, y, z + h * 0.91), (x, y, z + h * 1.025), r * (neck + 0.095), BRASS, n=sides
    )


def rimmed_box(x, y, z, w, d, h, color):
    box(x, y, z + h * 0.5, w, d, h, color, 0.03)
    for t in (0.12, 0.88):
        box(x, y, z + h * t, w + 0.054, d + 0.054, h * 0.16, BEAM)


def banner(x, y, top, w, h, color, symbol):
    # Double fork in the hem and the King's diamond eye.
    pts = [
        (-0.5, 0),
        (-0.46, -0.87),
        (-0.17, -0.76),
        (0, -1),
        (0.17, -0.78),
        (0.45, -0.9),
        (0.5, 0),
    ]
    for j, (scale, c) in enumerate(((1.0, GOLD), (0.92, color))):
        solid(
            [(x + u * w * scale, y - j * 0.017, top + v * h * scale) for u, v in pts],
            [tuple(range(len(pts)))],
            c,
        )
    for k, c in enumerate((symbol, color, symbol)):
        dx = (0.37, 0.25, 0.10)[k] * w
        dz = (0.29, 0.17, 0.115)[k] * w
        solid(
            [
                (x + u, y - 0.036 - k * 0.009, top - 0.38 * h + v)
                for u, v in [(dx, 0), (0, dz), (-dx, 0), (0, -dz)]
            ],
            [(0, 1, 2, 3)],
            c,
        )


def waterworks():
    begin("01   Tide mill • ten copper scoops")
    # The outboard bearings sit on separate ashlar shoes above the pool.
    for s in (-1, 1):
        for j in range(4):
            box(
                0,
                s * 1.16,
                j * 0.96 + 0.36,
                2.52 - j * 0.41,
                0.64,
                0.97,
                ("A85F42", "CE9160", "E4B87E", "F2D29A")[j],
                0.12,
            )
        box(0, s * 1.16, 3.93, 1.6, 0.88, 0.29, SEA, 0.1)
        wheel(0, s * 1.18, 4.12, 0.69, 0.94, BRASS, 12)
        wheel(0, s * 1.63, 4.12, 0.51, 0.13, INK, 12)
        wheel(0, s * 1.74, 4.12, 0.354, 0.18, TURQ, 10)
    kit.joint = 1
    wheel(0, 0, 4.12, 0.4, 3.65, BLUE, 12)
    for yy in (-0.68, 0.68):
        arc_band(0, yy, 4.12, 3.82, 0.42, 0.24, CEDAR, 30)
        arc_band(0, yy * 1.202, 4.12, 3.76, 0.097, 0.065, BRASS, 30)
        arc_band(0, yy * 1.202, 4.12, 3.49, 0.081, 0.066, IRON, 30)
    for j in range(10):
        a = j * tau / 10

        def spoke(r, u, dy, a=a):
            return r * cos(a) - u * sin(a), dy, 4.12 + r * sin(a) + u * cos(a)

        tube(spoke(0.19, 0, 0), spoke(3.68, 0, 0), 0.24, SEA, 0.14, 5)
        for t in (-1, 1):
            tube(
                spoke(3.54, -0.18, t * 0.85),
                spoke(3.54, -0.18, t * 0.91),
                0.106,
                GOLD,
                n=6,
            )
        for r, u, v, w, c in [
            (3.68, -0.49, 3.73, 0.44, OAK),
            (3.68, -0.49, 4.12, -0.34, RUST),
            (4.12, -0.34, 4.13, -0.22, GOLD),
        ]:
            solid(
                [
                    spoke(r, u, -0.75),
                    spoke(v, w, -0.75),
                    spoke(v, w, 0.75),
                    spoke(r, u, 0.75),
                ],
                [(0, 1, 2, 3)],
                c,
            )
    finish()

    begin("02   Canal Exchange • the fruit punt")
    for j in range(7):
        box(
            0,
            j * 0.33 - 0.99,
            0.12,
            4.06 - 0.032 * (j % 3),
            0.32,
            0.23,
            [OAK, CEDAR, OAK][j % 3],
            0.04,
        )
    for s in (-1, 1):
        for t in (-1, 1):
            x, y = s * 1.54, t * 0.72
            box(x, y, 1.28, 0.115, 0.13, 2.32, BEAM)
            for z in (0.27, 2.22):
                box(x, y, z, 0.172, 0.18, 0.125, BRASS)
        box(0, s * 1.09, 0.19, 4.19, 0.16, 0.24, SEA)
        box(0, s * 0.71, 2.34, 3.64, 0.12, 0.12, CEDAR)
    # Stitched awning hangs lower on the customer side, with a rolled hem.
    for i in range(10):
        x = -1.82 + i * 0.364
        c = [TURQ, ORANGE, PEARL, TURQ, ORANGE][i % 5]
        solid(
            [
                (u, y, z)
                for y, z in [(1.0, 2.45), (0.47, 2.78), (-0.29, 2.54), (-1.18, 2.37)]
                for u in [x, x + 0.364]
            ],
            [(0, 1, 3, 2), (2, 3, 5, 4), (4, 5, 7, 6)],
            c,
        )
        solid(
            [
                (x + dx, -1.18, z)
                for dx, z in [
                    (0, 2.37),
                    (0.364, 2.37),
                    (0.354, 2.15),
                    (0.182, 2.063),
                    (0.02, 2.15),
                ]
            ],
            [(0, 1, 2, 3, 4)],
            c,
        )
        box(
            x * 0.76 + 0.14,
            -0.58,
            0.682,
            0.261,
            0.35,
            0.82,
            (TURQ, BLUE, CEDAR, OAK)[i % 4],
        )
    box(0, -0.57, 1.11, 3.13, 0.52, 0.128, BEAM, 0.034)
    for i in range(3):
        vessel(
            i * 0.294 - 0.097,
            -0.54,
            1.17,
            0.136,
            0.35 + 0.11 * (i % 2),
            [RUST, ICE, SEA][i],
        )
    for i in range(2):
        rimmed_box(0.914, -0.82, 0.255 + i * 0.46, 0.73, 0.62, 0.43, OAK)
    for i in range(5):
        tube(
            (0.71 + 0.105 * i, -0.78, 1.15),
            (0.71 + 0.105 * i, -0.78, 1.36 - 0.055 * (i % 2)),
            0.105,
            RED if i % 2 else ORANGE,
            0.064,
            6,
        )
    box(-1.54, -0.81, 2.12, 1.02, 0.126, 0.12, BEAM)
    tube((-1.876, -0.81, 2.11), (-1.876, -0.81, 1.69), 0.033, BRASS, n=5)
    wheel(-1.876, -0.81, 1.55, 0.35, 0.125, BRASS, 12)
    wheel(-1.876, -0.89, 1.55, 0.285, 0.072, BLUE, 12)
    solid(
        [
            (-1.876 + x, -0.936, 1.55 + z)
            for x, z in [
                (0, 0.244),
                (-0.15, -0.045),
                (-0.105, -0.146),
                (0, -0.178),
                (0.105, -0.146),
                (0.15, -0.045),
            ]
        ],
        [(0, 1, 2, 3, 4, 5)],
        ICE,
    )
    finish()

    begin("03   Wellhead • valve reel and manometer")
    box(0, 0, 0.095, 1.34, 0.77, 0.3, IRON, 0.13)
    path(
        [(-0.42, 0, 0), (-0.42, 0, 1.54), (0.12, 0, 1.54), (0.12, 0, 1.25)],
        0.109,
        TURQ,
        8,
    )
    for z in (0.35, 0.94, 1.46):
        tube((-0.42, 0, z), (-0.42, 0, z + 0.1), 0.164, BRASS, n=8)
    wheel(-0.42, -0.1, 1.24, 0.23, 0.13, BRASS)
    wheel(-0.42, -0.18, 1.24, 0.188, 0.04, PEARL)
    tube((-0.42, -0.21, 1.24), (-0.32, -0.21, 1.32), 0.019, INK, n=4)
    for y in (-0.16, -0.07, 0.02, 0.11):
        arc_band(0.28, y, 0.57, 0.362, 0.1, 0.078, ORANGE, 12)
    tube((0.28, -0.38, 0.57), (0.28, 0.34, 0.57), 0.089, IRON)
    arc_band(-0.42, -0.27, 0.79, 0.27, 0.05, 0.064, RED, 10)
    for x in (-0.22, 0.22):
        tube((-0.42 + x, -0.27, 0.79), (-0.42, -0.27, 0.79), 0.033, RED, n=4)
    vessel(0.53, -0.13, 0.22, 0.16, 0.42, SEA)
    finish()


def airfield():
    begin("04   Cloud courier • striped envelope")
    rings = [
        (-11, 0.53),
        (-10, 2.24),
        (-8.24, 3.4),
        (-5.0, 4.05),
        (-1.0, 4.32),
        (3.0, 4.05),
        (6.0, 3.4),
        (8.6, 2.2),
        (10.3, 1.18),
        (11, 0.42),
    ]

    def point(x, r, k):
        a = tau * k / 16
        return (x, r * sin(a), r * cos(a))

    # Separate ivory gores. The dark narrow strips are sewn cordage.
    for k in range(16):
        color = [PEARL, RED, "FFE3A3", "E45329"][k % 4]
        a = [point(x, r, t) for x, r in rings for t in [k, k + 1]]
        solid(a, [(i + 2, i + 3, i + 1, i) for i in range(0, len(a) - 2, 2)], color)
    for i in (1, 3, 5, 7):
        x, r = rings[i]
        tube((x - 0.089, 0, 0), (x + 0.089, 0, 0), r + 0.067, BEAM, n=16)
        for s in (-1, 1):
            box(x, s * r, 0, 0.39, 0.21, 0.54, BRASS, 0.046)
            path(
                [
                    (x, s * (r + 0.125), 0),
                    (x * 0.67, s * 2.89, -4.0),
                    (x * 0.39, s * 0.98, -6.46),
                ],
                0.055,
                BEAM,
            )
    for end in (-1, 1):
        tube((end * 10.8, 0, 0), (end * 11.53, 0, 0), 0.79, BRASS, 0.13, 12)
    # Canvas tail fins and horizontal stabilizers.
    for k in range(4):
        a = k * pi / 2

        def fin(x, r, d, a=a):
            return x, r * sin(a) + d * cos(a), r * cos(a) - d * sin(a)

        profile = [(6.0, 1.7), (9.7, 4.18), (11.25, 4.08), (10.55, 0.6)]
        loft([[fin(x, r, d) for x, r in profile] for d in (-0.12, 0.12)], RED)
        tube(fin(9.72, 4.18, 0), fin(11.25, 4.08, 0), 0.16, PEARL, n=5)

    def outline(w, d, z):
        return [(w * cos(i * tau / 10), d * sin(i * tau / 10), z) for i in range(10)]

    loft(
        [
            outline(2.75, 0.73, -7.26),
            outline(4.35, 1.29, -6.62),
            outline(4.36, 1.33, -5.75),
        ],
        CEDAR,
    )
    loft([outline(4.45, 1.42, -6.01), outline(4.45, 1.43, -5.74)], GOLD)
    box(0.35, 0, -5.39, 3.3, 1.93, 0.95, SEA, 0.21)
    box(0.35, 0, -4.83, 3.62, 2.11, 0.21, RED, 0.08)
    for s in (-1, 1):
        for j in range(-1, 2):
            box(0.35 + j, s * 0.977, -5.33, 0.73, 0.056, 0.44, ICE)
            wheel(j * 1.61, s * 1.267, -6.32, 0.278, 0.14, IRON)
            wheel(j * 1.61, s * 1.36, -6.32, 0.172, 0.085, ICE)
    tube((3.38, 0, -6.34), (5.26, 0, -6.34), 0.49, IRON, 0.32)
    kit.joint = 1
    for i in range(3):
        tube(
            (5.11, 0, -6.34),
            (5.11, 1.63 * sin(tau * i / 3), 1.63 * cos(tau * i / 3) - 6.34),
            0.068,
            BRASS,
            0.201,
            6,
        )
    finish()

    begin("05   Mooring beacon • semaphore")
    tube((0, 0, -0.27), (0, 0, 7.6), 0.76, BLUE, 0.29, 8)
    for z, rad, c in [
        (1, 0.83, RED),
        (4.0, 0.58, TURQ),
        (6.1, 0.51, RED),
        (7.35, 0.55, BRASS),
    ]:
        tube((0, 0, z - 0.34), (0, 0, z + 0.15), rad, c, n=8)
    for j in range(4):
        a = tau * j / 4
        tube((1.36 * cos(a), 1.36 * sin(a), 0), (0, 0, 2.48), 0.17, IRON, n=5)
    tube((0, 0, 7.6), (0, 0, 8.62), 0.36, ICE)
    tube((0, 0, 8.62), (0, 0, 9.42), 0.62, BRASS, 0.04)
    box(0.77, 0, 6.92, 1.8, 0.11, 0.11, BEAM)
    kit.joint = 1
    for i in range(5):
        tube(
            (1.36 + 0.56 * i, 0, 6.86 - i * 0.144),
            (1.92 + 0.56 * i, 0, 6.716 - i * 0.144),
            0.39 - 0.043 * i,
            RED if i % 2 == 0 else PEARL,
            0.347 - 0.043 * i,
        )
    finish()

    begin("06   High pass • storm tent and luggage")
    for sign in (-1, 1):
        solid(
            [
                (sign * x, y, z)
                for x, z in [(0, 2.69), (0.74, 2.02), (1.81, 0.29)]
                for y in (-1.3, 1.35)
            ],
            [(0, 1, 3, 2), (2, 3, 5, 4)],
            "E4B674" if sign == 1 else PEARL,
        )
        for end in (-1, 1):
            tube(
                (sign * 1.86, end * 1.31, 0.04),
                (sign * 0.66, end * 1.31, 2.26),
                0.048,
                BEAM,
            )
            tube(
                (sign * 0.66, end * 1.31, 2.26),
                (0, end * 1.31, 2.62),
                0.047,
                BEAM,
                n=5,
            )
            box(sign * 1.84, end * 1.31, 0.07, 0.19, 0.19, 0.14, BRASS, 0.04)
        solid(
            [
                (sign * x, -1.31, z)
                for x, z in [(0, 2.67), (1.74, 0.27), (0.72, 0.24), (0.21, 1.93)]
            ],
            [(0, 1, 2, 3)],
            TURQ,
        )
        box(sign * 1.21, 0, 0.376, 0.54, 1.2, 0.75, CEDAR)
    solid([(0, 1.33, 2.62), (-1.73, 1.33, 0.14), (1.73, 1.33, 0.14)], [(0, 1, 2)], OX)
    tube((0, -1.57, 2.6), (0, 1.6, 2.6), 0.08, BEAM)
    # The bedroll is buckled crosswise to two cases, behind the door flaps.
    # Keep the straps in contact with the cases at both ends of the roll.
    for s in (-1, 1):
        x = 0.352 * s
        rimmed_box(x, -0.68, 0, 0.626, 0.68, 0.48, RUST)
        box(x, -1.039, 0.26, 0.095, 0.039, 0.46, BEAM)
        box(x, -1.069, 0.318, 0.146, 0.039, 0.115, BRASS)
        box(x, -1.092, 0.318, 0.075, 0.018, 0.052, BEAM)
        tube((x - 0.05, -0.68, 0.71), (x + 0.05, -0.68, 0.71), 0.253, BEAM, n=10)
        for y in (-0.92, -0.44):
            box(x, y, 0.584, 0.098, 0.03, 0.267, BEAM)
        tube((s * 0.62, -0.68, 0.71), (s * 0.655, -0.68, 0.71), 0.177, PEARL)
    tube((-0.63, -0.68, 0.71), (0.63, -0.68, 0.71), 0.238, ORANGE, n=10)
    finish()


def quarry():
    begin("07   Rasp • bucket excavator")
    for s in (-1, 1):
        box(s * 0.48, 0, 0.46, 6.2, 5.42, 1.01, IRON, 0.17)
        for dx in (-1, 1):
            tube((dx * 3.32, s * 2.04, 0.16), (0, s * 2.04, 9.36), 0.46, OX, 0.29, 6)
            tube(
                (dx * 2.34, s * 2.04, 3.25),
                (-dx * 0.88, s * 2.04, 6.8),
                0.11,
                BRASS,
                n=5,
            )
        wheel(0, s * 2.1, 9.41, 1.51, 0.77, RUST, 12)
        wheel(0, s * 2.5, 9.41, 0.91, 0.37, BRASS, 12)
        wheel(0, s * 2.72, 9.41, 0.64, 0.16, IRON, 10)
    kit.joint = 1
    wheel(0, 0, 9.41, 1.86, 3.38, OX, 12)
    for y in (-1.26, 1.26):
        arc_band(0, y, 9.41, 7.45, 1.52, 0.41, RUST, 24)
        arc_band(0, y * 1.19, 9.41, 7.13, 0.19, 0.14, BRASS, 24)
        arc_band(0, y * 1.19, 9.41, 6.24, 0.23, 0.14, IRON, 24)
    for i in range(12):
        a = i * tau / 12

        def at(r, t, y, a=a):
            return r * cos(a) - t * sin(a), y, 9.41 + r * sin(a) + t * cos(a)

        if i % 2 == 0:
            tube(at(0.17, 0, 0), at(6.67, 0, 0), 0.81, OX, 0.66, 6)
            for s in (-1, 1):
                tube(at(0.97, 0, s * 0.79), at(6.41, 0, s * 1.28), 0.4, RUST, 0.51, 5)
        loft(
            [
                [
                    at(r, t, y)
                    for r, t in [(7.0, -1.4), (8.09, -1.02), (8.96, 0.88), (7.1, 0.59)]
                ]
                for y in [-1.32, 1.32]
            ],
            BRASS,
        )
        for q in (-1.0, 0.0, 1.0):
            tube(at(8.83, 0.73, q), at(9.14, 1.29, q), 0.18, IRON, 0.04, 5)
        for s in (-1, 1):
            tube(at(6.66, 0, s * 1.44), at(6.66, 0, s * 1.63), 0.146, SILVER, n=5)
    finish()

    begin("08   Steam battery • pressure cylinders")
    for i in (-1, 1):
        x = i * 0.68
        vessel(x, 0, 0.32, 0.6, 2.81, BRASS, 0.27, 10)
        for z in (0.19, 1.0, 2.45):
            tube((x, 0, z), (x, 0, z + 0.128), 0.617, INK, n=10)
        path([(x, 0, 3.11), (x, 0, 3.43), (0, 0, 3.43)], 0.086, IRON, 6)
        wheel(x, -0.57, 1.7, 0.28, 0.16, IRON)
        wheel(x, -0.68, 1.7, 0.197, 0.12, PEARL)
        tube((x, -0.755, 1.7), (x + 0.096 * i, -0.755, 1.82), 0.022, INK, n=4)
        path([(x, -0.5, 1.29), (x, -0.834, 1.29), (x, -0.834, 0.24)], 0.075, OX)
        arc_band(x, -0.94, 1.08, 0.233, 0.064, 0.1, RED, 10)
    box(0, 0, 0.132, 2.83, 1.52, 0.26, IRON, 0.05)
    finish()

    begin("09   Cableway • steel trestle")
    for a in (-1, 1):
        for b in (-1, 1):
            tube(
                (a * 1.5, b * 1.24, -0.17),
                (a * 0.54, b * 0.57, 10.37),
                0.146,
                OX,
                0.093,
                5,
            )
            for j in range(4):
                x0 = 1.5 - 0.24 * j
                y0 = 1.24 - 0.166 * j
                tube(
                    (a * x0, b * y0, 2.56 * j),
                    (-a * (x0 - 0.24), b * (y0 - 0.166), 2.56 * (j + 1)),
                    0.073,
                    RIM,
                    n=4,
                )
        box(0, 0, 4.66 + a * 2.69, 3.1 - a * 0.56, 2.38 - a * 0.4, 0.23, RUST)
        wheel(a * 0.67, 0, 10.58, 0.48, 1.33, IRON, 8)
        wheel(a * 0.67, -0.71, 10.58, 0.26, 0.14, BRASS, 8)
    box(0, 0, 10.14, 3.42, 1.82, 0.48, RUST, 0.08)
    box(0, -0.97, 9.98, 2.68, 0.071, 0.137, ICE)
    finish()

    begin("10   Aerial ore hopper")
    for x in (-1.28, 1.28):
        wheel(x, 0, 0, 0.33, 0.24, INK)
        tube((x, 0, 0), (x, 0, -1.55), 0.081, IRON, n=5)
    for z in (-0.28, -1.72):
        box(0, 0, z, 3.1, 0.19, 0.13, RIM)
    loft(
        [
            [(-w, -d, z), (w, -d, z), (w, d, z), (-w, d, z)]
            for w, d, z in [(0.94, 0.67, -3.47), (1.51, 0.9, -2.18), (1.57, 0.9, -1.58)]
        ],
        RUST,
    )
    box(0, 0, -1.68, 3.29, 1.94, 0.19, BRASS)
    for j in range(5):
        tube(
            (0.54 * (j - 2), 0, -1.57),
            (0.54 * (j - 2), 0.04, -1.06 - 0.24 * (j % 2)),
            0.54,
            IRON,
            0.19,
            5,
        )
    finish()


def votive(x, y, z, k):
    for h, r, c in [
        (0.0, 0.26, NIGHT),
        (0.12, 0.23, BRASS),
        (0.22, 0.18, JADE),
        (0.68, 0.25, GOLD),
    ]:
        tube(
            (x, y, z + h * k),
            (x, y, z + (h + (0.45 if c == JADE else 0.11)) * k),
            r * k,
            c,
            n=6,
        )
    tube((x, y, z + 0.79 * k), (x, y, z + 1.14 * k), 0.22 * k, ORCHID, 0.007, 6)


def temple():
    begin("11   Threshold of the Crown")
    for s in (-1, 1):
        x = 3.18 * s
        box(x, 0, 3.1, 0.79, 1.0, 6.2, INDIGO, 0.13)
        for h, w, c in [
            (0.42, 1.44, NIGHT),
            (0.88, 1.37, BRASS),
            (1.1, 1.15, INDIGO),
            (4.7, 1.03, BRASS),
            (5.04, 1.24, NIGHT),
            (5.39, 1.43, GOLD),
        ]:
            box(x, 0, h, w, w, 0.21 if h > 0.8 else 0.93, c, 0.12)
        for face in (-1, 1):
            box(x, 0.506 * face, 2.91, 0.083, 0.04, 2.8, BRASS)
            box(x, 0.536 * face, 3.01, 0.037, 0.04, 2.14, ICE)
        x = 2.29 * s
        tube((x, 0, 4.6), (x, 0, 5.6), 0.048, BRASS, n=5)
        votive(x, 0, 3.53, 1.1)
        for z, r, c in [(5.4, 0.37, NIGHT), (5.78, 0.18, GOLD), (5.95, 0.21, INDIGO)]:
            tube((0, 0, z + 2.18), (s * 3.15, 0, z), r, c, n=6)
        banner(4.24 * s, 0, 5.24, 1.04, 3.66, ROSE, GOLD)
    box(0, 0, 5.73, 10.0, 1.46, 0.76, NIGHT, 0.18)
    box(0, 0, 5.58, 10.21, 1.51, 0.114, BRASS)
    wheel(0, 0, 5.84, 0.89, 1.68, BRASS, 12)
    wheel(0, 0, 5.84, 0.71, 1.71, NIGHT, 12)
    wheel(0, 0, 5.84, 0.47, 1.89, JADE, 12)
    finish()

    begin("12   The broken orrery")
    for h, r, c in [
        (0.19, 4.0, NIGHT),
        (0.38, 3.84, INDIGO),
        (0.52, 3.45, BRASS),
        (0.58, 3.32, NIGHT),
    ]:
        tube((0, 0, h - 0.19), (0, 0, h), r, c, n=18)
    for j in range(3):
        arc_band(0, 0, 0.6, 2.87 - 0.57 * j, 0.095, 0.046, ORCHID, 18, pi / 2)
    for k in range(4):
        a = k * tau / 4 + pi / 4
        votive(3.54 * cos(a), 3.54 * sin(a), 0.38, 1.4)
    kit.joint = 1
    for k, tilt in enumerate((0.51, 1.48, 2.24)):
        r = 3.15 - 0.39 * k
        arc_band(0, 0, 4.12, r, 0.149, 0.16, GOLD, 24, tilt)
        a = k * 2.3
        wheel(
            r * cos(a),
            -r * sin(a) * sin(tilt),
            4.12 + r * sin(a) * cos(tilt),
            0.346,
            0.39,
            ICE,
        )
    wheel(0, 0, 4.12, 0.92, 0.83, JADE, 12)
    arc_band(0, 0, 4.12, 1.19, 0.13, 0.13, BRASS)
    kit.joint = 2
    arc_band(0, 0, 8.91, 5.25, 1.1, 1.07, INDIGO, 14, pi / 2, 0.12)
    arc_band(0, 0, 8.96, 5.29, 0.098, 0.14, GOLD, 14, pi / 2, 0.12)
    for j in range(7):
        a = tau * j / 7
        tube(
            (4.66 * cos(a), 4.66 * sin(a), 8.03),
            (4.66 * cos(a), 4.66 * sin(a), 9.96),
            0.378,
            NIGHT,
            0.033,
            5,
        )
    finish()

    begin("13   Reliquary • votive offering")
    box(0, 0, 0.1, 2.37, 1.81, 0.36, NIGHT, 0.19)
    for s in (-1, 1):
        box(0.89 * s, 0.33, 1.57, 0.19, 0.2, 2.78, BRASS, 0.05)
        banner(0.79 * s, 0.28, 2.76, 0.86, 1.39, ROSE, GOLD)
        votive(s * 0.82, -0.52, 0.3, 1.08)
    box(0, 0.31, 2.89, 2.51, 0.31, 0.19, NIGHT)
    box(0, 0.31, 2.77, 2.73, 0.35, 0.063, BRASS)
    for h, w, c in [(0.56, 1.11, INDIGO), (0.8, 1.4, BRASS), (1, 1.23, NIGHT)]:
        box(0, 0, h, w, 1.05, 0.36, c, 0.06)
    for j in range(5):
        x = 0.214 * (j - 2)
        z = 1.42 + 0.17 * ((j * 5) % 3)
        tube((x, -0.34, 1.15), (x, -0.34, z), 0.094, PEARL, n=6)
        tube((x, -0.34, z), (x, -0.34, z + 0.19), 0.063, ICE, 0.006, 5)
    wheel(0, 0.19, 2.4, 0.37, 0.31, BRASS)
    wheel(0, -0.01, 2.4, 0.18, 0.11, ICE)
    finish()

    begin("14   Night glass")
    for j in range(8):
        a = tau * j / 8
        h = (1.39, 0.75, 2.91, 1.56, 0.81, 1.85, 1.0, 0.68)[j]
        x, y = cos(a), sin(a)
        r = 0.18 + 0.114 * h
        loft(
            [
                [
                    (
                        x * k + cos(u * tau / 5) * r * s,
                        y * k + sin(u * tau / 5) * r * s,
                        z,
                    )
                    for u in range(5)
                ]
                for k, s, z in [
                    (0.21, 0.88, -0.21),
                    (0.43 + 0.15 * h, 1.0, h * 0.76),
                    (0.54 + 0.24 * h, 0.026, h),
                ]
            ],
            (ORCHID, "785CD0", "E085FF", BLUE)[j % 4],
        )
        tube(
            (x * 0.42, y * 0.42, -0.08),
            (x * 0.96, y * 0.96, 0.31),
            0.46,
            NIGHT,
            0.16,
            5,
        )
    finish()


def housing():
    begin("15   Switchback row • sun shutters")
    # Flat back at y=0. The rail and awning project out over the lane.
    for j in range(9):
        x = (j - 4) * 0.486
        box(x, -0.074, 1.46, 0.475, 0.143, 2.94, [RUST, "BB6237", CEDAR][j % 3])
        c = [ORANGE, PEARL, TURQ][j % 3]
        solid(
            [
                (x + dx, y, z)
                for dx, y, z in [
                    (-0.246, -0.12, 2.74),
                    (0.246, -0.12, 2.74),
                    (0.246, -1.09, 2.25),
                    (-0.246, -1.09, 2.25),
                    (0.246, -1.09, 2.07),
                    (-0.246, -1.09, 2.07),
                ]
            ],
            [(0, 1, 2, 3), (3, 2, 4, 5)],
            c,
        )
    for s in (-1, 1):
        x = 0.96 * s
        box(x, -0.19, 1.44, 1.56, 0.13, 1.36, BLUE)
        box(x, -0.267, 1.51, 1.29, 0.058, 0.86, SEA)
        for i in range(3):
            box(x - 0.44 + 0.44 * i, -0.305, 1.53, 0.36, 0.034, 0.72, "81C7C1")
        box(x, -0.39, 1.04, 1.65, 0.28, 0.146, OAK)
        tube((2.1 * s, -0.19, 0.89), (2.1 * s, -1.12, 2.29), 0.066, BEAM, n=5)
    box(0, -0.36, 0.35, 4.69, 0.95, 0.24, BEAM)
    box(0, -0.12, 2.94, 4.58, 0.49, 0.15, IRON)
    finish()

    begin("16   Pressure duct • repaired louvers")
    for j in range(2):
        x = -0.56 + j * 1.14
        box(x, -0.16, 0.79, 1.07, 0.37, 1.43, (BLUE, BRASS)[j], 0.065)
        box(x, -0.368, 0.84, 0.864, 0.09, 1.02, INK, 0.034)
        for k in range(5):
            box(
                x,
                -0.45,
                0.456 + 0.19 * k,
                0.788,
                0.148,
                0.081,
                RIM if j == 0 else ORANGE,
            )
        for s in (-1, 1):
            wheel(x + s * 0.382, -0.35, 0.199, 0.064, 0.08, SILVER, 6)
        path(
            [
                (x, -0.184, 1.34),
                (x, -0.184, 1.71),
                (x + 0.32, -0.184, 1.71),
                (x + 0.32, 0, 1.71),
            ],
            0.056,
            RIM,
        )
    finish()

    begin("17   Harvest cistern")
    for i in (-1, 1):
        for j in (-1, 1):
            box(i * 1.32, j * 1.32, 2.39, 0.22, 0.22, 4.87, BEAM)
            tube(
                (i * 1.32, j * 1.32, 0.11),
                (-i * 1.32, j * 1.32, 4.48),
                0.087,
                CEDAR,
                n=4,
            )
    box(0, 0, 4.66, 3.56, 3.56, 0.44, IRON)
    tube((0, 0, 4.87), (0, 0, 8.38), 1.79, "648288", n=14)
    for z in (4.99, 5.32, 7.66, 8.31):
        tube((0, 0, z), (0, 0, z + 0.135), 1.862, BEAM, n=14)
    tube((0, 0, 8.44), (0, 0, 9.86), 2.089, RUST, 0.196, 14)
    for s in (-1, 1):
        tube((0.31 * s, -1.881, 0.24), (0.31 * s, -1.881, 8.7), 0.048, GOLD, n=5)
    for j in range(16):
        box(0, -1.886, 0.54 + j * 0.502, 0.72, 0.09, 0.073, BRASS)
    finish()

    begin("18   Fair line • signal pennants")
    for i in range(11):
        t = (i - 5) / 5.56
        z = -1.53 * (1.0 - t * t)
        x = t * 5.46
        solid(
            [
                (x - 0.434, 0, z - 0.122 * t),
                (x + 0.434, 0, z + 0.122 * t),
                (x + 0.09, 0.15, z - 0.968),
            ],
            [(0, 1, 2)],
            (RED, TURQ, PEARL, GOLD, ORANGE)[i % 5],
        )
    path(
        [(x, 0, -1.53 * (1.0 - (x / 5.5) ** 2)) for x in (-5.5, -4, -2, 0, 2, 4, 5.5)],
        0.037,
        BEAM,
        4,
    )
    finish()

    begin("19   Basin ibis")
    tube((0, -0.59, 0), (0, 0.36, 0), 0.092, PEARL, 0.142, 5)
    path([(0, 0.29, 0), (0, 0.59, 0.16), (0, 0.83, 0.11)], 0.047, PEARL)
    tube((0, 0.82, 0.11), (0, 1.07, 0.05), 0.055, ORANGE, 0.006, 5)
    kit.joint = 1
    for s in (-1, 1):
        solid(
            [
                (s * x, y, z)
                for x, y, z in [
                    (0, 0.21, 0.028),
                    (0.71, 0.32, 0.21),
                    (0.89, 0.18, 0.18),
                    (1.39, -0.24, 0.119),
                    (0.73, -0.217, 0.168),
                    (0, -0.22, 0.03),
                ]
            ],
            [(0, 1, 4, 5), (1, 2, 4), (2, 3, 4)],
            PEARL,
        )
        solid(
            [
                (s * x, y, z)
                for x, y, z in [
                    (0.87, 0.16, 0.168),
                    (1.52, -0.29, 0.079),
                    (0.75, -0.33, 0.142),
                ]
            ],
            [(0, 1, 2)],
            INK,
        )
    finish()


def punt():
    """A moored hull for the four floating stalls. The stall deck starts at z=0."""
    begin("31   Canal Exchange • moored river punt")

    # The sheer rises at both ends. Keep a flat bed under the shop,
    # with overlapping planks and a dark rubbing strip at the waterline.
    def strake(lo, hi, w, color):
        def station(x, width, dz):
            return [
                (x, -width, lo + dz),
                (x, width, lo + dz),
                (x, width, hi + dz),
                (x, -width, hi + dz),
            ]

        loft(
            [
                station(x, w * k, z)
                for x, k, z in [
                    (-2.96, 0.73, 0.25),
                    (-2.61, 0.92, 0.084),
                    (-2.05, 1, 0),
                    (2.05, 1, 0),
                    (2.61, 0.92, 0.084),
                    (2.96, 0.73, 0.25),
                ]
            ],
            color,
        )

    strake(-0.647, -0.306, 1.072, OX)
    strake(-0.325, -0.128, 1.157, CEDAR)
    strake(-0.144, 0.022, 1.199, OAK)
    strake(-0.174, -0.132, 1.206, BEAM)
    strake(0.0, 0.113, 1.245, BRASS)
    for s in (-1, 1):
        # Two separate fore and aft thwarts and armour on the upturned ends.
        box(s * 2.325, 0, 0.142, 0.51, 2.12, 0.14, CEDAR, 0.046)
        box(s * 2.745, 0, 0.239, 0.34, 1.93, 0.135, OAK, 0.05)
        box(s * 2.951, 0, 0.291, 0.136, 1.81, 0.16, SEA, 0.044)
        for t in (-1, 1):
            box(s * 2.91, t * 0.793, 0.29, 0.227, 0.275, 0.224, RIM, 0.046)
            tube(
                (s * 2.91, t * 0.793, 0.40),
                (s * 2.91, t * 0.793, 0.438),
                0.071,
                IRON,
                n=6,
            )
            # Lashed uprights, two turns of hemp outside each rail.
            for z in (0.39, 0.455):
                tube(
                    (s * 1.54, t * 0.72, z),
                    (s * 1.54, t * 0.72, z + 0.057),
                    0.149,
                    GOLD,
                    n=8,
                )
            for x in (1.50, 1.592):
                path(
                    [
                        (s * x, t * 0.78, 0.392),
                        (s * x, t * 1.206, 0.299),
                        (s * x, t * 1.272, 0.084),
                        (s * x, t * 1.176, -0.373),
                    ],
                    0.047,
                    "EAB570",
                )
    # One end tied to a submerged pile. Hang a pair of fenders on the other.
    x, y = 2.42, 1.76
    tube((x, y, -1.26), (x, y, 1.27), 0.187, CEDAR, 0.166, 8)
    for z, r, h, c in [
        (-0.12, 0.201, 0.14, SEA),
        (0.49, 0.217, 0.23, OX),
        (0.62, 0.227, 0.092, GOLD),
        (1.13, 0.194, 0.082, BRASS),
        (1.22, 0.20, 0.118, SEA),
        (1.34, 0.113, 0.058, ICE),
    ]:
        tube((x, y, z), (x, y, z + h), r, c, n=8)
    for sign in (-1, 1):
        path(
            [
                (1.54, 0.72, 0.49),
                (1.97, 1.11 + sign * 0.09, 0.351),
                (x + sign * 0.18, y, 0.64),
            ],
            0.035,
            "EAB570",
        )
        u = -2.368 + sign * 0.15
        tube((u, -0.946, 0.234), (u, -1.222, 0.062), 0.033, BEAM, n=5)
        tube(
            (u, -1.222, -0.219),
            (u, -1.222, 0.073),
            0.118,
            ORANGE if sign < 0 else TURQ,
            0.094,
            8,
        )
        tube((u, -1.222, -0.144), (u, -1.222, -0.064), 0.123, PEARL, n=8)
    # Broken crescents of foam. Only these strokes follow the ripples.
    kit.joint = 1
    for j in range(12):
        a = tau * j / 12
        points = [
            ((3.32 + r) * cos(a + b), (1.664 + r) * sin(a + b), -0.219)
            for r, b in [
                (0, 0),
                (0, 0.178),
                (0.092, 0.32),
                (0, 0.445),
                (-0.051, 0.32),
                (-0.053, 0.18),
            ]
        ]
        solid(points, [(0, 1, 2, 3, 4, 5)], "BCF8FA")
    finish()


def bake():
    waterworks()
    airfield()
    quarry()
    temple()
    housing()
    import wilds

    wilds.build()
    punt()
    assert len(kit.models) == 31, (
        "fix: synchronize the Basin model list with src/landscape/districts.rs"
    )
    scene = bpy.data.scenes.new("OVERSLOP • Pressure network")
    scene.display.shading.color_type = "MATERIAL"
    for i, (name, obj) in enumerate(kit.objects):
        scene.collection.objects.link(obj)
        # Mesh origins stay in mounting space. Arrange the editable originals
        # as a contact sheet without rescaling their actual Blender data.
        obj.location = ((i % 5) * 29, (i // 5) * 18, 0)
        obj["model_id"] = 71 + i
    scene.view_layers[0].update()
    bpy.data.libraries.write(str(kit.OUT / "Basin.blend"), {scene}, compress=True)
    (kit.OUT / "basin.bin").write_bytes(b"".join(kit.models))


if __name__ == "__main__":
    bake()
