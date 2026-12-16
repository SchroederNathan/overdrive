"""The solar clock, triple arcade and glasshouse in the production studies."""

from form import *


def arch(m, x, y, b, w, h, band, depth, c=ivory, k=0, n=18):
    # Front faces -Y. Intrados, fascia, alternating voussoirs and a keystone.
    def point(a, dr, d):
        return (x + (w / 2 + dr) * cos(a), y + d, b + (h + dr) * sin(a))

    for i in range(n):
        a, b1 = pi * i / n, pi * (i + 1) / n
        color = tint(c, 0.91 if i % 2 else 1.0)
        d = band + 0.018 * (i % 2)
        for z in (0.0, depth):
            m.face(
                [point(a, 0, z), point(b1, 0, z), point(b1, d, z), point(a, d, z)],
                color,
                k,
            )
        for dr in (0, d):
            m.face(
                [
                    point(a, dr, 0),
                    point(a, dr, depth),
                    point(b1, dr, depth),
                    point(b1, dr, 0),
                ],
                color,
                k,
            )
    m.box((x, y - 0.02, b + h + band * 0.32), (0.26, 0.16, band * 1.6), stone, 1)


def arcade():
    bridge = Mesh("Sun gate • triple arcade", fade=0.95).at()
    for x, w in [(-4.55, 3.7), (0, 3.8), (4.55, 3.7)]:
        arch(bridge, x, -2.31, 2.72, w, 0.94, 0.26, 4.62)
        for i in range(12):

            def pt(j):
                a = j * pi / 12
                return (x + w * 0.5 * cos(a), 2.72 + 0.94 * sin(a))

            for y in [-2.25, 2.25]:
                (l, h), (r, z) = pt(i), pt(i + 1)
                bridge.face(
                    [(l, y, h), (r, y, z), (r, y, 3.73), (l, y, 3.73)], stone, 1
                )
    for side in [-1, 1]:
        y = side * 2.36
        for z, w, c, k in [
            (3.78, 0.19, shade, 0),
            (3.91, 0.19, light, 0),
            (4.24, 0.50, blue, 3),
            (4.53, 0.10, brass, 4),
            (4.64, 0.13, ivory, 0),
        ]:
            bridge.box((0, y, z), (12.9, 0.28, w), c, k)
        for x in [-2.3, 2.3]:
            for z, h, d, c in [
                (0.16, 0.32, 1.0, sand),
                (0.38, 0.15, 0.94, light),
                (2.55, 0.11, 0.98, brass),
                (2.71, 0.19, 1.16, stone),
                (2.84, 0.08, 1.26, light),
            ]:
                bridge.box((x, side * 2.18, z), (d, 0.33, h), c)
            bridge.box((x, side * 2.23, 1.51), (0.42, 0.14, 1.98), blue, 3)
        for x in [-6.14, -2.29, 2.29, 6.14]:
            bridge.jewel((x, side * 2.53, 3.56), (0.31, 0.12, 0.38), brass, 4, 4)
            bridge.jewel((x, side * 2.62, 3.56), (0.16, 0.12, 0.19), aqua, 9, 4)
    # Capped tiled landing carries two pairs of steps, flat underneath.
    for x in (-3.29, 3.29):
        bridge.box((x, 0, 4.716), (0.14, 4.56, 0.035), blue, 3)


def clock():
    z = 10.6
    m = Mesh("Heliostat • fixed frame", fade=2.5).at(0, 0, z)
    for s in [-1, 1]:
        m.beam((s * 4, 0, 0), (s * 6.5, 0, 0), 0.18, bronze, 4, 12)
        for x, r, w, c in [
            (4.28, 0.38, 0.26, brass),
            (4.7, 0.28, 0.32, light),
            (5.93, 0.39, 0.24, brass),
            (6.31, 0.83, 0.34, teal),
        ]:
            m.beam((s * (x - w / 2), 0, 0), (s * (x + w / 2), 0, 0), r, c, 4, 12)
        m.hoop((0, s * 0.24, 0), 4.03, 0.12, gilt, 4, 64)
    m.hoop((0, 0, 0), 4.03, 0.25, bronze, 4, 64, section=8)
    for i in range(48):
        q = i * tau / 48
        n = circle(q, X, Z)
        for side in [-1, 1]:
            m.box(
                add(mul(n, 4.06), (0, side * 0.30, 0)),
                (0.09, 0.08, 0.55 if i % 4 == 0 else 0.21),
                teal if i % 4 == 0 else bronze,
                4,
                (circle(q + pi / 2, X, Z), Y, n),
            )
    # Style 11 turns in the clock plane around the local origin. Style 21
    # precesses the orbital band independently around the vertical spindle.
    m = Mesh("Heliostat • twelve fluted petals", fade=2.5).at(0, 0, z)
    m.hoop((0, 0, 0), 3.24, 0.11, brass, 11, 56)
    for i in range(12):
        a = i * tau / 12

        def rim(t, side, y):
            r = 0.72 + t * 2.51
            return add(
                mul(circle(a + 0.37 * t + side * (0.062 + 0.075 * t), X, Z), r),
                (0, y + side * 0.14, 0),
            )

        for j in range(5):
            a1, a2 = j / 5, (j + 1) / 5
            m.face(
                [rim(a1, -1, 0), rim(a2, -1, 0), rim(a2, 1, 0), rim(a1, 1, 0)],
                orange if i % 2 else brass,
                11,
            )
            m.beam(rim(a1, -1, 0), rim(a2, -1, 0), 0.054, gilt, 11, 5, False)
    m = Mesh("Heliostat • orbital jewel", fade=3.25).at(0, 0, z)
    for r, w, y, c, k in [
        (1.04, 0.19, 0.0, bronze, 4),
        (0.94, 0.12, 0.28, gilt, 4),
        (0.94, 0.12, -0.28, gilt, 4),
    ]:
        m.hoop((0, y, 0), r, w, c, k)
    m.jewel((0, 0, 0), (0.95, 0.92, 0.95), aqua, 9, 16)
    m = Mesh("Heliostat • equatorial band", fade=2.5).at(0, 0, z)
    m.hoop((0, 0, 0), 4.53, 0.135, brass, 21, 64, u=X, v=(0, 0.78, 0.626))
    m.hoop((0, 0, 0), 4.73, 0.05, gilt, 21, 64, u=X, v=(0, 0.78, 0.626))
    for i in range(4):
        m.jewel(
            mul(circle(i * pi / 2, X, (0, 0.78, 0.626)), 4.56),
            (0.28, 0.28, 0.28),
            mint,
            21,
            8,
        )


def dome():
    m = Mesh("Conservatory • copper lantern", fade=1.85)
    m.lathe(
        (0, 0, 0),
        [(2, 0), (2, 0.18), (1.88, 0.25), (1.88, 1.53), (2, 1.62)],
        teal,
        4,
        24,
    )
    for z, r in [(0.19, 2), (1.65, 1.94), (1.8, 1.86), (3.34, 0.41)]:
        m.hoop((0, 0, z), r, 0.08, brass, 4, 24, X, Y)
    for j in range(16):
        a = j * tau / 16

        def pane(t):
            return add(mul(circle(a), 1.92 * cos(t)), (0, 0, 1.65 + 1.72 * sin(t)))

        p, q = mul(circle(a), 1.92), mul(circle(a + tau / 16), 1.92)
        m.face(
            [
                add(v, (0, 0, h))
                for v, h in [(p, 0.24), (q, 0.24), (q, 1.58), (p, 1.58)]
            ],
            aqua,
            5,
        )
        m.beam(p, pane(0), 0.065, teal, 4)
        m.curve([pane(i * pi / 12) for i in range(7)], 0.057, teal, 4)
    m.lathe(
        (0, 0, 1.65),
        [(1.9 * cos(i * pi / 12), 1.71 * sin(i * pi / 12)) for i in range(7)],
        0x32B9BF,
        5,
        32,
    )
    m.lathe(
        (0, 0, 3.31),
        [(0.42, 0), (0.19, 0.25), (0.17, 0.44), (0.06, 0.6), (0, 1.05)],
        brass,
        4,
    )
    m.jewel((0, 0, 3.82), (0.18, 0.18, 0.26), gilt, 4, 8)
    return m
