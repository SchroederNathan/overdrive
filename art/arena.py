"""The Hollow Court and the crafts of the four districts. Front faces south."""

from math import cos, sin, pi, tau
from random import Random


def arena(begin, solid, loft, tube, box, finish):
    ink, iron, flint, slate = "151326", "2C2741", "514965", "716A81"
    bronze, copper, gold, ivory = "854532", "D46B31", "FFB938", "FFE5A1"
    red, glow, ice = "FF391B", "63F8FF", "E7FFFF"
    random = Random(731)

    def face(pts, y, d, col):
        # Extrude a relief in the XZ plane. Both door halves have outward normals.
        if sum(x * v - u * z for (x, z), (u, v) in zip(pts, pts[1:] + pts[:1])) < 0:
            pts = pts[::-1]
        loft([[(x, y + q, z) for x, z in pts] for q in (d / 2, -d / 2)], col)

    def panel(cx, cz, w, h, y, col):
        face([(cx - w, cz), (cx, cz - h), (cx + w, cz), (cx, cz + h)], y, 0.14, col)

    def arc(a, b, r, w, z, y, col, d=0.45):
        pts = [
            (cos(q) * k, sin(q) * k + z)
            for q, k in ((a, r - w), (b, r - w), (b, r + w), (a, r + w))
        ]
        face(pts, y, d, col)

    # 61. The seam hides the broken halves of a solar calendar. Generate
    # the opposing leaf by turning it around Z. Detail both of its faces.
    begin("The Last Seal | right leaf")
    box(8, 0, 15, 16.015, 2.2, 30.1, iron, 0.22)
    for side in (-1, 1):
        for i in range(4):
            x = 1.96 + i * 4
            box(
                x,
                side * 1.15,
                15,
                3.76,
                0.38,
                29.4,
                [flint, iron, flint, iron][i],
                0.09,
            )
            box(x + 1.82, side * 1.37, 15, 0.14, 0.13, 29.7, bronze)
            for z in (1.1, 28.9):
                box(x, side * 1.43, z, 3.8, 0.31, 1.42, bronze, 0.08)
                box(x, side * 1.61, z, 3.1, 0.11, 0.21, gold)
        for z, sign in [(1, 1), (29, -1)]:
            for j in range(3):
                lo = 1.55 + j * 4.1
                face(
                    [
                        (lo, z),
                        (lo + 3.73, z),
                        (lo + 1.18, z + sign * (8 - j)),
                        (lo + 0.34, z + sign * 5),
                    ],
                    side * 1.6,
                    0.6,
                    ink,
                )
                face(
                    [(lo + 0.38, z), (lo + 3.2, z), (lo + 1.24, z + sign * (7 - j))],
                    side * 1.94,
                    0.16,
                    copper,
                )
                face(
                    [(lo + 0.82, z), (lo + 1.38, z), (lo + 1.25, z + sign * (5 - j))],
                    side * 2.06,
                    0.16,
                    red,
                )
        for z in (6, 15, 24):
            box(14.18, side * 1.4, z, 2.8, 0.61, 8.76, ink, 0.18)
            for k in range(4):
                panel(14.2, z - 3 + k * 2, 0.58, 0.89, side * 1.83, bronze)
                panel(
                    14.2, z - 3 + k * 2, 0.32, 0.49, side * 1.99, gold if k % 2 else red
                )
        for r, w, y, c in [
            (11.93, 0.57, 1.78, ink),
            (11.6, 0.19, 2.04, gold),
            (10.5, 0.68, 1.92, bronze),
            (9.23, 0.29, 2.14, red),
            (8.43, 0.52, 2.17, ink),
            (6.66, 1.34, 1.86, flint),
            (5.2, 0.52, 2.32, gold),
            (4.64, 0.29, 2.54, ink),
            (3.83, 0.29, 2.45, copper),
        ]:
            for i in range(14):
                a = -pi * 0.5 + i * pi / 14
                arc(a + 0.003, a + pi / 14 - 0.003, r, w, 15, side * y, c)
        for i in range(14):
            a = -pi * 0.5 + (i + 0.5) * pi / 14
            x, z = cos(a) * 10.5, 15 + sin(a) * 10.5
            tube((x, side * 2.08, z), (x, side * 2.5, z), 0.32, gold, 0.213, n=6)
            arc(
                a - 0.072,
                a + 0.072,
                6.62,
                0.27,
                15,
                side * 2.23,
                gold if i % 2 else copper,
            )
        # Split, hooded eye looking down the causeway.
        face([(0, 10), (8.6, 15), (0, 20)], side * 2.72, 0.35, ink)
        face([(0, 11.1), (7.46, 15.4), (0, 18.7)], side * 2.98, 0.3, red)
        face([(0, 12), (6.3, 15.6), (0, 17.8)], side * 3.2, 0.18, ivory)
        face([(0, 11.6), (1.44, 15), (0, 18.7)], side * 3.41, 0.26, ink)
        box(0.21, side * 1.59, 15, 0.25, 0.18, 30, red)
    finish()

    # 62. Reversible wall bay with projecting fins and basalt steps.
    begin("Processional rampart")
    box(0, 0, 15, 31.19, 3.8, 36, iron, 0.42)
    for side in (-1, 1):
        for j in range(5):
            x = (j - 2) * 6.2
            top = [34, 38, 42, 38, 34][j]
            col = [flint, slate, flint, iron, flint][j]
            box(x, side * 1.93, top * 0.5 - 1, 5.94, 1.07, top, col, 0.41)
            box(x, side * 2.56, 17, 4.92, 0.31, 28, iron, 0.11)
            face([(x - 2.08, 31), (x, 8), (x + 2.08, 31)], side * 2.87, 0.43, ink)
            face([(x - 0.24, 29), (x, 10), (x + 0.24, 29)], side * 3.13, 0.16, glow)
            panel(x, 30, 1.65, 2.32, side * 3.1, bronze)
            panel(x, 30, 1.16, 1.79, side * 3.3, gold)
            panel(x, 30, 0.64, 1.28, side * 3.52, red)
            for z in (2, 6, top - 2):
                box(x, side * 2.61, z, 6.06, 1.2, 0.84, bronze, 0.24)
                box(x, side * 3.19, z + 0.19, 5.83, 0.14, 0.17, gold)
    finish()

    # 63. Beacon with recurved horns and a hanging heart.
    begin("Horned sentinel")
    for z, r, h, c in [
        (-2, 4, 5, ink),
        (3, 3.8, 1, bronze),
        (4, 3.44, 30, flint),
        (34, 2.48, 5, bronze),
        (39, 2.93, 2, ink),
    ]:
        tube((0, 0, z), (0, 0, z + h), r, c, r * 0.84, n=8)
    for j in range(8):
        a = tau * j / 8

        def pt(r, z, a=a):
            return (r * cos(a), r * sin(a), z)

        tube(pt(3.32, 4), pt(2.8, 34), 0.157, gold, n=5)
        tube(pt(3.21, 5), pt(2.62, 23), 0.51, ink, 0.19, n=5)
        if j % 2 == 0:
            tube(pt(1.2, 39), pt(4.4, 44), 1.8, iron, 1.29, n=6)
            tube(pt(4.4, 44), pt(3.5, 53), 1.27, gold, 0.052, n=6)
    for z in (6, 7.4, 31.7, 33.3, 40.6):
        tube(
            (0, 0, z),
            (0, 0, z + 0.47),
            3.51 if z < 8 else 3.09,
            red if z in (7.4, 33.3) else bronze,
            n=8,
        )
    tube((0, 0, 42), (0, 0, 46), 0.11, red, 2.13, n=5)
    tube((0, 0, 46), (0, 0, 50), 2.13, ivory, 0.07, n=5)
    finish()

    # 64. Suspended keystones around the central rift.
    begin("Aether keystone")
    for z, k, c in [
        (-6, 0.1, iron),
        (-2, 2.4, flint),
        (0, 3.8, bronze),
        (2, 2.65, iron),
        (5, 0.87, slate),
    ]:
        tube((0, 0, z), (0, 0, z + 2.1), k, c, 2.5 if z < 0 else 0.08, n=5)
    for i in range(5):
        a = i * tau / 5
        tube((3 * cos(a), 3 * sin(a), 0.3), (0, 0, -6.9), 0.18, glow, 0.06, n=4)
    for z in (-0.1, 0.53):
        tube((0, 0, z), (0, 0, z + 0.24), 3.67, gold, n=5)
    finish()

    # 65. Broken annular engine. Rotate multiple concentric instances.
    begin("Broken orrery")
    for i in range(36):
        a = i * tau / 36
        b = a + tau / 36
        if i % 9 != 0:
            arc(a + 0.005, b - 0.005, 20, 1.68, 0, 0, iron, 3.13)
            arc(
                a + 0.014,
                b - 0.014,
                20,
                1.29,
                0,
                -1.62,
                bronze if i % 3 else gold,
                0.31,
            )
            arc(a + 0.007, b - 0.007, 19, 0.19, 0, -1.9, glow, 0.16)
        arc(a, b, 16.76, 0.17, 0, 0.65, glow, 0.46)
        if i % 3 == 0:
            face(
                [
                    (cos(a - 0.07) * 21, sin(a - 0.07) * 21),
                    (cos(a) * 27, sin(a) * 27),
                    (cos(a + 0.07) * 21, sin(a + 0.07) * 21),
                ],
                0,
                1.8,
                gold,
            )
    finish()

    begin("Spalled ember")
    tube((0, 0, -0.8), (0, 0, 0), 0.029, red, 0.31, n=4)
    tube((0, 0, 0), (0, 0, 1), 0.31, gold, 0.028, n=4)
    finish()

    # 67. Water market with canvas awning, stacked produce, hand cart, brass cups.
    begin("Oasis provisioner")
    wood, rust, cream = "764433", "CA5224", "FFE5AC"
    box(0, 0, 0.8, 3.04, 1.67, 0.79, wood, 0.075)
    for x in [-1.28, 1.28]:
        for y in [-0.68, 0.68]:
            tube((x, y, 0.08), (x, y, 2.86 + y * 0.25), 0.064, wood, n=6)
            tube((x, y, 0.08), (x, y, 0.35), 0.102, iron, n=6)
        tube((x, -1, 0.48), (x, 1, 0.48), 0.09, iron, n=6)
        for y in [-0.87, 0.87]:
            tube((x, y - 0.092, 0.48), (x, y + 0.092, 0.48), 0.48, ink, n=10)
            tube((x, y - 0.117, 0.48), (x, y + 0.117, 0.48), 0.33, bronze, n=9)
            tube((x, y - 0.14, 0.48), (x, y + 0.14, 0.48), 0.105, gold, n=6)
    for j in range(9):
        x = 0.36 * (j - 4)
        c = cream if j % 2 else rust
        for y in [-0.56, 0.56]:
            tube(
                (x, y - 0.58, 2.88 + (y - 0.58) * 0.29),
                (x, y + 0.58, 2.88 + (y + 0.58) * 0.29),
                0.19,
                c,
                n=6,
            )
        face(
            [
                (x - 0.181, 2.73),
                (x + 0.181, 2.73),
                (x + 0.181, 2.4),
                (x, 2.3),
                (x - 0.181, 2.4),
            ],
            -1.15,
            0.041,
            c,
        )
    for j in range(3):
        x = (j - 1) * 0.93
        box(x, -0.17, 1.22, 0.88, 1.06, 0.18, iron, 0.027)
        for y in [-0.7, 0.36]:
            box(x, y, 1.34, 0.89, 0.07, 0.21, copper)
        for k in range(9):
            u, v = x + (k % 3 - 1) * 0.265, -0.17 + (k // 3 - 1) * 0.27
            c = [gold, "A9BD45", "FF5626"][j]
            tube((u, v, 1.31), (u, v, 1.51), 0.124, c, 0.102, 5)
            tube((u, v, 1.51), (u + 0.05, v, 1.61), 0.033, "498C44", 0.012, 4)
        tube((x, 0.56, 1.19), (x, 0.56, 1.78), 0.19, "267F9C", 0.16, 7)
        tube((x, 0.56, 1.76), (x, 0.56, 1.93), 0.103, ice, 0.07, 7)
    finish()

    # 68. Anemometer rotor turns about the axle in the vertex shader.
    begin("Cloud-Reach wind pump")
    for x in [-1, 1]:
        for y in [-1, 1]:
            tube((x, y, -0.12), (0, 0, 6.57), 0.113, bronze, 0.064, n=5)
        for z in [1.1, 2.7, 4.3]:
            r = 1 - z / 6.57
            tube((-r, r * x, z), (r, -r * x, z + 1.54), 0.058, iron, n=4)
    tube((0, 0.89, 6.57), (0, -0.85, 6.57), 0.341, iron, 0.225, n=9)
    for j in range(10):
        a = j * tau / 10
        pts = [
            (r * cos(a + t), 6.57 + r * sin(a + t))
            for r, t in [(0.24, 0), (1.59, 0.13), (1.55, 0.47), (0.39, 0.24)]
        ]
        face(pts, -0.54, 0.085, cream if j % 2 else "349EA9")
    tube((0, -0.62, 6.57), (0, -0.96, 6.57), 0.31, gold, 0.171, 8)
    finish()

    begin("Rust Ridge ore skip")
    for y in [-0.68, 0.68]:
        box(0, y, 0.113, 4, 0.16, 0.17, iron)
        for x in [-1.12, 1.12]:
            tube((x, y - 0.15, 0.453), (x, y + 0.15, 0.453), 0.271, ink, n=9)
            tube((x, y - 0.16, 0.453), (x, y + 0.16, 0.453), 0.165, slate, n=7)
    box(0, 0, 0.72, 3.39, 1.86, 0.21, ink, 0.064)
    box(0, 0, 1.19, 3.12, 1.74, 0.88, rust, 0.16)
    for z in [0.84, 1.61]:
        box(0, 0, z, 3.23, 1.83, 0.136, iron, 0.052)
    for x in [-1.28, -0.67, 0, 0.67, 1.28]:
        box(x, 0, 1.31, 0.124, 1.86, 0.67, gold, 0.03)
    for i in range(22):
        x, y = random.uniform(-1.28, 1.28), random.uniform(-0.62, 0.62)
        tube(
            (x, y, 1.51),
            (x + 0.13, y, random.uniform(1.79, 2.16)),
            0.34,
            random.choice([iron, flint, slate, copper]),
            0.18,
            n=5,
        )
    finish()

    begin("Titan Gate votive")
    for z, r, h, c in [
        (0, 1, 0.51, iron),
        (0.51, 0.88, 0.31, bronze),
        (0.82, 0.72, 0.05, glow),
        (0.87, 0.63, 0.3, ink),
    ]:
        tube((0, 0, z), (0, 0, z + h), r, c, r * 0.91, n=6)
    for x in [-1.0, 1.0]:
        tube((x * 0.63, 0, 0.89), (x * 0.97, 0, 2.87), 0.37, flint, 0.18, n=5)
        tube((x * 0.97, 0, 2.87), (x * 0.89, 0, 3.9), 0.18, gold, 0.031, n=5)
    tube((0, 0, 1.68), (0, 0, 3.46), 0.015, "6774E4", 0.666, n=5)
    tube((0, 0, 3.46), (0, 0, 4.97), 0.666, glow, 0.015, n=5)
    finish()
