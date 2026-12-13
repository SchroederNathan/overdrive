"""Courier weather instruments, assembled by frontier.py at model 59."""

from math import cos, sin, tau

from mathutils import Vector as V

UP = V((0, 0, 1))
GOLD, BRASS, SHADE, GLINT = "FBB93F", "BF672A", "75402A", "FFE08A"
INK, STEEL, MILK, SEA, BLUE = "22243B", "526276", "FFF3CE", "389F99", "116473"


def mast(k):
    k.begin("Courier • wind report")
    # The pole, pennant and spinning cups keep the same contour at every distance.
    for z0, z1, r, t, c in [
        (-0.51, 0.09, 0.318, 0.32, INK),
        (0.074, 0.187, 0.32, 0.314, GOLD),
        (0.18, 1.13, 0.265, 0.241, BLUE),
        (1.09, 1.23, 0.304, 0.304, SEA),
        (1.21, 1.38, 0.224, 0.144, INK),
        (1.356, 1.433, 0.164, 0.162, BRASS),
        (1.39, 4.49, 0.138, 0.078, "C8A26E"),
        (4.36, 4.56, 0.191, 0.18, BRASS),
        (4.54, 6.94, 0.087, 0.064, STEEL),
        (5.59, 5.76, 0.124, 0.124, GOLD),
        (6.75, 6.97, 0.122, 0.122, GOLD),
        (6.96, 7.58, 0.044, 0.045, INK),
        (7.55, 7.74, 0.092, 0.003, GLINT),
    ]:
        k.tube(UP * z0, UP * z1, r, c, t, n=8)
    for x, y in ((-0.864, 0), (0.864, 0), (0, 0.612)):
        eye = V((x, y, 0.081))
        collar = UP * 4.45 + V((x, y, 0)) * 0.132
        k.tube(eye, collar, 0.031, INK, n=4)
        k.box(x, y, -0.117, 0.286, 0.267, 0.326, STEEL, 0.04)
        k.joint = 3
        k.box(x, y, 0.061, 0.292, 0.276, 0.076, BRASS, 0.045)
        k.tube(eye, eye.lerp(collar, 0.116), 0.051, GOLD, n=6)
        k.tube(eye.lerp(collar, 0.064), eye.lerp(collar, 0.091), 0.072, SEA, n=6)
        k.tube(eye.lerp(collar, 0.955), collar, 0.051, SHADE, n=5)
        k.joint = 0
    streamer(k)
    wind_cups(k)
    fittings(k)
    k.finish()


def streamer(k):
    # A single cut piece. Use shared edges to ink just the piping and
    # tails, with a swallowtail cutout in the final two columns.
    k.joint = 1
    cols = [0.042, 0.16, 0.504, 0.87, 1.173, 1.52, 1.85, 2.06, 2.63]
    inset = [0, 0.096, 0.5, 0.904, 1.0]
    pts = []
    for i, u in enumerate(cols):
        for j, t in enumerate(inset):
            x = u
            if i == len(cols) - 1 and j == 2:
                x -= 0.53
            if i == 3:
                x += 0.161 * sin(t * 3.14)
            q = x * 0.37
            pts.append(
                (
                    x,
                    0.195 * sin(4.19 * x) * q,
                    6.835
                    - 0.37 * q
                    - 0.16 * q * sin(3.82 * x)
                    - t * (1.151 - 0.36 * q),
                )
            )
    # Primary, light insert, and binding are recoloured by district.
    n = len(inset)
    faces = []
    paints = []
    for i in range(len(cols) - 1):
        for j in range(n - 1):
            a = i * n + j
            faces.append((a, a + 1, a + n + 1, a + n))
            colour = "FFF3CE" if i >= 3 else "DF432C"
            if j in (0, 3) or not i:
                colour = "BC3025"
            paints.append(colour)
    # Two-sided cloth against the sky. Keep the face boundaries exposed.
    k.solid(pts, faces, paints)


def wind_cups(k):
    k.joint = 2
    hub = UP * 7.316
    k.tube(hub - UP * 0.135, hub + UP * 0.135, 0.124, GOLD, n=7)
    for j in range(3):
        a = j * tau / 3
        d = V((cos(a), sin(a), 0))
        face = UP.cross(d)
        center = hub + d * 0.584
        k.tube(hub, center, 0.036, BRASS, n=5)
        # A hollow spun cup, rolled rim and shaded hollow, all one shell.
        sides = 7
        rim = [
            d * cos(tau * i / sides) - UP * sin(tau * i / sides) for i in range(sides)
        ]
        rows = [
            [center + face * z + v * r for v in rim]
            for z, r in [
                (-0.167, 0.064),
                (-0.106, 0.151),
                (0.026, 0.186),
                (0.025, 0.149),
                (-0.093, 0.064),
            ]
        ]
        k.loft(
            rows,
            [BRASS] * sides
            + [GOLD] * sides
            + [GLINT] * sides
            + [SHADE] * sides
            + [GLINT, INK],
        )


def fittings(k):
    k.joint = 3
    # Hoist wheel, pressure gauge, cable keep and collars.
    for z, r, h, c in [
        (0.243, 0.269, 0.048, SEA),
        (0.904, 0.259, 0.051, SEA),
        (1.058, 0.285, 0.034, INK),
        (1.24, 0.293, 0.052, GOLD),
        (2.69, 0.146, 0.096, STEEL),
        (2.738, 0.144, 0.026, GLINT),
        (4.338, 0.167, 0.079, GOLD),
    ]:
        k.tube(UP * (z - h * 0.5), UP * (z + h * 0.5), r, c, n=10)
    for j in range(7):
        a = tau * j / 7
        p = V((0.255 * cos(a), 0.255 * sin(a), 1.26))
        k.tube(p, p + UP * 0.044, 0.03, INK, n=5)
    k.wheel(0, -0.262, 0.453, 0.182, 0.116, INK)
    k.wheel(0, -0.335, 0.453, 0.165, 0.049, GOLD)
    k.wheel(0, -0.363, 0.453, 0.137, 0.021, MILK)
    for j in range(7):
        a = 2.42 - j * 0.281
        k.tube(
            (0.072 * cos(a), -0.378, 0.453 + 0.072 * sin(a)),
            (0.116 * cos(a), -0.378, 0.453 + 0.116 * sin(a)),
            0.009,
            INK if j < 5 else "D24529",
            n=4,
        )
    p = V((0, -0.385, 0.453))
    k.tube(p, p + V((0.063, 0, 0.061)), 0.013, INK, n=4)
    k.wheel(0, -0.39, 0.453, 0.023, 0.03, BRASS, n=6)
    k.wheel(0, -0.25, 0.862, 0.176, 0.173, SEA)
    k.wheel(0, -0.374, 0.862, 0.078, 0.199, BRASS, n=8)
    k.wheel(0, -0.48, 0.862, 0.064, 0.047, GLINT, n=6)
    k.arc(0, -0.43, 0.862, 0.234, 0.034, SEA, n=12)
    for j in range(4):
        a = tau * (j + 0.5) / 4
        p = V((0, -0.43, 0.862))
        q = p + V((0.235 * cos(a), 0, 0.235 * sin(a)))
        k.tube(p, q, 0.026, BLUE, n=5)
        if j == 2:
            k.tube(q, q - V((0, 0.139, 0)), 0.044, GOLD, n=6)
    for side in [-1, 1]:
        k.box(0.269 * side, 0.024, 0.683, 0.097, 0.138, 0.64, SHADE, 0.019)
        for v in [-1, 1]:
            k.box(
                0.344 * side, 0.024, 0.683 + v * 0.301, 0.22, 0.162, 0.078, GOLD, 0.026
            )
        for x in [0.32, 0.38]:
            for v in [-1, 1]:
                k.tube(
                    (side * x, v * 0.092, 0.402),
                    (side * x, v * 0.092, 0.964),
                    0.038,
                    INK,
                    n=5,
                )
