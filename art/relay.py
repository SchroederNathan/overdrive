"""Rooftop equipment. See the landing and sightline checks in world/fixtures.

Connection points in local metres. Blender face sets 1 and 2 carry glass
and signal lamps. Both libraries supply their active geometry writer.
"""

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

                def pos(z, v):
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

        def jamb(y, z, w, h, thickness, c, bevel=0):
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
