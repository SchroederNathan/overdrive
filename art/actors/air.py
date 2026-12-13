"""The fast pack. Each silhouette signals how it moves, even at a distance."""

from math import cos, pi, sin, tau

from frontier import box, loft, solid, tube, wheel
from mathutils import Vector as V

from .enamel import (
    ASH,
    BONE,
    COAL,
    COPPER,
    FIRE,
    GOLD,
    HONEY,
    INK,
    MILK,
    OX,
    PEARL,
    RED,
    RUST,
    SEA,
    SIDES,
    STEEL,
    TIN,
    X,
    Y,
    Z,
    ball,
    feather,
    lamp,
    pipe,
    pivot,
    ring,
)
from .rig import WHEEL, Rig


def bee():
    r = Rig(
        0,
        "Comb runner",
        (0, 0, 0.502),
        idle=(0.091, 0.142, 0.08),
        step=(-0.053, 0.086, 0.06),
        draw=(-0.37, 0.09, 0),
        release=(0.485, 0, 0.031),
        hz=3.63,
    )
    # Eight shaded bands make the thorax, with an independently nodding
    # checker shell over the oxygen bellows.
    ball((0, 0.017, 0.472), (0.377, 0.46, 0.317), GOLD, 14, 8)
    ring((0, -0.175, 0.472), Y, 0.296, 0.35, 0.088, INK)
    ring((0, -0.149, 0.472), Y, 0.322, 0.366, 0.025, HONEY)
    for s in SIDES:
        pivot((s * 0.339, 0.025, 0.486), s, 0.074, OX, HONEY)
        for i in range(4):
            y = 0.069 - i * 0.047
            tube((s * 0.324, y, 0.629), (s * 0.368, y + 0.011, 0.577), 0.011, INK, n=5)
        pipe(
            [
                (s * 0.22, 0.19, 0.721),
                (s * 0.29, 0.026, 0.749),
                (s * 0.27, -0.09, 0.694),
            ],
            0.019,
            COPPER,
        )
        for j in range(3):
            anchor = V((s * (0.276 - 0.034 * abs(j - 1)), 0.209 - j * 0.204, 0.311))
            knee = anchor + V((s * 0.101, 0.031 * j, -0.132))
            ball(anchor, 0.071, COAL, 7, 4)
            r.new(
                f"Gripper {s} {j}",
                anchor,
                idle=(0.261, 0.09 * s, 0),
                step=(0.368, 0.047 * s, 0),
                draw=(0.61, -0.216 * s, 0),
                release=(-0.34, 0.25 * s, 0),
                phase=j + s,
                hz=5.71,
            )
            tube(anchor, knee, 0.047, COPPER, 0.032, n=6)
            ball(knee, 0.049, HONEY, 6, 4)
            pipe(
                [
                    knee,
                    knee + V((s * 0.013, 0.04, -0.083)),
                    knee + V((-s * 0.031, 0.128, -0.112)),
                ],
                0.044,
                INK,
                tip=0.008,
            )
            r.use()
    r.new(
        "Abdomen",
        (0, -0.238, 0.468),
        idle=(0.24, 0.05, 0.176),
        step=(0.143, 0.033, 0.27),
        draw=(0.81, 0, 0.14),
        release=(-0.26, 0, 0.084),
        phase=0.37,
    )
    ring((0, -0.317, 0.445), Y, 0.123, 0.217, 0.126, COAL)
    rows = []
    for y, rad, z in [
        (-0.306, 0.142, 0.441),
        (-0.463, 0.25, 0.421),
        (-0.61, 0.251, 0.388),
        (-0.804, 0.172, 0.348),
        (-0.942, 0.045, 0.318),
    ]:
        rows.append(
            [
                (cos(tau * j / 12) * rad, y, z + sin(tau * j / 12) * rad)
                for j in range(12)
            ]
        )
    loft(
        rows,
        [(OX, GOLD, INK, HONEY)[(j + i) % 4] for i in range(4) for j in range(12)]
        + [COAL, COPPER],
    )
    tube((0, -0.918, 0.316), (0, -1.085, 0.266), 0.047, INK, 0.008, n=7)
    for side in SIDES:
        for fore in SIDES:
            r.use()
            base = V((0.21 * side, 0.197 * fore, 0.536))
            knee = V((0.489 * side, 0.397 * fore, 0.726))
            p = V((0.693 * side, 0.493 * fore, 0.804))
            ball(base, 0.105, COAL, 8, 4)
            pipe([base, knee, p - Z * 0.05], 0.04, INK, 6)
            tube(base.lerp(knee, 0.12), base.lerp(knee, 0.824), 0.058, GOLD, 0.042, 7)
            pivot(knee, side, 0.071)
            tube(p - Z * 0.129, p + Z * 0.042, 0.107, COPPER, 0.083, 9)
            for j in [0, 0.047, 0.134]:
                tube(
                    p - Z * (0.117 - j),
                    p - Z * (0.093 - j),
                    0.115,
                    INK if j != 0.047 else HONEY,
                    n=9,
                )
            r.new(f"Impeller {fore} {side}", p, spin=(0, 0, side * fore * 32.0))
            ball(p, (0.073, 0.073, 0.085), STEEL, 8, 4)
            for k in range(3):
                t = tau * k / 3
                d = V((cos(t), sin(t), 0))
                wing = p + d * 0.336 + Z * 0.035
                feather(p, wing, -d.cross(Z) * 0.049, 0.063, 0.009, ASH, INK)
                tube(p.lerp(wing, 0.844), wing, 0.014, HONEY, 0.007, 4)
    r.new(
        "Optic",
        (0, 0.246, 0.475),
        idle=(0.079, 0, 0.206),
        draw=(-0.154, 0, 0.027),
        release=(0.21, 0, -0.016),
        hz=3.03,
    )
    ball((0, 0.293, 0.49), (0.325, 0.21, 0.275), HONEY, 11, 6)
    for s in SIDES:
        a = V((s * 0.109, 0.369, 0.651))
        b = V((s * 0.19, 0.471, 0.895))
        tube(a, b, 0.016, COAL, 0.011, 5)
        ball(b, 0.047, FIRE, 6, 4)
        ball((s * 0.277, 0.404, 0.476), (0.043, 0.061, 0.091), COPPER, 7, 4)
    lamp((0, 0.465, 0.478), 0.236, COPPER)
    r.emitter((0, 0.631, 0.478))
    ring((0, 0.521, 0.478), Y, 0.192, 0.229, 0.044, HONEY, 16)
    for k in range(10):
        a = tau * k / 10
        wheel(0.217 * cos(a), 0.548, 0.478 + 0.217 * sin(a), 0.012, 0.021, COAL, 6)
    return r


def swallow():
    r = Rig(
        1,
        "Needletail",
        (0, 0, 0.476),
        idle=(0.113, 0.126, 0.041),
        step=(-0.107, 0.082, 0.063),
        draw=(0.413, 0.19, 0),
        release=(-0.453, 0, 0.045),
        hz=3.1,
    )
    ball((0, 0.014, 0.484), (0.239, 0.429, 0.213), COAL, 12, 7)
    for j in range(4):
        y = 0.141 - j * 0.128
        z = 0.472 - j * 0.024
        ring(
            (0, y, z),
            Y,
            0.114,
            0.236 - 0.019 * j,
            0.115,
            [PEARL, TIN, MILK, BONE][j],
            12,
        )
    for s in SIDES:
        r.use()
        pivot((s * 0.195, 0.16, 0.524), s, 0.137, PEARL)
        elbow = V((s * 0.587, 0.125, 0.726))
        wrist = V((s * 0.931, -0.029, 0.782))
        arm = r.new(
            f"Wing {s}",
            (s * 0.195, 0.16, 0.524),
            idle=(0.063, s * 0.649, 0),
            step=(0.068, 0.132 * s, 0.055 * s),
            draw=(0.08, -0.983 * s, -s * 0.274),
            release=(-0.284, 0.726 * s, 0.282 * s),
            hz=9.27,
        )
        pipe([(s * 0.202, 0.166, 0.526), elbow, wrist], 0.074, INK, 6, 0.046)
        tube((s * 0.267, 0.163, 0.559), elbow, 0.093, MILK, 0.054, 6)
        pivot(elbow, s, 0.082, STEEL)
        for j in range(5):
            p = V((s * (0.25 + j * 0.091), 0.14, 0.536 + j * 0.039))
            feather(
                p,
                p + V((s * 0.269, -0.482 + j * 0.037, -0.068)),
                (0, 0.05, 0.061),
                0.104,
                0.036,
                PEARL if j % 2 else MILK,
                STEEL,
            )
        r.new(
            f"Flight feathers {s}",
            elbow,
            arm,
            idle=(0.02, 0.536 * s, 0),
            draw=(0.124, -0.351 * s, 0.087 * s),
            release=(-0.061, 0.275 * s, -0.06 * s),
            hz=9.27,
            phase=-0.772,
        )
        for j in range(6):
            p = elbow + V((s * 0.026 * j, -0.045 * j, 0))
            q = V((s * (1.233 - 0.046 * j), 0.24 - j * 0.127, 0.937 - 0.059 * j))
            feather(
                p, q, (0, 0.064, 0.06), 0.109, 0.031, MILK if j % 2 else PEARL, STEEL
            )
        feather(
            elbow - Y * 0.083,
            wrist + V((s * 0.08, 0.119, 0.021)),
            (0, 0.052, 0),
            0.097,
            0.066,
            TIN,
            INK,
        )
        r.new(
            f"Talons {s}",
            (0.117 * s, 0, 0.355),
            idle=(0.193, 0.038 * s, 0),
            draw=(0.81, 0, -s * 0.431),
            release=(-0.62, 0, s * 0.37),
        )
        p = V((s * 0.126, -0.103, 0.269))
        pipe(
            [(s * 0.117, 0.017, 0.344), p, p + V((0, 0.051, -0.139))],
            0.027,
            STEEL,
            tip=0.021,
        )
        for j in [-1, 0, 1]:
            q = p + V((s * 0.044 * j, 0.109, -0.158))
            pipe(
                [p + V((0, 0.051, -0.139)), q, q + V((0, 0.039, -0.077))],
                0.026,
                INK,
                tip=0.004,
            )
        # One pivot per streamer segment so the wave travels into the fork.
        p = V((s * 0.071, -0.314, 0.492))
        parent = 0
        for j in range(4):
            q = p + V((s * 0.038, -0.212, 0.047 * sin(j * 2.63 + 1.0)))
            parent = r.new(
                f"Pennant {s} {j}",
                p,
                parent,
                idle=(0.183, 0.146 * s, 0.067 * s),
                draw=(0.124, 0.109 * s, 0),
                hz=6.3,
                phase=-j * 0.637 + s * 0.32,
            )
            a = X * 0.043
            if j == 3:
                solid(
                    [p - a, p + a, q - a, q + a, q + Y * 0.118],
                    [(0, 4, 1), (0, 2, 4), (4, 3, 1)],
                    ["CF273C", "EC3A36", "921945"],
                )
            else:
                solid(
                    [p - a, p + a, q + a, q - a],
                    [(0, 1, 2), (2, 3, 0)],
                    ["B32239", "E4383F"],
                )
            p = q
    r.new(
        "Head",
        (0, 0.294, 0.554),
        idle=(0.14, 0, 0.28),
        draw=(-0.49, 0, 0.04),
        release=(0.482, 0, 0),
        phase=0.383,
    )
    ball((0, 0.363, 0.54), (0.197, 0.246, 0.179), INK, 10, 6)
    ball((0, 0.402, 0.561), (0.182, 0.224, 0.136), FIRE, 10, 6)
    ball((0, 0.398, 0.615), (0.211, 0.267, 0.119), MILK, 12, 6)
    for s in SIDES:
        pivot((s * 0.162, 0.369, 0.557), s, 0.049, BONE)
        lamp((s * 0.093, 0.565, 0.552), 0.047, BONE)
    pipe(
        [(0, 0.52, 0.507), (0, 0.672, 0.469), (0, 0.756, 0.415)], 0.112, COAL, 6, 0.009
    )
    r.emitter((0, 0.756, 0.415))
    feather(
        (0, 0.42, 0.667), (0, 0.047, 0.809), (0, 0, 0.044), 0.082, 0.062, PEARL, STEEL
    )
    return r


def manta():
    r = Rig(
        7,
        "Lantern ray",
        (0, 0, 0.547),
        idle=(0.103, 0.161, 0.04),
        step=(0.062, 0.12, 0.075),
        draw=(0.264, -0.142, 0.063),
        release=(-0.426, 0.211, -0.06),
        hz=1.767,
    )
    green = "449481"
    mint = "77BD96"
    ball((0, 0.016, 0.491), (0.327, 0.541, 0.232), green, 14, 8)
    ball((0, 0.049, 0.389), (0.282, 0.482, 0.136), PEARL, 12, 7)
    ball((0, 0.388, 0.481), (0.303, 0.164, 0.164), SEA, 11, 5)
    ball((0, 0.457, 0.488), (0.224, 0.133, 0.105), FIRE, 10, 5)
    for j in [-1, 0, 1]:
        pipe(
            [
                (j * 0.095, -0.364, 0.633),
                (j * 0.106, 0.014, 0.716),
                (j * 0.077, 0.251, 0.665),
            ],
            0.014,
            SEA,
        )
    for i in range(-4, 5):
        x = i * 0.043
        y = 0.587 - 0.044 * (i / 4) ** 2
        tube(
            (x, y, 0.397 + abs(x) * 0.19),
            (x, y, 0.582 - abs(x) * 0.19),
            0.01,
            HONEY,
            n=4,
        )
    for s in SIDES:
        r.use()
        pipe(
            [
                (s * 0.211, 0.184, 0.548),
                (s * 0.258, 0.467, 0.516),
                (s * 0.277, 0.538, 0.378),
                (s * 0.222, 0.63, 0.316),
            ],
            0.091,
            green,
            8,
            0.017,
        )
        for j in range(3):
            pivot(
                (s * 0.248, 0.283 - j * 0.166, 0.536),
                s,
                0.058 if not j else 0.042,
                SEA,
                HONEY,
            )
        ball((s * 0.163, 0.341, 0.607), 0.042, HONEY, 7, 4)
        for j in [0, 1]:
            p = V((s * 0.211, 0.147 - 0.396 * j, 0.485))
            r.new(
                f"Fin {s} {j}",
                p,
                idle=(0.077, s * 0.279, 0),
                draw=(0.136, -s * 0.864, -s * 0.364),
                release=(0.233, s * 0.344, 0.251 * s),
                hz=3.0,
                phase=-j * 0.91,
            )
            # Broad, swept delta panel, rolled at the leading edge.
            end = 0.819 if j == 0 else 0.581
            pts = []
            for k in range(6):
                t = k * 0.2
                x = 0.211 + (end - 0.211) * t
                h = 0.49 + 0.181 * t * t - 0.056 * sin(pi * t)
                y = p.y - 0.241 * t
                d = (0.284 if j == 0 else 0.166) * (1.0 - t**3) + 0.019
                pts.append(
                    [
                        (s * x, y + dy * d, h + z)
                        for dy, z in [
                            (1, 0),
                            (0.57, 0.066),
                            (-0.08, 0.061),
                            (-1.0, -0.013),
                            (-0.33, -0.028),
                            (0.59, -0.034),
                        ]
                    ]
                )
            loft(
                pts if s > 0 else [v[::-1] for v in pts],
                [mint, green, mint, SEA, PEARL, SEA] * 5 + [SEA, SEA],
            )
            if not j:
                at = V((s * 0.493, 0.039, 0.544))
                ring(at, Z, 0.072, 0.103, 0.007, SEA, 12)
                tube(at, at + Z * 0.008, 0.049, mint, n=9)
    p = V((0, -0.36, 0.471))
    parent = 0
    for j in range(4):
        parent = r.new(
            f"Tail {j}",
            p,
            parent,
            idle=(0.172, 0, 0.114),
            draw=(0.281, 0, -0.023),
            release=(-0.196, 0.042, 0.056),
            hz=3.61,
            phase=-j * 0.679,
        )
        q = p + V((0, -0.16, 0.031 * (j + 1)))
        tube(p, q, 0.069 - 0.014 * j, green, 0.054 - 0.014 * j, n=7)
        p = q
    p = V((0, 0.126, 0.309))
    r.new(
        "Lure",
        p,
        idle=(0.247, 0.212, 0.141),
        step=(0.206, 0.085, 0.317),
        draw=(-0.402, 0.047, 0),
        release=(0.521, 0.057, 0),
        phase=1.44,
    )
    tube(p, p - Z * 0.146, 0.016, INK, n=5)
    c = p - Z * 0.193
    r.emitter(c + Y * 0.075)
    ball(c, (0.067, 0.067, 0.112), FIRE, 8, 5)
    ball(c, (0.074, 0.074, 0.081), HONEY, 8, 4)
    for j in [-1, 1]:
        tube(c + Z * 0.082 * j, c + Z * 0.114 * j, 0.097, COPPER, 0.071, n=8)
    for k in range(4):
        u = V((0.069 * cos(k * pi * 0.5), 0.069 * sin(k * pi * 0.5), 0))
        tube(c + u - Z * 0.085, c + u + Z * 0.085, 0.009, COAL, n=4)
    return r


def roller():
    p = V((0, 0, 0.398))
    r = Rig(
        4,
        "Dispatch",
        p,
        idle=(0.044, 0.033, 0),
        step=(0.068, 0.087, 0.02),
        draw=(0.173, 0, 0),
        release=(-0.31, 0, 0),
    )
    ring(p, X, 0.244, 0.359, 0.335, INK, 24)
    # Wheel is independent of the suspension. The tyre's centre remains
    # over the patch of ground, even during a turn.
    r.new("Tyre", p, kind=WHEEL)
    ring(p, X, 0.193, 0.382, 0.338, COAL, 24)
    for k in range(24):
        d = V((0, cos(k * tau / 24), sin(k * tau / 24)))
        a = d.cross(X)
        for s in SIDES:
            t = p + d * 0.373 + X * 0.094 * s
            rows = []
            for q in [-1, 1]:
                c = t + X * q * 0.087 + a * (s * q * 0.023)
                rows.append(
                    [
                        c + a * dv + d * dh
                        for dv, dh in [
                            (-0.034, -0.013),
                            (0.034, -0.013),
                            (0.034, 0.022),
                            (-0.034, 0.022),
                        ]
                    ]
                )
            loft(rows, "282435")
    for s in SIDES:
        for rad, depth, mat in [
            (0.253, 0.176, STEEL),
            (0.219, 0.192, BONE),
            (0.159, 0.202, COPPER),
            (0.114, 0.214, COAL),
        ]:
            tube(p, p + X * depth * s, rad, mat, n=14)
        for i in range(8):
            c = p + V((s * 0.196, 0.186 * cos(i * tau / 8), 0.186 * sin(i * tau / 8)))
            tube(c, c + X * 0.019 * s, 0.02, INK, n=5)
    r.use()
    for s in SIDES:
        pivot(p + X * 0.237 * s, s, 0.081, COPPER, HONEY)
        pipe(
            [p + X * 0.241 * s, (s * 0.225, 0.119, 0.641), (s * 0.173, 0.208, 0.74)],
            0.033,
            STEEL,
        )
        pipe(
            [p + X * 0.246 * s, (s * 0.259, -0.182, 0.633), (s * 0.107, -0.257, 0.68)],
            0.029,
            INK,
        )
        box(s * 0.233, -0.178, 0.483, 0.139, 0.209, 0.175, BONE, 0.037)
        box(s * 0.244, -0.18, 0.557, 0.142, 0.231, 0.075, "BB7546", 0.022)
        box(s * 0.296, -0.18, 0.501, 0.054, 0.058, 0.141, OX, 0.011)
        box(s * 0.321, -0.181, 0.502, 0.025, 0.038, 0.039, GOLD, 0.006)
        for k in range(3):
            p1 = V((s * 0.241, 0.048 + 0.018 * k, 0.493 + 0.037 * k))
            tube(
                p1,
                p1 + V((-0.006 * s, 0.016, 0.038)),
                0.049,
                RED if k != 1 else HONEY,
                n=7,
            )
        tube(
            (0.09 * s, -0.261, 0.584),
            (0.09 * s, -0.481, 0.69),
            0.076,
            STEEL,
            0.058,
            n=8,
        )
    # Rolled red mudguard over the top quarter of the tyre.
    for j in range(6):

        def frame(k):
            a = 0.215 + 0.216 * k
            d = V((0, cos(a), sin(a)))
            return [
                p + X * x + d * z
                for x, z in [
                    (-0.234, 0.411),
                    (-0.194, 0.46),
                    (0, 0.481),
                    (0.194, 0.46),
                    (0.234, 0.411),
                    (0, 0.398),
                ]
            ]

        loft([frame(j), frame(j + 1)], RED if j != 3 else RUST)
    lamp((0, 0.399, 0.492), 0.149, OX)
    r.emitter((0, 0.506, 0.492))
    rod = V((0, -0.243, 0.679))
    r.new(
        "Aerial",
        rod,
        idle=(0.073, 0.087, 0),
        step=(0.126, 0.061, 0),
        draw=(0.12, 0, 0),
        release=(-0.237, 0, 0),
        hz=6.0,
    )
    tube(rod, rod + Z * 0.306 - Y * 0.087, 0.018, GOLD, 0.009, 5)
    q = rod + Z * 0.275 - Y * 0.075
    solid(
        [
            q,
            q - Z * 0.126,
            q - Y * 0.159 - Z * 0.114,
            q - Y * 0.204 - Z * 0.172,
            q - Y * 0.32 - Z * 0.145,
            q - Y * 0.269 - Z * 0.066,
            q - Y * 0.31,
            q - Y * 0.191 + Z * 0.023,
        ],
        [(0, 1, 2, 7), (2, 3, 4, 5), (2, 5, 6, 7)],
        ["D52839", "FAA23F", "CC2535"],
    )
    return r
