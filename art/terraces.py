"""Walkable relief for the sixteen Blender houses in wards.py.

Inlays are painted face sets on the host mesh. Keep them within a shoe of
the actual landing plane. The large shapes stay legible on distant rooftops.
"""

from math import cos, sin, tau, sqrt

import frontier as kit

INK, GOLD, GILT, BRONZE = "222131", "FFC25D", "FFE494", "B46A32"
IVORY, TILE, LAGOON, RUST = "FFECC4", "23999A", "174858", "AD472C"
BARK, ASH, SMOKE, STEEL = "604147", "939DA3", "363143", "556077"
NAVY, POST, LACQUER = "213452", "3D7390", "CF4031"
SLATE, DUSK, CYAN = "2D2842", "714274", "53E6D7"


def polar(r, a, x=0, y=0):
    return (x + r * cos(a), y + r * sin(a))


def panel(pts, z, color, group=8):
    # Positive area faces are visible from the sky.
    area = sum(a * d - b * c for (a, b), (c, d) in zip(pts, pts[1:] + pts[:1]))
    assert abs(area) > 1e-7
    kit.joint = group
    kit.solid(
        [(x, y, z) for x, y in pts],
        [tuple(range(len(pts))) if area > 0 else tuple(reversed(range(len(pts))))],
        color,
    )


def bar(x, y, w, d, z, color, group=8, angle=0):
    co, sn = cos(angle), sin(angle)
    panel(
        [
            (x + u * co - v * sn, y + v * co + u * sn)
            for u, v in [
                (-w / 2, -d / 2),
                (w / 2, -d / 2),
                (w / 2, d / 2),
                (-w / 2, d / 2),
            ]
        ],
        z,
        color,
        group,
    )


def disk(r, z, color, n=24, group=8, x=0, y=0):
    panel([polar(r, tau * i / n, x, y) for i in range(n)], z, color, group)


def ring(r, thickness, z, color, n=20, x=0, y=0):
    # Two contours with shared vertices and a mitre at every turn.
    kit.joint = 8
    pts = [
        (*polar(t, tau * i / n, x, y), z) for t in [r, r - thickness] for i in range(n)
    ]
    kit.solid(pts, [(i, (i + 1) % n, (i + 1) % n + n, i + n) for i in range(n)], color)


def border(a, b, z, paint, width):
    for s in [-1, 1]:
        bar(s * (a - width / 2), 0, width, 2 * b, z, paint)
        bar(0, s * (b - width / 2), 2 * (a - width), width, z, paint)


def cistern(i, a, b, z):
    # A collector for the roof runoff. Blue tiles lead back to the
    # central iron drain. Move the mats to opposite corners on each house.
    border(a - 0.11, b - 0.11, z + 0.006, INK, 0.193)
    border(a - 0.146, b - 0.146, z + 0.011, TILE, 0.118)
    r = b * [0.57, 0.68, 0.63, 0.59][i]
    n = [16, 12, 20, 10][i]
    disk(r, z + 0.006, INK, 2 * n)
    disk(r * 0.951, z + 0.011, RUST if i != 1 else LAGOON, 2 * n)
    ring(r * 0.74, r * 0.108, z + 0.015, TILE if i != 2 else BRONZE, n)
    for k in range(n):
        t = tau / n
        # Alternating voussoirs with a broken hairline of dark grout.
        panel(
            [
                polar(r * 0.928, (k + 0.041) * t),
                polar(r * 0.928, (k + 0.959) * t),
                polar(r * 0.749, (k + 0.5) * t),
            ],
            z + 0.018,
            IVORY if k % 2 else GOLD,
        )
        panel(
            [
                polar(r * 0.607, (k - 0.423) * t),
                polar(r * 0.607, (k + 0.423) * t),
                polar(r * 0.287, k * t),
            ],
            z + 0.019,
            "E98A51" if k % 3 else IVORY,
        )
    disk(r * 0.32, z + 0.022, GOLD, n)
    disk(r * 0.278, z + 0.026, INK, n, 12)
    for k in range(-2, 3):
        bar(r * 0.083 * k, 0, r * 0.034, r * (0.487 - 0.031 * k * k), z + 0.031, BRONZE)
    for s in [-1, 1]:
        x = s * (a - 0.28 * b - 0.36)
        y = (-1 if i % 2 else 1) * s * (b * 0.72 - 0.26)
        t = -s * 0.25 + 0.14
        bar(x, y, 0.477 * b, 0.337 * b, z + 0.015, BARK, 8, t)
        bar(
            x,
            y,
            0.439 * b,
            0.296 * b,
            z + 0.02,
            "E5AD69" if i != 3 else "E1724D",
            13,
            t,
        )


def compass(i, a, b, z):
    # A red enamel point, keyed to world north by the vertex stage.
    r = b * [0.691, 0.793, 0.894, 0.712][i]
    disk(r, z + 0.006, INK)
    disk(r * 0.962, z + 0.011, GOLD)
    disk(r * 0.918, z + 0.016, POST if i != 1 else NAVY)
    disk(r * 0.586, z + 0.018, LACQUER, 16)
    disk(r * 0.534, z + 0.021, IVORY, 16)
    for k in range(16):
        t = tau * k / 16
        span = [0.86, 0.602, 0.738, 0.602][k % 4]
        tip = polar(r * span, t)
        left, right = [polar(r * 0.224, t + h * 0.383) for h in [-1, 1]]
        panel(
            [tip, left, (0, 0)],
            z + 0.025 if k % 2 else z + 0.029,
            INK if k != 4 else RUST,
            10,
        )
        panel(
            [tip, right, (0, 0)],
            z + 0.025 if k % 2 else z + 0.029,
            LACQUER if k == 4 else (IVORY if not k % 2 else GOLD),
            10,
        )
    disk(0.215 * r, z + 0.033, BRONZE, 12)
    disk(0.151 * r, z + 0.037, IVORY, 12)
    disk(0.103 * r, z + 0.041, LACQUER, 8)
    if i != 2:
        # Grated scupper and two straps securing it to the eaves.
        y = -b + 0.393
        bar(0, y, a * 1.47, 0.353, z + 0.007, STEEL)
        bar(0, y, a * 1.42, 0.272, z + 0.013, INK, 12)
        for s in [-1, 1]:
            bar(0.679 * a * s, y, 0.097, 0.394, z + 0.017, GOLD)
            bar(s * (a - 0.38), 0, 0.14, 2 * b - 0.661, z + 0.012, NAVY)
            bar(s * (a - 0.273), 0, 0.052, 2 * b - 0.743, z + 0.015, IVORY)


def extractor(i, a, b, z):
    # Moving impeller beneath a rigid flush grille.
    r = b * [0.491, 0.627, 0.831, 0.592][i]
    disk(r, z + 0.009, INK)
    disk(r * 0.949, z + 0.013, BRONZE)
    disk(r * 0.901, z + 0.017, "DB5421", 24, 11)
    for j in range(8):
        t = j * tau / 8
        panel(
            [
                polar(r * f, t + angle)
                for f, angle in [
                    (0.096, -0.27),
                    (0.87, -0.011),
                    (0.88, 0.48),
                    (0.42, 0.35),
                    (0.123, 0.137),
                ]
            ],
            z + 0.021,
            SMOKE if j % 2 else INK,
            9,
        )
    disk(0.257 * r, z + 0.026, INK, 12)
    disk(0.183 * r, z + 0.031, BRONZE, 12)
    disk(0.098 * r, z + 0.033, ASH, 6)
    for k in [-3, -2, -1, 1, 2, 3]:
        x = k * 0.231 * r
        w = 2 * sqrt((0.927 * r) ** 2 - x * x)
        bar(x, 0, 0.058 * r, w, z + 0.035, INK)
        bar(x - 0.012 * r, 0, 0.029 * r, w, z + 0.037, STEEL)
        bar(0, x, w, 0.067 * r, z + 0.038, INK)
        bar(0, x + 0.013 * r, w, 0.034 * r, z + 0.041, ASH)
    if i == 2:
        ring(b * 0.973, b * 0.075, z + 0.017, GOLD, 20)
        return
    border(a - 0.132, b - 0.132, z + 0.006, INK, 0.287)
    border(a - 0.186, b - 0.186, z + 0.011, "F9A436", 0.174)
    for s in [-1, 1]:
        for t in [-1, 1]:
            x, y = s * (a - 0.28 * b - 0.37), t * (b * 0.766 - 0.347)
            w = b * 0.31
            bar(x, y, w, w, z + 0.017, INK)
            bar(x, y, w * 0.875, w * 0.875, z + 0.021, STEEL if t * s < 0 else ASH)
            for j in [-1, 1]:
                disk(
                    0.044 * w,
                    z + 0.026,
                    INK,
                    5,
                    x=x + j * w * 0.363,
                    y=y + j * w * 0.363,
                )


def stars(i, a, b, z):
    # Leave room in the constellation for the moon and the smaller jewel.
    r = b * [0.746, 0.78, 0.913, 0.738][i]
    disk(r, z + 0.006, INK)
    disk(r * 0.97, z + 0.01, DUSK if i == 1 else SLATE)
    ring(0.918 * r, 0.028 * r, z + 0.012, GOLD)
    ring(0.683 * r, 0.021 * r, z + 0.015, BRONZE)
    ring(0.408 * r, 0.029 * r, z + 0.017, GOLD, 16, 0.117 * r, 0.074 * r)
    for j in range(8):
        t = tau / 8 * j
        x, y = polar(0.682 * r, t)
        if j == (4 if i == 2 else 1) or j == 5:
            continue
        u = r * (0.145 if j % 2 else 0.214)
        bar(x * 0.525, y * 0.525, 0.56 * r, 0.021 * r, z + 0.019, BRONZE, 8, t)
        panel(
            [
                (x + v * u, y + w * u)
                for v, w in [
                    (1, 0),
                    (0.19, 0.18),
                    (0, 1),
                    (-0.19, 0.18),
                    (-1, 0),
                    (-0.19, -0.18),
                    (0, -1),
                    (0.19, -0.18),
                ]
            ],
            z + 0.022,
            GILT,
        )
    # The brass crescent is made of paired arcs with shared tips.
    x, y = (0.537 * r, 0.37 * r) if i != 2 else (-0.69 * r, 0)
    outer, inner = [], []
    for j in range(13):
        t = 0.05 + (0.98 * tau * 0.77) * j / 12
        outer.append(polar(0.245 * r, t, x, y))
        inner.append(polar((0.245 - 0.109 * sin(tau * 0.5 * j / 12)) * r, t, x, y))
    panel(outer + inner[1:-1][::-1], z + 0.026, GOLD)
    for x, y, s in [(0.0, 0.0, 0.219), (-0.519, -0.451, 0.103)]:
        disk(s * r, z + 0.031, GOLD, 10, x=x * r, y=y * r)
        disk(s * r * 0.819, z + 0.035, INK, 10, x=x * r, y=y * r)
        for k in range(8):
            panel(
                [
                    (x * r, y * r),
                    polar(s * r * 0.71, k * tau / 8, x * r, y * r),
                    polar(s * r * 0.71, (k + 1) * tau / 8, x * r, y * r),
                ],
                z + 0.04,
                [CYAN, "1AA8A5", "94F2E6", "43B8C1"][k % 4],
                11,
            )
    if i != 2:
        border(a - 0.212, b - 0.212, z + 0.009, BRONZE, 0.054)


def finish():
    district, i = divmod(len(kit.models), 4)
    a, b, h = [(5.0, 4.0, 9.0), (4.0, 4.0, 12.0), (5.0, 5.0, 21.0), (3.5, 2.5, 4.5)][i]
    if i == 2:
        b = a = [5.0, 3.165, 3.592, 3.013][district]
    if district == 2 and i == 3:
        h += 0.005
    [cistern, compass, extractor, stars][district](i, a, b, h)
    kit.joint = 0
    kit.finish()
