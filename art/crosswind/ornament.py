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
    m = Mesh("Parade • " + ("azure" if surf else "scarlet"))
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
