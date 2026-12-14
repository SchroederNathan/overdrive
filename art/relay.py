"""Rooftop equipment. See the landing and sightline checks in world/fixtures.

Connection points in local metres. Blender face sets 1 and 2 carry glass
and signal lamps. Both libraries supply their active geometry writer.
"""

from itertools import pairwise
from math import cos, sin, tau

INK, IRON, STEEL, LIP = "1A1C30", "33324A", "616880", "A8A7A3"
COPPER, BRASS, GOLD, HOT = "9F4A26", "CF7936", "FEC757", "FFF7D0"
PARCHMENT, CHALK, RED = "CDB59A", "FFE5BF", "F35629"
PETROL, SEA, GLASS = "1A4454", "29617A", "50D9EF"


def column(k, x, y, lo, hi, radius, color, n=8):
    k.tube((x, y, lo), (x, y, hi), radius, color, n=n)


def dispatch(k):
    k.begin("Relay • Dispatch booth")
    box = k.box
    box(0, 0, -0.015, 8, 6, 0.47, INK, 0.115)
    box(0, 0, 0.31, 7.71, 5.78, 0.22, IRON, 0.071)
    box(0, 0, 0.818, 7.49, 5.69, 1.11, CHALK, 0.114)
    box(0, 0, 1.38, 7.66, 5.81, 0.121, INK, 0.046)

    # A flared ribbon of glass. The rake of the stanchions follows the sill.
    def pane(u, v, z):
        return [(-u, -v, z), (u, -v, z), (u, v, z), (-u, v, z)]

    k.joint = 1
    k.loft([pane(3.74, 2.84, 1.406), pane(3.919, 3.019, 2.611)], SEA)
    k.joint = 0
    for sign in [-1, 1]:
        for dx, dy, count in [(3.72, 2.88, 5), (2.82, 3.78, 4)]:
            side = count == 4
            for i in range(count + 1):
                u = (2 * i / count - 1) * dx

                def pos(z, v, sign=sign, u=u, side=side):
                    return (sign * v, u, z) if side else (u, sign * v, z)

                k.tube(pos(1.39, dy), pos(2.62, dy + 0.171), 0.076, INK, n=4)
                if i not in (0, count):
                    box(
                        *pos(0.803, dy - 0.039),
                        *([0.041, 0.039] if side else [0.039, 0.041]),
                        1.031,
                        PARCHMENT,
                    )
                    for z in (0.43, 1.237):
                        k.tube(pos(z, dy - 0.055), pos(z, dy - 0.011), 0.039, IRON, n=5)
        # Two enamel access doors with lock plates on opposite diagonals.
        x = -2.21 * sign

        def jamb(y, z, w, h, thickness, c, bevel=0, x=x, sign=sign):
            box(x, sign * y, z, w, thickness, h, c, bevel)

        jamb(2.927, 1.372, 1.396, 2.444, 0.272, IRON)
        jamb(3.066, 1.367, 1.231, 2.297, 0.066, PARCHMENT)
        jamb(3.107, 1.387, 1.123, 2.206, 0.034, CHALK)
        jamb(3.132, 1.87, 0.741, 0.786, 0.033, INK)
        k.joint = 1
        jamb(3.158, 1.87, 0.63, 0.671, 0.029, PETROL)
        k.joint = 0
        jamb(3.06, 0.189, 1.339, 0.121, 0.263, STEEL, 0.037)
        for z in [0.39, 1.369, 2.247]:
            box(x - sign * 0.547, sign * 3.135, z, 0.149, 0.057, 0.172, BRASS)
        box(x + sign * 0.424, sign * 3.13, 1.216, 0.131, 0.055, 0.342, IRON)
        box(x + sign * 0.319, sign * 3.163, 1.27, 0.316, 0.053, 0.076, GOLD)
        # Airmail slot, drop shadow, brass lip and two screws.
        for v, z, w, h, paint in [
            (2.88, 0.973, 1.15, 0.314, IRON),
            (2.913, 0.967, 1.061, 0.231, GOLD),
            (2.94, 0.95, 0.89, 0.114, INK),
            (2.976, 1.084, 1.144, 0.073, BRASS),
        ]:
            box(-x, sign * v, z, w, 0.066, h, paint)
        # Double-sided hour dial on the end wall.
        for u, r, col in [
            (3.76, 0.419, IRON),
            (3.813, 0.37, BRASS),
            (3.862, 0.301, HOT),
        ]:
            k.tube(
                (sign * (u - 0.051), 0, 0.804),
                (sign * (u + 0.05), 0, 0.804),
                r,
                col,
                n=12,
            )
        k.tube((sign * 3.941, 0, 0.804), (sign * 3.941, 0.136, 0.945), 0.04, INK, n=5)
    # Keep the familiar vermilion edge readable even from across the yard.
    box(0, 0, 2.546, 7.971, 6.127, 0.134, INK, 0.079)
    box(0, 0, 2.769, 8.3, 6.4, 0.4, RED, 0.141)
    box(0, 0, 2.687, 8.289, 6.395, 0.059, GOLD, 0.078)
    box(0, 0, 2.995, 8.117, 6.22, 0.22, COPPER, 0.114)
    box(0, 0, 3.081, 7.924, 6.04, 0.088, IRON, 0.096)
    # All of the roof hardware except the aerials is flush to the flashing.
    for x, y, w, d, skylight in [
        (-0.28, -0.66, 3.12, 1.77, True),
        (-2.91, 1.994, 1.294, 1.269, False),
    ]:
        box(x, y, 3.13, w, d, 0.017, INK, 0.052)
        box(x, y, 3.143, w - 0.128, d - 0.128, 0.013, LIP, 0.04)
        k.joint = int(skylight)
        box(x, y, 3.151, w - 0.216, d - 0.216, 0.009, SEA if skylight else STEEL, 0.027)
        k.joint = 0
        if skylight:
            for s in [-1, 1]:
                box(x + s * 0.51, y, 3.158, 0.064, d - 0.145, 0.011, IRON)
        else:
            for s in [-1, 1]:
                box(x - 0.507, y + s * 0.35, 3.154, 0.319, 0.149, 0.026, BRASS)
            box(x + 0.314, y, 3.16, 0.073, 0.326, 0.012, INK)
    for i in range(3):
        x, y, z = 2 - i * 0.72, 1.6, 6 + i
        column(k, x, y, 3.104, 3.17, 0.212, INK)
        column(k, x, y, 3.161, 3.49, 0.136, BRASS)
        column(k, x, y, 3.44, z - 0.19, 0.078, STEEL, 6)
        column(k, x, y, 4.26, 4.77, 0.085, HOT, 6)
        column(k, x, y, z - 0.31, z - 0.203, 0.153, INK, 6)
        k.joint = 2
        column(k, x, y, z - 0.21, z + 0.012, 0.134, [GLASS, GOLD, RED][i], 6)
        k.joint = 0
        column(k, x, y, z, z + 0.043, 0.146, IRON, 6)
    k.finish()


def elbow(k, points, r, paint):
    for a, b in pairwise(points):
        k.tube(a, b, r, paint, n=6)


def cistern(k):
    k.begin("17   Relay • Harvest condenser")
    # Each foot spans a corner of the braced stand. The rain barrel is
    # carried by the two cross beams, with the filter box beneath the drain.
    box = k.box
    for s in [-1, 1]:
        box(0, 1.21 * s, 2.24, 3.11, 0.232, 0.25, IRON)
        for t in [-1, 1]:
            x, y = s * 1.23, t * 1.23
            box(x, y, 0.086, 0.546, 0.546, 0.188, IRON, 0.041)
            box(x, y, 1.2, 0.208, 0.208, 2.25, STEEL)
            for z in [0.316, 2.01]:
                box(x, y, z, 0.29, 0.29, 0.31, INK)
            for a, b in [
                ((x, y, 0.33), (-x, y, 2.043)),
                ((x, y, 0.33), (x, -y, 2.043)),
            ]:
                k.tube(a, b, 0.094, IRON, n=4)
    box(0, 0, 2.379, 3.49, 3.49, 0.232, IRON, 0.47)
    box(0, 0, 2.51, 3.53, 3.53, 0.062, LIP, 0.463)
    box(0, 0, 0.154, 1.592, 1.52, 0.312, IRON, 0.091)
    box(0, 0, 0.948, 1.34, 1.32, 1.454, STEEL, 0.094)
    box(0, -0.673, 0.964, 1.07, 0.073, 1.083, INK)
    box(0, -0.722, 0.972, 0.979, 0.063, 0.967, PETROL)
    for z in [0.771, 0.916, 1.061]:
        box(-0.068, -0.771, z, 0.492, 0.048, 0.041, LIP)
    box(0.31, -0.789, 1.077, 0.077, 0.072, 0.297, GOLD)
    column(k, 0, 0, 1.67, 2.29, 0.37, BRASS)
    column(k, 0, 0, 2.523, 2.727, 1.876, INK, 16)

    # 1 tank panels, 2 sight glass, 3 straps, 4 copper cover.
    k.joint = 1
    column(k, 0, 0, 2.682, 8.506, 1.788, "3A6577", 16)
    k.joint = 3
    for z in [2.797, 4.151, 5.502, 6.853, 8.204]:
        column(k, 0, 0, z - 0.106, z + 0.106, 1.851, IRON, 16)
    k.joint = 0
    column(k, 0, 0, 8.409, 8.561, 2.059, INK, 16)
    k.joint = 4
    k.tube((0, 0, 8.527), (0, 0, 9.631), 2.086, COPPER, 0.819, 16)
    column(k, 0, 0, 9.603, 9.761, 0.867, IRON, 16)
    column(k, 0, 0, 9.74, 9.86, 0.822, BRASS, 16)

    # A continuous bypass goes from the sill through the upper strap.
    k.joint = 0
    for sign in [-1, 1]:
        ux, uy = sign * 0.555, -0.832

        def at(r, z, ux=ux, uy=uy):
            return ux * r, uy * r, z

        z = 5.934 if sign < 0 else 7.79
        for a, b, r, p in [(1.682, 1.848, 0.219, IRON), (1.835, 1.932, 0.154, GOLD)]:
            k.tube(at(a, z), at(b, z), r, p, n=8)
        elbow(
            k,
            [at(1.85, z), at(2.013, z), at(2.128, z - 0.112), at(2.128, z - 0.31)],
            0.109,
            BRASS,
        )
        if sign < 0:
            column(k, *at(2.128, 0)[:2], 0.069, z - 0.2, 0.098, BRASS, 6)
            column(k, *at(2.128, 0)[:2], -0.011, 0.213, 0.197, IRON)
            clamps = [0.297, 2.593, 4.141, z - 0.31]
        else:
            k.joint = 2
            column(k, *at(2.128, 0)[:2], 3.053, z - 0.289, 0.139, GLASS)
            k.joint = 0
            elbow(
                k,
                [at(2.128, 3.19), at(2.128, 3.013), at(2.001, 2.887), at(1.69, 2.887)],
                0.115,
                BRASS,
            )
            clamps = [3.194, 5.508, z - 0.321]
        for v in clamps:
            column(k, *at(2.128, 0)[:2], v - 0.069, v + 0.069, 0.177, BRASS)
    for sign in [-1, 1]:
        x = sign * 0.34
        column(k, x, -1.952, 0.068, 8.745, 0.055, STEEL, 5)
        for z in [2.425, 6.832]:
            k.tube((x, -1.956, z), (x, -1.61, z), 0.062, IRON, n=4)
        elbow(
            k, [(x, -1.952, 8.699), (x, -1.853, 8.81), (x, -1.57, 8.834)], 0.062, IRON
        )
    for i in range(21):
        box(
            0,
            -1.957,
            0.318 + i * 0.406,
            0.752,
            0.103,
            0.058,
            BRASS if i % 5 == 0 else LIP,
        )
    k.finish()


def chimney(k):
    k.begin("Relay • Furnace light")
    box = k.box
    column(k, 0, 0, -0.033, 0.224, 2.41, IRON, 16)
    column(k, 0, 0, 0.219, 3.167, 2.174, COPPER, 16)
    k.tube((0, 0, 3.087), (0, 0, 3.902), 2.181, COPPER, 1.839, 16)
    # Gussets around the footing and radial teeth around the crown.
    for j in range(12):
        a = j * tau / 12
        u, v = cos(a), sin(a)
        box(1.727 * u, 1.727 * v, 21.014, 0.397, 0.296, 0.679, STEEL, 0.042, turn=a)
        if j != 9:
            k.tube(
                (2.344 * u, 2.344 * v, 0.226),
                (2.129 * u, 2.129 * v, 1.26),
                0.126,
                IRON,
                0.059,
                4,
            )
    column(k, 0, 0, 1.194, 1.306, 2.201, IRON, 16)

    # Gasket, arched door and latch. A single profile avoids a straight
    # horizontal line across the curved top of the frame.
    for r, y, tint in [
        (0.928, 2.019, INK),
        (0.826, 2.103, BRASS),
        (0.721, 2.155, STEEL),
    ]:
        outline = [(-r, 0.187), (r, 0.187)]
        outline.extend(
            (cos(i * tau / 16) * r, 1.997 + sin(i * tau / 16) * r) for i in range(9)
        )
        k.loft([[(x, -q, z) for x, z in outline] for q in [y, y + 0.169]], tint)
    for s in [-1, 1]:
        for z in [0.727, 1.861]:
            box(0.691 * s, -2.341, z, 0.471, 0.114, 0.163, BRASS, 0.031)
            k.wheel(0.527 * s, -2.406, z, 0.051, 0.057, INK, 6)
    for r, x, tint in [
        (0.643, 2.151, IRON),
        (0.521, 2.232, BRASS),
        (0.422, 2.313, HOT),
    ]:
        k.tube((x - 0.191, 0, 2.034), (x + 0.074, 0, 2.034), r, tint, n=12)
    k.tube((2.401, 0, 2.034), (2.401, 0.203, 2.244), 0.055, INK, n=5)

    # 1 rolled sleeve, 2 hot perforations, 3 riveted hoops, 4 top grille.
    k.joint = 1
    k.tube((0, 0, 3.77), (0, 0, 19.44), 1.868, "D57645", 1.456, 16)
    k.joint = 3
    for z, r, h in [
        (3.88, 1.962, 0.427),
        (14.822, 1.712, 0.489),
        (19.2, 1.606, 0.369),
        (21.023, 1.741, 0.813),
    ]:
        column(k, 0, 0, z - h * 0.5, z + h * 0.5, r, IRON, 16)
    k.joint = 2
    column(k, 0, 0, 19.368, 20.667, 1.439, "FFA84E", 16)
    k.joint = 4
    column(k, 0, 0, 21.426, 22.22, 1.508, BRASS, 16)
    k.joint = 0
    # The conduit crosses the reducing collar outside the jacket.
    elbow(
        k,
        [
            (0, 2.06, 1.864),
            (0, 2.353, 1.864),
            (0, 2.356, 2.97),
            (0, 2.084, 3.997),
            (0, 1.823, 16.319),
            (0, 1.695, 16.452),
            (0, 1.4, 16.462),
        ],
        0.107,
        BRASS,
    )
    for y, z in [
        (2.348, 2.26),
        (2.084, 4.01),
        (1.995, 8.279),
        (1.88, 13.623),
        (1.831, 16.125),
    ]:
        column(k, 0, y, z - 0.093, z + 0.093, 0.168, IRON)
    for z in [7.32, 11.8]:
        k.tube((1.51, 0, z), (2.208, 0, z + 0.406), 0.259, BRASS, n=8)
        k.tube((2.067, 0, z + 0.318), (2.266, 0, z + 0.444), 0.293, IRON, n=8)
        k.tube((2.21, 0, z + 0.406), (2.278, 0, z + 0.454), 0.195, INK, n=8)
    k.finish()
