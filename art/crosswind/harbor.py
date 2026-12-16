"""Festival routes, transit, skyline and playable building facades."""

from form import *
from monument import arch, dome
from garden import vine, planter, palm, crate, stall, umbrella
from ornament import conservatory, lantern, mural, pennant, terrace


def window():
    m = Mesh("Arcaded shutter")
    m.box((0, 0, 0.72), (1.15, 0.1, 1.44), teal, 4)
    m.box((0, -0.07, 0.79), (0.92, 0.04, 1.26), ink, 5)
    for side in [-1, 1]:
        m.box((side * 0.59, -0.066, 0.7), (0.12, 0.15, 1.4), ivory)
        for j in range(6):
            m.box(
                (side * 0.77, -0.03, 0.17 + j * 0.217),
                (0.25, 0.11, 0.192),
                0x297573 if j % 2 else teal,
                6,
            )
    for z in [0.68, 1.36]:
        m.box((0, -0.115, z), (1.1, 0.07, 0.052), brass, 4)
    m.box((0, -0.11, 0.73), (0.055, 0.08, 1.35), stone)
    m.box((0, -0.12, 0.01), (1.58, 0.45, 0.16), light)
    arch(m, 0, -0.14, 1.4, 1.1, 0.47, 0.12, 0.24, ivory, 0, 9)
    m.face(
        [(0, 0, 1.4)]
        + [
            (0.57 * cos(i * pi / 12), 0, 1.4 + 0.5 * sin(i * pi / 12))
            for i in range(13)
        ],
        ink,
        5,
    )
    return m


def gate():
    m = Mesh("Cobalt • mosaic surround")
    for x in [-1.13, 1.13]:
        m.box((x, 0, 1.07), (0.4, 0.36, 2.14), ivory)
        m.box((x, -0.19, 1.07), (0.23, 0.08, 2.0), blue, 3)
        for z in [0.17, 2.1]:
            m.box((x, -0.05, z), (0.55, 0.56, 0.21), stone)
    arch(m, 0, -0.24, 2.13, 1.91, 0.95, 0.32, 0.4, blue, 3)
    for i in range(10):
        a, b = pi * i / 10, pi * (i + 1) / 10
        m.face(
            [
                (0, 0, 2.13),
                (0.97 * cos(a), 0, 2.13 + 0.97 * sin(a)),
                (0.97 * cos(b), 0, 2.13 + 0.97 * sin(b)),
            ],
            teal,
            6,
        )
    m.box((0, 0, 1.07), (1.95, 0.14, 2.15), teal, 6)
    for x in [-0.14, 0.14]:
        m.hoop((x, -0.12, 1.06), 0.09, 0.026, brass, 4, 9)
    return m


def cleat():
    m = Mesh("Tow ring • amber", fade=0.85)
    m.hoop((0, 0, 0), 0.35, 0.12, coal, 4, 12)
    m.hoop((0, 0, 0), 0.339, 0.083, brass, 18, 12)
    m.hoop((0, 0, 0), 0.33, 0.057, gilt, 18, 12, Y, Z)
    m.jewel((0, 0, 0), (0.206, 0.206, 0.225), 0xFFF197, 9, 6)
    for x in [-0.46, 0.46]:
        m.box((x, 0, 0), (0.15, 0.38, 0.46), brass, 4)
        m.beam((x, -0.22, 0), (x, 0.22, 0), 0.074, teal, 4)
    return m


def pad(lift):
    m = Mesh("Updraft" if lift else "Speedway")
    m.box((0, 0, 0.018), (2.9, 3.11, 0.06), teal, 4)
    color = aqua if lift else yellow
    for x in [-1.34, 1.34]:
        m.box((x, 0, 0.057), (0.14, 3.04, 0.067), color, 9)
    for j in range(3):
        y = (j - 1) * 0.86
        for side in [-1, 1]:
            m.face(
                [
                    (0, y + 0.41, 0.059),
                    (side * 1.04, y - 0.09, 0.059),
                    (side * 1.04, y - 0.4, 0.059),
                    (0, y + 0.10, 0.059),
                ],
                color,
                14 if lift else 15,
            )
    if lift:
        for i in range(5):
            m.hoop((0, 0, 0.19 + i * 0.26), 1.22, 0.014, aqua, 14, 28, X, Y, 3)
    return m


def city(plan, pins, lifts, strips):
    arches = gate()
    lights = lantern()
    bays = [conservatory(i) for i in range(2)]
    windows = window()
    lamp = cleat()
    launch = pad(True)
    boost = pad(False)
    flowers = vine()
    urn = planter()
    canopy = palm()
    cargo = crate()
    stands = [stall(c) for c in [red, yellow]]
    shadecloth = umbrella()
    greenhouse = dome()
    murals = [mural(i) for i in range(4)]
    banners = [pennant(False), pennant(True)]
    # General objects face south. On the north bank they rotate with their wall.
    for x, y, z in pins:
        lamp.at(x, y, z, pi / 2 if abs(x) > 10 and abs(y) < 5 else 0)
    for x, y in lifts:
        launch.at(x, y, 0, pi if y > 0 else 0)
    for x, y in strips:
        boost.at(x, y, 0, pi if y > 0 else 0)
    plaza = Mesh("Paving • limestone quay").at()
    plaza.box((0, 0, -0.81), (53, 79, 1.62), 0xE4BC85, 2)
    plaza.box((0, 0, -2.4), (205, 205, 0.12), 0x2395AF, 10)
    for x in [-24.8, -12.86, -3.25, 3.25, 12.86, 24.8]:
        plaza.box((x, 0, 0.009), (0.22, 78, 0.02), blue, 3)
        for d in [-0.2, 0.2]:
            plaza.box((x + d, 0, 0.011), (0.066, 78, 0.02), brass, 4)
    for y in [-25.2, -13, 13, 25.2]:
        plaza.box((0, y, 0.02), (52, 0.24, 0.025), blue, 3)
    for r, w, c in [(2.42, 0.18, blue), (2.7, 0.06, brass), (3.07, 0.09, teal)]:
        plaza.hoop((0, 0, 0.015), r, w, c, 3, 52, X, Y, 4)
    for i in range(16):
        n = circle(i * pi / 8)
        q = circle(i * pi / 8 + pi / 2)
        plaza.face(
            [add(mul(n, 0.75), mul(q, d), (0.0, 0.0, 0.03)) for d in [-0.16, 0.16]]
            + [add(mul(n, 2.1 if i % 2 else 1.64), (0, 0, 0.03))],
            teal if i % 2 else brass,
            0,
        )

    for idx, (l, r, s, n, b, t, kind) in enumerate(plan):
        w, d = r - l, n - s
        x, y = (l + r) / 2, (s + n) / 2
        m = Mesh(f"Quay {idx:02d} • {kind}").at(x, y)
        if kind == 4:
            # Slope under the treads matches the collision surface within 8 cm.
            for j in range(32):
                height = t * (1 - (j + 0.5) / 32)
                cy = (1 if y > 0 else -1) * ((j + 0.5) * d / 32 - d / 2)
                m.box(
                    (0, cy, height / 2),
                    (w, d / 32 + 0.008, height),
                    stone if j % 2 else 0xF6D69D,
                    1,
                )
                for side in [-1, 1]:
                    m.box(
                        (side * (w / 2 - 0.13), cy, height + 0.05),
                        (0.22, d / 32 + 0.014, 0.1),
                        blue,
                        3,
                    )
            # Inlaid stone courses on the outer and inner stair cheeks.
            for side in [-1, 1]:
                u = side * (w / 2 + 0.013)
                direction = 1 if y > 0 else -1
                start = (u, -direction * d / 2, t - 0.24)
                end = (u, direction * (d / 2 - 0.47), 0.02)
                m.beam(start, end, 0.088, brass, 4, 6)
                for h in [0.23, 0.41, 1.16]:
                    span = d - (h + 0.14) * 2
                    m.box(
                        (u, direction * (span - d) / 2, h),
                        (0.067, span, 0.12 if h < 1 else 0.20),
                        blue if h != 0.41 else ivory,
                        3 if h != 0.41 else 0,
                    )
                for j in range(4):
                    cy = direction * (-3.94 + j * 1.48)
                    z = (d / 2 - cy * direction) * 0.5
                    for dz, c in [(0.08, blue), (0.22, teal)]:
                        m.jewel(
                            (u + side * dz * 0.34, cy, z - 1.03),
                            (0.071, 0.44 - dz, 0.62 - dz),
                            c,
                            3 if dz < 0.1 else 4,
                            4,
                        )
            continue
        if kind == 11:
            for i in [-1, 1]:
                for j in [-1, 1]:
                    cargo.at(
                        x + i * w * 0.245, y + j * d * 0.245, 0, 0, min(w / 2, d / 2, t)
                    )
            m.box((0, 0, t - 0.12), (w, d, 0.24), oak, 6)
            continue
        if kind == 7:
            rot = pi * 0.5 if x > 17 else -pi * 0.5
            num = max(1, int(d // 3.5))
            for i in range(num):
                stands[(i + idx) % 2].at(
                    x + (w / 2 - 1.2) * (-1 if x > 17 else 1),
                    s + (i + 0.5) * d / num,
                    0,
                    -rot if x > 17 else rot,
                    1.0,
                )
            m.box(
                (0.86 if x > 17 else 0.65, 0, t * 0.49),
                (w - 1.6, d, t * 0.98),
                0xC35D2F,
                1,
            )
            m.box((0, 0, t - 0.09), (w + 0.15, d + 0.21, 0.18), red, 19)
            m.box((0, 0, 0.45), (w, d, 0.9), oak, 6)
            continue
        color = {
            1: 0xFAD9A1,
            5: (0xF5CF92 if x < 0 else 0xE87B4E),
            8: sand,
            9: teal,
            10: ivory,
        }.get(kind, stone)
        if kind == 9:
            # The hollow fronts of the conservatory keep the plan's outer edge.
            m.box((-0.42, 0, (t - 0.32) / 2), (w - 0.84, d, t - 0.32), color, 1)
            m.box((0, 0, t - 0.52), (w, d, 0.76), teal, 4)
            m.box((0, 0, 0.29), (w, d, 0.58), stone, 1)
        else:
            crown = t if kind in (2, 3) else t - 0.12
            m.box((0, 0, (b + crown) / 2), (w, d, crown - b), color, 1)
        if kind in (2, 3):
            continue
        if kind == 12:
            m.box((0, 0, t - 0.07), (w + 0.12, d + 0.12, 0.14), ivory)
            m.box((0, 0, t - 0.31), (w + 0.05, d + 0.05, 0.29), blue, 3)
            continue
        trim = blue if x < 0 else teal
        for z, h, extra, c, k in [
            (0.2, 0.4, 0.24, shade, 1),
            (0.53, 0.12, 0.15, light, 0),
            (t - 0.47, 0.40, 0.11, trim, 3),
            (t - 0.23, 0.075, 0.19, brass, 4),
            (t - 0.12, 0.24, 0.35, ivory, 0),
        ]:
            m.box((0, 0, z), (w + extra, d + extra, h), c, k)
        if kind in (1, 5, 6, 9):
            terrace(m, w, d, t, teal if x < 0 else 0xDC6331)
        if kind == 8:
            flowers.at(x, y, t, 0, 1.1)
            urn.at(x - 0.75, y, t, 0, 0.55)
            continue
        if kind == 9:
            for i in range(7):
                bays[i % 2].at(r, y + (i - 3) * 1.8, 0, pi / 2)
            for side in (-1, 1):
                m.box((0, side * (d / 2 - 0.08), 2.7), (w, 0.16, 4.22), teal, 4)
                py = y + side * (d / 2 + 0.05)
                angle = 0 if side < 0 else pi
                murals[2].at(x, py, 2.44, angle, 1.41)
                for px in (x - 1.35, x + 1.35):
                    lights.at(px, py, 4.36, angle, 0.9)
                flowers.at(r - 0.05, y + side * 1.8, t, pi / 2, 0.94)
            for cy in (-5.4, 0, 5.4):
                lights.at(r + 0.07, y + cy, 4.49, pi / 2, 0.78)
            continue

        for u in [-1, 1]:
            for v in [-1, 1]:
                m.box(
                    (u * (w / 2 - 0.13), v * (d / 2 - 0.13), t * 0.5),
                    (0.44, 0.44, t - 0.28),
                    ivory,
                    1,
                )
        for sx, sy, angle, length in [
            (0, -1, 0, w),
            (0, 1, pi, w),
            (-1, 0, -pi / 2, d),
            (1, 0, pi / 2, d),
        ]:
            px, py = x + sx * (w * 0.5 + 0.06), y + sy * (d * 0.5 + 0.06)
            if kind == 10 and sy:
                murals[int(y > 0)].at(px, py, (t - 0.1) / 2, angle, (t - 1.03) / 2.39)
                if w > 6:
                    for j in [-1, 1]:
                        windows.at(px + j * 4.24, py, 0.84, angle, 1.08)
                        flowers.at(px + j * 4.24, py + sy * 0.26, 0.84, angle, 0.64)
                        banners[int(y > 0)].at(
                            px + j * 2.45, py + sy * 0.2, t - 0.66, angle, 1.21
                        )
            elif kind == 5 and sx and x * sx > 0 and abs(y) < 22:
                murals[2 + int(x > 0)].at(px, py, 1.92, angle, 1.23)
            elif kind == 5 and abs(x) > 20 and x * sx < 0:
                murals[3].at(px, py, 1.96, angle, 1.21)
            elif kind == 6 and x < -20 and sx > 0:
                murals[2].at(px, py, 1.69, angle, 0.986)
                continue
            elif kind in (1, 5) and length > 2.91:
                arches.at(px, py, 0.04, angle, min(1.0, (t - 0.5) / 3.5))
            if kind == 5 and abs(y) > 26 and sy:
                for j in [-1, 1]:
                    banners[int(y > 0)].at(
                        px + j * 1.93, py + sy * 0.2, 4.94, angle, 1.37
                    )
            if kind == 5 and length > 5.15 and (sy or abs(x) < 14):
                off = (1 if sx + sy > 0 else -1) * (length * 0.5 - 0.66)
                lights.at(
                    px + off * cos(angle), py + off * sin(angle), 2.95, angle, 0.82
                )
            if t > 5.3:
                for floor in range(int((t - 3) / 2.54)):
                    z = 3.51 + floor * 2.49
                    span = 1 if length < 4.75 else 2
                    for j in range(span):
                        gx = px + (j - (span - 1) / 2) * 2.03 * cos(angle)
                        gy = py + (j - (span - 1) / 2) * 2.03 * sin(angle)
                        windows.at(gx, gy, z, angle, 0.9)
                        if (j + floor + idx) % 3 == 1:
                            flowers.at(
                                gx + 0.23 * sx, gy + 0.23 * sy, z + 0.06, angle, 0.75
                            )
            elif kind == 6:
                windows.at(px, py, 0.71, angle, 0.86)
        if kind == 1:
            for h in [4.63, 8.24, 12.98]:
                m.box((0, 0, h), (w + 0.35, d + 0.35, 0.23), ivory)
                m.box((0, 0, h - 0.19), (w + 0.2, d + 0.2, 0.12), brass, 4)
        elif kind == 6:
            flowers.at(x, y + d * 0.39, t, 0, 1.3)
    for sign in [-1, 1]:
        for i in range(9):
            y = sign * (3 + i * 4.12)
            if i % 2:
                canopy.at(-27.9, y, -1.8, i * 1.4, 1.20 + i * 0.05)
            canopy.at(27.5, y, -1, i, 0.86 + 0.4 * (i % 3))
            if i % 2:
                shadecloth.at(27.8, y - 1, 1, 0, 1.16)
        for x in [-22.0, -9.0, 10.0, 22.0]:
            canopy.at(x, sign * 40, -1, x, 1.3)
        for x in [-27.0, 27.0]:
            for j in [7, 18, 28, 33]:
                flowers.at(x, sign * j, 1.06, pi * 0.5, 1.2)
        for y in [5.5, 16.0, 27.0]:
            urn.at(25.94, sign * y, 0.44, 0, 1.0)
        for y in [0, 12, 24]:
            greenhouse.at(-30.0, sign * (6 + y), 1.7, 0, 2.2 if y == 0 else 1.46)
    return greenhouse
