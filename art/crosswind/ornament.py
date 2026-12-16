"""Cast fittings, lane markers and team emblems for the harbor."""

from form import *


def mural(i):
    # The complete print stays within a 2 m local square for the atlas UVs.
    name, accent = [
        ("Sun", 0xDB4621),
        ("Surf", blue),
        ("Glasshouse", pine),
        ("Market", 0xCA4E2B),
    ][i]
    m = Mesh("Silkscreen • " + name)
    m.box((0, -0.02, 0), (2.24, 0.11, 2.24), accent, 6)
    m.face(
        [(x, -0.092, z) for x, z in [(-1, -1), (1, -1), (1, 1), (-1, 1)]],
        0xFFFFFF,
        22 + i,
    )
    for side in [-1, 1]:
        m.box((0, -0.088, side * 1.036), (2.19, 0.07, 0.055), gilt, 4)
        m.box((side * 1.036, -0.088, 0), (0.055, 0.07, 2.19), gilt, 4)
        m.box((0, -0.063, side * 1.134), (2.37, 0.24, 0.09), ivory)
        for high in (-1, 1):
            m.jewel(
                (high * 1.043, -0.12, side * 1.04), (0.09, 0.073, 0.09), brass, 4, 4
            )
    return m


def pennant(surf):
    m = Mesh("Parade • " + ("azure" if surf else "scarlet"), fade=0.9)
    accent = 0x165998 if surf else 0xCA372E
    rim = aqua if surf else 0xFFAE23
    m.beam((-0.54, 0, 0), (0.54, 0, 0), 0.06, brass, 4, 8)
    for side in [-1, 1]:
        m.jewel((side * 0.55, 0, 0), (0.105, 0.12, 0.12), gilt, 4)
        m.beam((side * 0.38, 0, 0), (side * 0.38, 0.23, 0.12), 0.046, bronze, 4)

    # One continuous cloth, including the diamond. Every seam moves together.
    def hem(j):
        x = (j - 6) * 0.068
        length = 2.35 - abs(x) * 0.91
        outer = 0.56 * max(0, 1 - abs(j - 6) / 4)
        inner = 0.37 * max(0, 1 - abs(j - 6) / 3)
        heights = (
            0,
            1 - outer,
            1 - inner,
            1.0,
            1 + inner,
            1 + outer,
            length * 0.91,
            length * 0.97,
            length,
        )
        return [(x, -0.032 * cos(j * 2.25) - 0.04, -z) for z in heights]

    for i in range(12):
        a, b = hem(i), hem(i + 1)
        dye = rim if i in (1, 10) else accent
        for j, c in enumerate((dye, ivory, rim, rim, ivory, dye, ivory, rim)):
            m.face([a[j], a[j + 1], b[j + 1], b[j]], c, 7)
    return m


def conservatory(variant):
    """Deep bays. Style 26 shades the plants and backing through a shared pane."""
    from monument import arch

    m = Mesh("Conservatory • botanical bay " + str(variant))
    m.box((0, 0.68, 2.71), (1.8, 0.18, 4.28), 0x17656F if variant else 0x17617A, 26)
    # Long folded leaves sprout from a central stalk inside the bay.
    for i in range(13):
        side = 1 if (i + variant) % 2 else -1
        depth = 0.49 - 0.027 * i
        root = (0.19 * sin(i * 2.0), depth, 2.17 - i * 0.124)
        stem = (
            side * (0.62 + 0.09 * sin(i)),
            depth - 0.04,
            root[2] + 1.34 + 0.54 * cos(i * 3.58 + variant),
        )
        color = [0x1D836B, 0x56B958, 0x167957, 0x76B843, 0x279271][
            (i + 2 * variant) % 5
        ]

        def leaf(t, edge):
            along = add(mul(root, 1 - t), mul(stem, t))
            curl = sin(pi * t)
            return add(
                along,
                (
                    edge * 0.19 * curl,
                    0.044 * abs(edge) * curl,
                    curl * (0.29 - edge * 0.19 * side),
                ),
            )

        for j in range(5):
            for s in (-1, 1):
                a, b = j / 5, (j + 1) / 5
                m.face(
                    [leaf(a, 0), leaf(b, 0), leaf(b, s), leaf(a, s)],
                    color if s > 0 else tint(color, 0.74),
                    26,
                )
        if i % 3 == 0:
            m.beam(root, (stem[0] * 0.59, depth, stem[2] - 0.05), 0.019, pine, 26, 4)
            center = (stem[0] * 0.59, depth, stem[2])
            for j in range(5):
                m.jewel(
                    add(center, mul(circle(j * tau / 5, X, Z), 0.123)),
                    (0.097, 0.075, 0.11),
                    0xF55974 if variant else 0xFFA629,
                    26,
                    4,
                )
            m.jewel(add(center, (0, -0.08, 0)), (0.087, 0.066, 0.083), gilt, 26, 4)
    # A fanlight, sill and the curved transom give the wall a legible rhythm.
    arch(m, 0, -0.087, 3.59, 1.53, 0.94, 0.108, 0.18, 0x79D5BD, 4, 12)
    for j in range(1, 8):
        a = j * pi / 8
        m.beam(
            (0, -0.05, 3.59),
            (0.75 * cos(a), -0.05, 3.59 + 0.94 * sin(a)),
            0.027,
            brass,
            4,
            5,
        )
    m.jewel((0, -0.085, 3.62), (0.20, 0.096, 0.25), gilt, 4, 7)
    for side in (-1, 1):
        m.box((0.837 * side, 0.23, 2.69), (0.12, 0.69, 4.24), teal, 4)
        m.box((0.778 * side, -0.122, 2.16), (0.041, 0.06, 3.01), brass, 4)
        for z in (0.81, 3.54):
            m.box((0.772 * side, -0.092, z), (0.25, 0.2, 0.19), mint, 4)
        m.box((side * 0.27, -0.012, 2.22), (0.041, 0.064, 2.92), teal, 4)
    for z in (1.12, 3.59, 4.65):
        m.box((0, -0.036, z), (1.8, 0.135, 0.073), brass, 4)
    m.box((0, 0.29, 0.66), (1.81, 0.976, 0.18), stone)
    m.box((0, 0.32, 4.75), (1.81, 0.79, 0.16), teal, 4)
    return m


def lantern():
    m = Mesh("Lantern • pierced copper", fade=0.95)
    m.box((0, 0, 0), (0.19, 0.12, 0.52), teal, 4)
    m.beam((0, 0, -0.12), (0, -0.51, 0.25), 0.036, bronze, 4)
    m.beam((0, 0, 0.25), (0, -0.79, 0.25), 0.051, teal, 4)
    m.hoop((0, -0.34, 0.366), 0.13, 0.031, brass, 4, 9, Y, Z)
    m.beam((0, -0.68, 0.25), (0, -0.68, 0.057), 0.051, brass, 4)
    p = (0, -0.68, 0)
    m.lathe(
        p, [(0.02, 0.094), (0.234, -0.054), (0.26, -0.093), (0.168, -0.125)], teal, 4, 6
    )
    m.lathe(p, [(0.196, -0.10), (0.14, -0.51)], 0xFFDC8C, 9, 6)
    for j in range(6):
        d = circle(j * tau / 6)
        m.beam(
            add(p, mul(d, 0.198), (0, 0, -0.11)),
            add(p, mul(d, 0.146), (0, 0, -0.51)),
            0.024,
            bronze,
            4,
            4,
        )
    m.lathe(
        p, [(0.188, -0.51), (0.167, -0.565), (0.064, -0.61), (0, -0.74)], brass, 4, 6
    )
    return m


def terrace(m, w, d, t, accent):
    """Flush tile borders and an eight-point rose visible on high crossings."""
    for inset, width, colour, style in [
        (0.21, 0.205, blue, 3),
        (0.42, 0.052, brass, 4),
    ]:
        a, b = w / 2 - inset, d / 2 - inset
        for side in (-1, 1):
            m.box(
                (0, side * b, t - 0.012), (2 * a + width, width, 0.062), colour, style
            )
            m.box(
                (side * a, 0, t - 0.012), (width, 2 * b - width, 0.062), colour, style
            )
    r = min(1.18, min(w, d) * 0.315)
    for i in range(16):
        a = i * tau / 16
        radius = 1 if i % 4 == 0 else (0.78 if i % 2 == 0 else 0.38)
        following = 0.38 if not i % 2 else (1 if (i + 1) % 4 == 0 else 0.78)
        center = (0, 0, t + 0.025)
        m.face(
            [
                center,
                add(center, mul(circle(a), radius * r)),
                add(center, mul(circle(a + tau / 16), following * r)),
            ],
            accent if i % 2 == 0 else tint(accent, 0.76),
            4,
        )
    m.hoop((0, 0, t + 0.017), r * 0.59, 0.028, brass, 4, 24, X, Y, 4)
