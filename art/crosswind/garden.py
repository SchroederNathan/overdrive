"""Small-scale shapes for the market, conservatory and rooftop gardens."""

from form import *


def vine(name="Rose arch"):
    m = Mesh(name, fade=0.95)
    for j in range(9):
        x, z = rng.uniform(-0.98, 0.98), rng.uniform(0.01, 0.24)
        y = rng.uniform(-0.12, 0.1)
        m.jewel((x, y, z), (0.43, 0.33, 0.31), rng.choice((pine, green, green)), 8)
        for _ in range(4):
            a = rng.uniform(0, tau)
            m.jewel(
                (x + 0.27 * cos(a), y - 0.19, z + 0.21 * sin(a)),
                (0.14, 0.16, 0.17),
                rng.choice((0xB92363, 0xF22360, pink, 0xFF7190, lime)),
                8,
                4,
            )
    for j in range(4):
        x = rng.uniform(-1, 1)
        for i in range(1, 5):
            m.jewel(
                (x + 0.075 * sin(i * 2), -0.23, -0.11 * i),
                (0.125, 0.13, 0.14),
                rng.choice((green, pink, 0xBA224F)),
                8,
                4,
            )
    return m


def planter():
    m = Mesh("Iris • painted urn", fade=1.0)
    m.lathe(
        (0, 0, 0),
        [
            (0.33, 0),
            (0.38, 0.08),
            (0.54, 0.4),
            (0.56, 0.66),
            (0.42, 0.88),
            (0.45, 0.94),
            (0.44, 1),
            (0.01, 1),
        ],
        blue,
        3,
    )
    for z, r in [(0.13, 0.41), (0.71, 0.53), (0.98, 0.44)]:
        m.hoop((0, 0, z), r, 0.03, gilt, 4, 12, X, Y)
    for j in range(9):
        a = j * 2.4
        end = add(
            mul(circle(a), rng.uniform(0.24, 0.7)), (0, 0, 1.5 + rng.random() * 0.48)
        )
        m.beam((0, 0, 0.95), end, 0.032, pine, 8, 4, False)
        m.jewel(end, (0.33, 0.31, 0.3), green, 8)
        for i in range(5):
            d = mul(circle(i * tau / 5), 0.20)
            m.jewel(
                add(end, d, (0, 0, 0.14)),
                (0.14, 0.14, 0.16),
                rng.choice((0xF72E63, pink, lime, 0xE62A4F)),
                8,
                4,
            )
    return m


def palm():
    m = Mesh("Date palm • slotted fronds", fade=1.45)

    def at(h):
        return (h * h * 0.022, 0, h)

    for i in range(12):
        m.beam(
            at(i * 0.48),
            at((i + 1) * 0.48),
            0.27 - i * 0.008,
            oak if i % 2 else 0xA55E39,
            6,
            7,
            False,
        )
        m.beam(at(i * 0.48), at(i * 0.48 + 0.07), 0.28 - i * 0.008, bark, 6, 7, False)
    for j in range(12):
        a = j * 2.4
        d = circle(a)
        side = circle(a + pi / 2)
        height = 1.75 - (j % 3) * 0.67

        def leaf(f, s=0):
            return add(
                at(5.68),
                mul(d, f * 3.13),
                mul(side, s * 0.57 * sin(pi * f)),
                (0, 0, 3.1 * f * (1 - f) + f * height - 1.43 * f * f - abs(s) * 0.13),
            )

        for i in range(7):
            for s in [-1, 1]:
                m.face(
                    [
                        leaf(i / 7),
                        leaf((i + 1) / 7),
                        leaf((i + 1.26) / 7, s),
                        leaf((i + 0.45) / 7, s),
                    ],
                    rng.choice((0x4C922B, 0xA1BD32, green, 0x14804C, 0x84AF26)),
                    8,
                )
        m.curve([leaf(i / 4) for i in range(5)], 0.026, pine, 8, 4)
    for j in range(5):
        m.jewel(add(at(5.46), mul(circle(j * 1.26), 0.3)), (0.22, 0.22, 0.32), oak, 8)
    return m


def crate():
    m = Mesh("Marquetry • cargo chest")
    m.box((0, 0, 0.5), (0.94, 0.94, 0.94), oak, 6)
    for s in [-1, 1]:
        for t in [-1, 1]:
            m.box((0.456 * s, 0.456 * t, 0.5), (0.088, 0.088, 0.99), sand, 6)
            m.box((0.465 * s, 0.465 * t, 0.5), (0.077, 0.077, 0.22), teal, 4)
            for z in [0.09, 0.91]:
                m.box((0.45 * s, 0.45 * t, z), (0.126, 0.126, 0.11), brass, 4)
        for z in [0.15, 0.85]:
            m.box((0, s * 0.469, z), (0.90, 0.065, 0.079), bark, 6)
            m.box((s * 0.469, 0, z), (0.065, 0.90, 0.079), bark, 6)
        m.beam((-0.39, s * 0.484, 0.17), (0.39, s * 0.484, 0.84), 0.06, stone, 6, 4)
        m.beam((s * 0.484, -0.39, 0.17), (s * 0.484, 0.39, 0.84), 0.06, stone, 6, 4)
    return m


def stall(color):
    m = Mesh("Citrus stall • " + hex(color))
    for x in [-1.65, 1.65]:
        for y in [-0.76, 0.76]:
            m.box((x, y, 1.23), (0.105, 0.105, 2.46), oak, 6)
            m.box((x, y, 0.23), (0.18, 0.18, 0.46), teal, 4)
            m.jewel((x, y, 2.48), (0.145, 0.145, 0.24), brass, 4)
    m.box((0, 0.38, 0.52), (3.36, 1.04, 1.04), bark, 6)
    for z in [0.14, 0.95]:
        m.box((0, 0, z), (3.53, 1.56, 0.16), sand, 6)
    for i in range(14):
        l, r = -1.85 + i * 3.7 / 14, -1.85 + (i + 1) * 3.7 / 14
        c = color if i % 2 else ivory
        for j in range(5):

            def hem(x, j):
                return (x, 0.95 - 0.4 * j, 2.7 - 0.07 * j - 0.13 * sin(pi * j / 5))

            m.face([hem(l, j), hem(r, j), hem(r, j + 1), hem(l, j + 1)], c, 19)
        m.face(
            [
                hem(l, 5),
                hem(r, 5),
                (r, -1.05, 2.11),
                ((l + r) / 2, -1.05, 2.02),
                (l, -1.05, 2.11),
            ],
            c,
            7,
        )
    for row in range(2):
        for j, c in enumerate((orange, yellow, lime, 0xAA3254)):
            x = (j - 1.5) * 0.84
            y = row * 0.68 - 0.61
            h = 0.95 + row * 0.35
            m.box((x, y, h), (0.795, 0.63, 0.31), oak, 6)
            m.box((x, y - 0.324, h + 0.1), (0.815, 0.06, 0.11), sand, 6)
            for i in range(12):
                m.jewel(
                    (
                        x + (i % 4 - 1.5) * 0.176,
                        y + (i // 4 - 1) * 0.17,
                        h + 0.2 + rng.random() * 0.06,
                    ),
                    (0.109, 0.105, 0.106),
                    tint(c, rng.uniform(0.83, 1.09)),
                    0,
                    5,
                )
    return m


def umbrella():
    m = Mesh("Seafront • sunshade", fade=1.6)
    m.beam((0, 0, 0), (0, 0, 2.9), 0.052, oak, 6)
    m.jewel((0, 0, 2.91), (0.1, 0.1, 0.16), gilt, 4)
    for j in range(12):
        x, y = mul(circle(j * tau / 12), 1.8)[:2]
        a, b = mul(circle((j + 1) * tau / 12), 1.8)[:2]
        m.face(
            [(x, y, 2.24), (a, b, 2.24), (0, 0, 2.9)], red if j % 2 else 0xF86633, 19
        )
        m.face([(x, y, 2.24), (a, b, 2.24), (a, b, 2.12), (x, y, 2.12)], ivory, 7)
        m.beam((0, 0, 2.87), (x, y, 2.23), 0.018, light, 0, 4, False)
    return m
