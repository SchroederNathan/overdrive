"""Rust Ridge ore derrick, in metres. Loaded by frontier.py as model 27.

The joint face attribute selects cab glass (1), close fittings (2) and
the entire suspended assembly (3). All other faces carry the skyline.
"""

from itertools import pairwise
from math import cos, pi, sin

from mathutils import Vector as V

INK, COAL, STEEL, CABLE = "1E2031", "363B50", "6C7580", "34435A"
OXIDE, RED, BRASS, LEMON, LIP = "7C3820", "D64827", "CC6D2A", "FAB83E", "FFDD76"
STONE, PUTTY, GLASS = "AE9080", "E3CBAB", "337D94"


def crane(k):
    k.begin("Rust Ridge • Ore derrick")
    box, wheel = k.box, k.wheel

    def bar(a, b, r, paint, n=4):
        # The ends of truss members are inside a chord or a gusset.
        a, b = V(a), V(b)
        axis = (b - a).normalized()
        u = axis.orthogonal().normalized()
        v = axis.cross(u)
        ring = [
            (u * cos(2 * pi * i / n) + v * sin(2 * pi * i / n)) * r for i in range(n)
        ]
        k.solid(
            [p + t for p in (a, b) for t in ring],
            [(i, (i + 1) % n, (i + 1) % n + n, i + n) for i in range(n)],
            paint,
        )

    def line(points, r, paint, n=4):
        for a, b in pairwise(points):
            bar(a, b, r, paint, n)

    # Four bolted shoes and opposed crosses transfer the slewing bearing
    # through the mast. The rear ladder runs up inside its own half cage.
    signs = (-1, 1)
    for i in signs:
        for j in signs:
            x, y = 0.91 * i, 0.91 * j
            box(x, y, 0.197, 0.677, 0.677, 0.394, STONE, 0.081)
            box(x, y, 9.82, 0.219, 0.219, 19.08, LEMON)
            k.joint = 2
            box(x, y, 0.436, 0.588, 0.588, 0.119, OXIDE)
            for sign in signs:
                bar((x + sign * 0.234, y, 0.467), (x, y, 0.898), 0.086, BRASS)
                k.tube(
                    (x + sign * 0.201, y + sign * 0.205, 0.483),
                    (x + sign * 0.201, y + sign * 0.205, 0.588),
                    0.062,
                    COAL,
                    n=5,
                )
            k.joint = 0
        for j in range(7):
            lo = 0.61 + 2.64 * j
            for s in signs:
                x, y = 0.91 * s, 0.91 * i
                # The darker return crosses fall away at distance.
                k.joint = 2 if s > 0 else 0
                bar((x, y, lo), (-x, y, lo + 2.64), 0.096, BRASS if s > 0 else LEMON)
                bar((y, x, lo), (y, -x, lo + 2.64), 0.096, BRASS if s > 0 else LEMON)
            k.joint = 0
            if j % 2 == 0:
                box(0, y, lo, 1.87, 0.252, 0.181, OXIDE)
                box(y, 0, lo, 0.252, 1.87, 0.181, BRASS)

    k.joint = 2
    for s in signs:
        bar((-1.141, 0.37 * s, 0.191), (-1.141, 0.37 * s, 19.562), 0.067, COAL)
        bar((-1.633, 0.318 * s, 2.71), (-1.633, 0.318 * s, 19.36), 0.046, STEEL, 3)
    for j in range(52):
        z = 0.291 + 0.366 * j
        bar((-1.14, -0.376, z), (-1.14, 0.376, z), 0.058, STEEL, 3)
    for j in range(4):
        z = 0.61 + 5.28 * j
        for sign in signs:
            bar((-0.907, sign * 0.37, z), (-1.141, sign * 0.37, z), 0.092, BRASS)
    for i in range(8):
        z = 2.712 + 2.371 * i
        line(
            [
                (-1.138, -0.37, z),
                (-1.634, -0.318, z),
                (-1.824, 0, z),
                (-1.634, 0.318, z),
                (-1.138, 0.37, z),
            ],
            0.052,
            BRASS,
            3,
        )

    # Turntable, operator walk and an outward-raked, shaded cab.
    k.joint = 0
    box(0, 0, 19.196, 2.32, 2.32, 0.346, BRASS)
    k.tube((0, 0, 19.329), (0, 0, 19.691), 1.197, COAL, n=12)
    box(0.247, -0.188, 19.811, 4.091, 3.305, 0.313, LEMON, 0.178)
    box(1.012, -0.487, 20.273, 2.432, 2.39, 0.652, BRASS, 0.106)

    def window(x, z):
        return [(-0.187, -1.659, z), (x, -1.659, z), (x, 0.673, z), (-0.187, 0.673, z)]

    k.joint = 1
    k.loft([window(2.2, 20.566), window(2.521, 21.927)], GLASS)
    k.joint = 0
    box(1.197, -0.493, 21.961, 2.904, 2.57, 0.189, LEMON, 0.091)
    for s in signs:
        y = -0.494 + 1.182 * s
        box(-0.16, y, 20.973, 0.172, 0.138, 1.818, LEMON)
        bar((2.192, y, 20.51), (2.529, y, 21.966), 0.119, LEMON)
        k.joint = 2
        box(0.761, y, 21.171, 0.076, 0.093, 1.378, COAL)
        bar((-0.17, y, 20.59), (2.21, y, 20.59), 0.078, LIP)
        box(0.302, y, 20.425, 0.28, 0.091, 0.072, INK)
        k.joint = 0
    k.joint = 2
    bar((2.381, -1.67, 21.311), (2.381, 0.69, 21.311), 0.066, LEMON)
    for y in (-1.766, 1.22):
        for x in (-1.624, -0.62):
            bar((x, y, 19.939), (x, y, 20.968), 0.066, COAL)
        for z in (20.43, 20.96):
            bar((-1.66, y, z), (-0.101, y, z), 0.057, LIP)
    # Cab-to-saddle supports and a working deck behind the kingpost.
    k.joint = 0
    for y in (-0.9, 0.9):
        box(-0.745, y, 21.059, 0.269, 0.262, 2.355, BRASS)
        box(-3.15, y, 22.181, 8.663, 0.305, 0.401, LEMON)
        for x in (-6.94, -5.046):
            box(x, y, 20.537, 0.18, 0.219, 3.253, COAL)
    box(-3.513, 0, 22.333, 7.916, 1.91, 0.148, BRASS)
    box(-6, 0, 19.026, 2.731, 2.084, 0.249, OXIDE)
    for j in range(4):
        box(
            -6.991 + 0.662 * j,
            0,
            20.638,
            0.635,
            1.72,
            2.998,
            STONE if j % 2 else PUTTY,
            0.064,
        )
    k.joint = 2
    for y in (-1.0, 1.0):
        for x in (-6.94, -5.046):
            box(x, y, 20.58, 0.143, 0.052, 2.741, RED)
        bar((-4.517, y, 23.107), (-0.923, y, 23.107), 0.052, LIP)
        for x in (-4.514, -2.718, -0.936):
            bar((x, y, 22.321), (x, y, 23.131), 0.059, BRASS)
    # The drum is flanked by cheek plates and two exposed end bearings.
    for y in (-0.621, 0.621):
        box(-3.49, y, 22.68, 0.85, 0.159, 0.614, COAL)
        wheel(-3.49, y, 22.996, 0.559, 0.151, OXIDE)
        wheel(-3.49, 1.21 * y, 22.996, 0.32, 0.218, LEMON)
        wheel(-3.49, 1.46 * y, 22.996, 0.151, 0.189, STEEL, 7)
    k.joint = 0
    box(-3.49, 0, 22.53, 0.84, 1.27, 0.29, COAL)
    wheel(-3.49, 0, 22.996, 0.427, 1.42, CABLE, 10)
    bar((-3.49, 0, 22.651), (14, 0, 22.651), 0.042, CABLE)

    # Tapered kingpost. Two sets of stays terminate on panel nodes, with
    # cross ties spanning the lower chords rather than hanging in space.
    for s in signs:
        for t in signs:
            bar(
                (s * 0.753, t * 0.717, 22.262),
                (s * 0.181, t * 0.194, 26.377),
                0.129,
                LEMON,
            )
        bar((0, s * 0.15, 26.41), (-6.934, s * 0.9, 22.32), 0.064, COAL)
    wheel(0, 0, 26.373, 0.192, 0.758, BRASS, 8)

    def node(side, r):
        return ((0.753 - 0.143 * r) * side, 0.717 - 0.131 * r, 22.291 + 1.017 * r)

    for j in range(4):
        for s in signs:
            a, b = node((-1) ** j, j), node((-1) ** (j + 1), j + 1)
            bar((a[0], s * a[1], a[2]), (b[0], s * b[1], b[2]), 0.084, BRASS)
            bar((s * a[1], a[0], a[2]), (s * b[1], b[0], b[2]), 0.084, BRASS)
    for x in (8.625, 16.125):
        bar((0, 0, 26.381), (x, 0, 23.485), 0.057, CABLE)
    bar((0.43, 0, 23.485), (18.0, 0, 23.485), 0.142, LEMON)
    for s in signs:
        y = 0.709 * s
        box(9.03, y, 22.176, 17.99, 0.184, 0.218, LEMON)
        for j in range(14):
            x = 0.5 + j * 1.25
            a = (x, y, 22.191)
            b = (x + 0.625, 0, 23.485)
            line([a, b, (x + 1.25, y, 22.191)], 0.092, LEMON if s > 0 else BRASS)
            if s > 0:
                bar((x, -y, 22.178), a, 0.069, COAL)
        k.joint = 2
        for x in (1.75, 8.0, 9.25, 13.0, 15.5, 18.0):
            box(x, y, 22.193, 0.271, 0.296, 0.293, BRASS)
        k.joint = 0
    box(18.0, 0, 22.182, 0.217, 1.657, 0.26, BRASS)
    bar((18.0, 0, 22.184), (18.0, 0, 23.485), 0.117, LEMON)
    # End return, carrier, two reeved falls and a tapered forged hook.
    wheel(14.0, 0, 22.294, 0.332, 1.684, INK, 9)
    box(14.0, 0, 21.917, 1.626, 1.711, 0.438, BRASS, 0.084)
    k.joint = 2
    for s in signs:
        for x in (13.57, 14.43):
            wheel(x, 0.849 * s, 22.214, 0.253, 0.197, COAL, 8)
            wheel(x, 0.991 * s, 22.214, 0.144, 0.156, LIP, 6)
    k.joint = 3
    for x in (13.586, 14.414):
        bar((x, 0, 21.72), (x, 0, 13.015), 0.056, CABLE)
    wheel(14.0, 0, 13.0, 0.465, 0.442, COAL, 10)
    for s in signs:
        k.fin(
            [
                (13.43, 13.17),
                (13.72, 13.526),
                (14.28, 13.526),
                (14.57, 13.17),
                (14.309, 12.381),
                (13.691, 12.381),
            ],
            0.262 * s,
            0.134,
            LEMON,
        )
        wheel(14.0, 0.339 * s, 13.01, 0.184, 0.092, OXIDE, 8)
        wheel(14.0, 0.402 * s, 13.01, 0.112, 0.071, LIP, 6)
    k.tube((14.0, 0, 12.13), (14.0, 0, 12.602), 0.184, COAL, n=7)
    k.tube((14.0, 0, 12.223), (14.0, 0, 12.41), 0.252, BRASS, n=8)
    hook = [
        (14.0, 12.272, 0.117),
        (14.0, 12.068, 0.118),
        (13.799, 11.862, 0.127),
        (13.847, 11.649, 0.114),
        (14.068, 11.574, 0.097),
        (14.262, 11.716, 0.062),
        (14.301, 11.961, 0.019),
    ]
    section = []
    for i, (x, z, r) in enumerate(hook):
        a = hook[max(0, i - 1)]
        b = hook[min(len(hook) - 1, i + 1)]
        n = V((a[1] - b[1], 0.0, b[0] - a[0])).normalized()
        section.append(
            [
                V((x, 0, z))
                + r * (V((0, 1, 0)) * cos(j * pi / 3) + n * sin(j * pi / 3))
                for j in range(6)
            ]
        )
    k.loft(section, STEEL)
    k.finish()
