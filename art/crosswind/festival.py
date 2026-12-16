"""A moving cableway, strings of bunting, gulls and the hillside beyond the basin."""

from form import *


def cabin():
    m = Mesh("Harbor line • passenger cabin", fade=3.5)

    # All of the cabin's local surfaces translate along the cable in the vertex shader.
    def box(p, s, c):
        m.box(p, s, c, 12)

    def rod(a, b, r, c):
        m.beam(a, b, r, c, 12, 8)

    box((0, 0, 0.63), (2.52, 4.08, 1.27), blue)
    box((0, 0, 1.22), (2.62, 4.18, 0.135), gilt)
    box((0, 0, 2.98), (2.65, 4.26, 0.29), yellow)
    box((0, 0, 3.18), (2.24, 3.9, 0.18), orange)
    box((0, 0, 2.06), (2.28, 3.88, 1.57), teal)
    for s in [-1, 1]:
        box((0, 2.04 * s, 0.31), (2.54, 0.16, 0.19), brass)
        for x in [-1.13, 0, 1.13]:
            box((x, s * 1.95, 2.06), (0.12, 0.18, 1.74), light)
        for y in [-1.91, -0.7, 0.7, 1.91]:
            box((s * 1.15, y, 2.06), (0.17, 0.14, 1.74), yellow)
        for r in [-1, 1]:
            rod((0.84 * r, 2.0 * s, 0.73), (0.84 * r, 2.16 * s, 0.73), 0.15, gilt)
        rod((0, 1.13 * s, 3.25), (0, 0, 4.92), 0.105, ink)
        rod((-0.23, 0.42 * s, 4.9), (0.23, 0.42 * s, 4.9), 0.21, brass)
    rod((0, -1.0, 4.74), (0, 1.0, 4.74), 0.11, teal)
    return m


def bunting(m, a, b, sag):
    span = add(b, mul(a, -1))
    count = max(4, int(sqrt(sum(x * x for x in span)) / 1.16))

    def point(f):
        return add(a, mul(span, f), (0, 0, -sag * 4 * f * (1 - f)))

    m.curve([point(i / 12) for i in range(13)], 0.032, bronze, 0, 4)
    for i in range(count):
        l, r = point((i + 0.14) / count), point((i + 0.86) / count)
        tip = add(point((i + 0.5) / count), (0, 0, -0.63))
        c = (red, light, blue, teal, yellow)[i % 5]
        m.face([l, r, add(r, (0, 0, -0.98)), tip, add(l, (0, 0, -0.98))], c, 7)
        center = add(point((i + 0.5) / count), (0, 0, -0.32))
        m.jewel(center, (0.14, 0.04, 0.17), ivory, 7, 4)


def house(m, j, c, flat=False):
    def panel(p, size, color, kind=0):
        if flat:
            x, y, z = p
            w, d, h = size
            m.face(
                [
                    (x + a * w, y - d / 2, z + b * h)
                    for a, b in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
                ],
                color,
                kind,
            )
        else:
            m.box(p, size, color, kind)

    m.box((0, 0, 3), (5, 5, 6), c, 1)
    m.box((0, 0, 6.03), (5.4, 5.44, 0.36), sand)
    for side in [-1, 1]:
        m.face(
            [
                (-2.84, 2.85 * side, 6.22),
                (2.84, 2.85 * side, 6.22),
                (2.84, 0, 7.5),
                (-2.84, 0, 7.5),
            ],
            0xB54C27,
            17,
        )
        m.face(
            [
                (2.53 * side, -2.85, 6.22),
                (2.53 * side, 2.85, 6.22),
                (2.53 * side, 0, 7.5),
            ],
            c,
        )
    for x in [-1.34, 1.34]:
        for z in [1.4, 4.3]:
            panel((x, -2.51, z), (0.98, 0.14, 1.57), teal if j % 2 else ink, 5)
            panel((x, -2.68, z - 0.86), (1.52, 0.46, 0.18), ivory)
            panel((x, -2.60, z + 0.9), (1.41, 0.42, 0.12), red)
    m.box((1.5, 0.5, 7), (0.61, 0.73, 1.98), c, 1)


def town(dome):
    roads = Mesh("Orchard • signal cables", fade=1.4).at()
    gondola = cabin()
    for x, z in [(-17.5, 16.8), (32.0, 14.0)]:
        for dx in [-0.22, 0.22]:
            roads.beam((x + dx, -67, z), (x + dx, 67, z), 0.047, ink, 0, 5)
        gondola.at(x, 0, z - 4.92)
    # Some pins mount on stanchions. The others are carried by the main spans.
    for x in [-17.5, 17.5]:
        roads.beam((x * 0.903, 0, 8.7), (x * 0.58, 0, 10.6), 0.06, bronze, 0)
    for sign in [-1, 1]:
        for x in [-17.5, 17.5]:
            roads.beam((x, sign * 14.3, 10), (x, sign * 36.6, 9.0), 0.056, teal, 4)
            roads.beam(
                (x, sign * 14.3, 10), (x * 0.54, sign * 18.8, 7.8), 0.071, teal, 4
            )
            roads.beam((x, sign * 36.6, 9.0), (x * 1.6, sign * 39, 11.0), 0.07, teal, 4)
            roads.beam((x, sign * 14.3, 10.0), (x * 0.903, 0, 8.7), 0.045, bronze, 0)
        for y, z in [(11.4, 8.8), (25.1, 8.5), (36.9, 9.0)]:
            for x in [-1.0, 1.0]:
                end = (
                    x * 17.5,
                    sign * (14.3 if y < 20 else 36.6),
                    10.0 if y < 20 else 9.0,
                )
                if y == 25.1:
                    end = (x * 11.5, sign * 27.4, 5.7)
                bunting(roads, (0, sign * y, z), end, 1.22)
        for x in [-1, 1]:
            bunting(
                roads, (x * 9, sign * 2.0, 12.0), (x * 10.0, sign * 18.1, 8.1), 1.29
            )
            bunting(
                roads, (x * 13.0, sign * 29.0, 5.6), (x * 27.0, sign * 22.0, 7.3), 1.42
            )
    gull = Mesh("Swifts • sea flock")
    for i in range(9):
        x, y, z = rng.uniform(-9, 9), rng.uniform(-6, 6), rng.uniform(-2.6, 2.6)
        for s in [-1, 1]:
            gull.face(
                [
                    (x, y, z),
                    (x + 0.49 * s, y + 0.18, z + 0.28),
                    (x + 0.92 * s, y + 0.06, z + 0.19),
                    (x + 0.56 * s, y - 0.1, z + 0.23),
                    (x, y - 0.26, z),
                ],
                ivory,
                16,
            )
    gull.at(3, -3, 18)
    hills = Mesh("Sea cliff • limestone").at()
    homes = []
    for j, c in enumerate([ivory, 0xE48866, 0xE8C27E, 0x6BBAB5, 0xF6C79E, 0xFDF1AD]):
        m = Mesh(f"Old town • {j}")
        house(m, j, c)
        homes.append(m)
    for i in range(65):
        a = i * tau / 65
        x, y = cos(a), sin(a)
        dist = 43.0 + 11.0 * abs(y) + rng.uniform(0, 6.0)
        h = 4.0 + 5.0 * sin(a * 3) + 3.0 * cos(a * 5)
        for j in range(4):
            t = dist + j * 6.5
            high = h + j * (2.2 + 2.1 * y * y) + rng.uniform(-2, 2)
            high = max(0.2, high)
            if x < -0.61 and j < 2:
                continue
            k = (x * t, y * t)
            hills.lathe(
                (*k, -3.4),
                [(6.0, 0), (5.0, high * 0.8 + 2), (3.94, high + 4.1), (0, high + 4.14)],
                rng.choice([0xC48664, 0xBC816B, 0xB48B79, 0x8B7870]),
                0,
                7,
            )
            size = rng.uniform(0.80, 1.47)
            rng.choice(homes).at(*k, high + 0.34, a - pi / 2, size)
            if (i + j * 3) % 17 == 0:
                dome.at(*k, high + size * 6.85, 0, 1.6 * size)
    # Near tenements, with windows facing the playable deck.
    for s in [-1, 1]:
        for j in range(9):
            x = (j - 4) * 6.8
            rng.choice(homes).at(x, s * 43.8, -0.6, 0 if s > 0 else pi, 1.43)
            if j % 3 == 1:
                dome.at(x, s * 43.8, 9.0, 0, 1.36)
            if j % 4 != 2:
                rng.choice(homes).at(31.0, x * 1.4, -0.7, -pi / 2, 1.63)


def regatta():
    """Lateen sails on the western water beyond the garden roofs."""
    boat = Mesh("Regatta • lateen")
    ring = [
        (0, -4.63),
        (1.17, -1.25),
        (1.23, 1.15),
        (0.82, 3.5),
        (-0.82, 3.5),
        (-1.23, 1.15),
        (-1.17, -1.25),
    ]
    old = None
    for h, s, c in [
        (-0.46, 0.58, ink),
        (0.4, 0.94, blue),
        (0.62, 1.0, ivory),
        (0.81, 1.02, red),
    ]:
        hull = [(s * x, s * y, h + 0.018 * y**2) for x, y in ring]
        if old:
            boat.wrap(old, hull, c, 27)
        old = hull
    boat.face(old, oak, 27)
    boat.beam((0, 0, 0), (0, 0, 9), 0.092, bronze, 27)
    boat.beam((0, -3.38, 1.04), (0, 2.85, 9.34), 0.074, oak, 27)
    for j in range(10):

        def sail(i, t):
            u = i / 10
            return (
                1.05 * sin(t * pi) * sin(u * pi),
                -3.38 + 6.23 * u,
                1.04 + 8.3 * u * (1 - t) + u * 0.55 * t,
            )

        for q in range(5):
            boat.face(
                [
                    sail(j, q / 5),
                    sail(j + 1, q / 5),
                    sail(j + 1, (q + 1) / 5),
                    sail(j, (q + 1) / 5),
                ],
                0xFCA531 if j in (1, 7, 8) else ivory,
                27,
            )
    for x, y, a, s in [
        (-37, -19, -0.72, 1.14),
        (-43, 6, 0.54, 1.46),
        (-36, 23, 0.32, 0.92),
    ]:
        boat.at(x, y, -2.26, a, s)
