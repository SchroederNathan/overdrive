"""Small models for repeated decoration beyond the playable foreground.

Only the base scene supplies transforms, collision surfaces and baked lighting.
The table names metres from the model origin at a scale of one.
"""

import struct

from form import *
from festival import house


def front(m, x, y, z, w, h, c, kind=0):
    m.face(
        [
            (x + u * w, y, z + v * h)
            for u, v in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
        ],
        c,
        kind,
    )


def window(m):
    front(m, 0, -0.10, 0.72, 1.15, 1.44, ink, 5)
    for side in [-1, 1]:
        front(m, side * 0.59, -0.14, 0.70, 0.12, 1.40, ivory)
        front(m, side * 0.77, -0.09, 0.72, 0.25, 1.31, teal, 6)
    for z in [0.68, 1.36]:
        front(m, 0, -0.15, z, 1.1, 0.052, brass, 4)
    front(m, 0, -0.16, 0.73, 0.055, 1.35, stone)
    m.box((0, -0.12, 0.01), (1.58, 0.45, 0.16), light)
    for i in range(8):
        a, b = i * pi / 8, (i + 1) * pi / 8

        def arc(t, r):
            return ((0.55 + r) * cos(t), -0.14, 1.4 + (0.47 + r) * sin(t))

        m.face([arc(a, 0), arc(b, 0), arc(b, 0.12), arc(a, 0.12)], ivory)
        m.face([(0, -0.14, 1.4), arc(a, 0), arc(b, 0)], ink, 5)


def lantern(m):
    m.beam((0, 0, 0.25), (0, -0.79, 0.25), 0.051, teal, 4, 4)
    m.beam((0, 0, -0.12), (0, -0.51, 0.25), 0.036, bronze, 4, 3, False)
    p = (0, -0.68, 0)
    m.lathe(p, [(0.033, 0.25), (0.033, 0.09), (0.26, -0.10)], teal, 4, 6)
    m.lathe(p, [(0.196, -0.10), (0.14, -0.51)], 0xFFDC8C, 9, 6)
    m.lathe(p, [(0.188, -0.51), (0, -0.74)], brass, 4, 6)


def dome(m):
    origin = (0, 0, 0)
    m.lathe(origin, [(2, 0), (2, 0.21), (1.92, 0.25)], teal, 4, 16)
    m.lathe(origin, [(1.92, 0.25), (1.92, 1.65)], aqua, 5, 16)
    m.lathe(origin, [(2, 1.55), (2, 1.77), (1.88, 1.8)], brass, 4, 16)
    m.lathe(
        origin,
        [(1.9 * cos(i * pi / 8), 1.65 + 1.71 * sin(i * pi / 8)) for i in range(5)],
        0x32B9BF,
        5,
        16,
    )
    m.lathe(origin, [(0.43, 3.30), (0.19, 3.60), (0.16, 3.86), (0, 4.36)], brass, 4, 8)
    for j in range(16):
        a = j * tau / 16
        edges = [mul(circle(a + d), 1.934) for d in [-0.034, 0.034]]
        m.face(
            [
                add(p, (0, 0, h))
                for p, h in zip(edges + edges[::-1], [0.21, 0.21, 1.65, 1.65])
            ],
            teal,
            4,
        )


def ring(m):
    m.hoop((0, 0, 0), 0.35, 0.127, coal, 4, 10, section=3)
    m.hoop((0, 0, 0), 0.33, 0.064, gilt, 18, 10, Y, Z, section=3)
    m.jewel((0, 0, 0), (0.206, 0.206, 0.225), 0xFFF197, 9, 6)
    for x in [-0.46, 0.46]:
        m.box((x, 0, 0), (0.15, 0.38, 0.46), brass, 4)


def palm(m):
    def at(h):
        return (h * h * 0.022, 0, h)

    for j in range(4):
        m.beam(at(j * 1.44), at((j + 1) * 1.44), 0.26 - j * 0.023, oak, 6, 6, False)
    for j in range(12):
        d, side = circle(j * 2.4), circle(j * 2.4 + pi / 2)

        def leaf(f, a):
            height = 1.75 - (j % 3) * 0.67
            return add(
                at(5.68),
                mul(d, f * 3.13),
                mul(side, a * 0.49 * sin(pi * f)),
                (0, 0, 3.1 * f * (1 - f) + f * height - 1.43 * f * f),
            )

        for n in range(5):
            f, t = n / 5, (n + 1) / 5
            m.face(
                [leaf(f, -1), leaf(t, -1), leaf(t, 1), leaf(f, 1)],
                [0x4C922B, 0x84AF26, green, 0x14804C][(j + n) % 4],
                8,
            )


def roses(m):
    for j in range(7):
        x = j * 0.30 - 0.9
        z = 0.15 + 0.11 * sin(j * 4.1)
        m.jewel((x, 0, z), (0.41, 0.39, 0.38), green if j % 3 else pine, 8, 4)
        for side in [-1, 1]:
            m.jewel(
                (x + 0.1 * side, -0.24, z + 0.16 * side),
                (0.18, 0.16, 0.19),
                [pink, 0xB92363, 0xFF7190][(j + side) % 3],
                8,
                3,
            )
        if j % 2 == 0:
            m.jewel((x, -0.22, -0.20), (0.14, 0.13, 0.34), green, 8, 3)


def urn(m):
    m.lathe((0, 0, 0), [(0.33, 0), (0.56, 0.50), (0.44, 1), (0, 1)], blue, 3, 8)
    m.lathe((0, 0, 0), [(0.46, 0.91), (0.46, 1)], gilt, 4, 8)
    for i in range(7):
        h = 1.43 + 0.26 * sin(1.34 * i)
        p = mul(circle(i * 2.4), 0.48)
        m.jewel(add(p, (0, 0, h)), (0.4, 0.4, 0.49), green, 8, 4)
        m.jewel(add(p, (0, 0, h + 0.27)), (0.35, 0.35, 0.19), pink, 8, 4)


MODELS = {
    "Arcaded shutter": (18, window),
    "Lantern • pierced copper": (15, lantern),
    "Conservatory • copper lantern": (26, dome),
    "Tow ring • amber": (19, ring),
    "Date palm • slotted fronds": (26, palm),
    "Rose arch": (22, roses),
    "Iris • painted urn": (21, urn),
}


def encode(parts):
    blob = bytearray()
    for i, part in enumerate(parts):
        if part.name not in MODELS and not part.name.startswith("Old town •"):
            continue
        m = Mesh(part.name, register=False)
        if part.name.startswith("Old town •"):
            distance = 27
            house(m, int(part.name[-1]), part.vertices[0][4], flat=True)
        else:
            distance, draw = MODELS[part.name]
            draw(m)
        blob.extend(struct.pack("<4H", i, distance, len(m.vertices), len(m.index)))
        for x, y, z, kind, color in m.vertices:
            blob.extend(struct.pack("<hhhBBI", x, y, z, kind, part.fade, color))
        blob.extend(struct.pack(f"<{len(m.index)}H", *m.index))
    return blob
