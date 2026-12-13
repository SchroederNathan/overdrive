"""Three salvage suits. Their silhouettes and movements identify their jobs."""

from math import cos, pi, sin, tau

from frontier import box, fin, loft, solid, tube
from mathutils import Vector as V

from .enamel import (
    BONE,
    COAL,
    COPPER,
    FIRE,
    GOLD,
    HONEY,
    INK,
    OX,
    PEARL,
    SIDES,
    STEEL,
    TIN,
    WHITE,
    X,
    Y,
    Z,
    ball,
    crest,
    feather,
    lamp,
    pipe,
    pivot,
    ring,
    shell,
)
from .frame import bellows, hand, legs, sleeve
from .rig import Rig

ORANGE, TANGERINE, LEATHER = "F07829", "FFAA50", "74402E"
SAFFRON, BRASS = "FFBE24", "B8742D"
JADE, NEEDLE, MINT = "419477", "1E594F", "A2DBA1"
SCARF, PINK, PLUM = "AC2260", "FF5586", "581538"


def chest(r, at, h, rx, ry, color, rim):
    p = V(at)
    bellows(p - Z * 0.052, p + Z * h * 0.5, rx * 0.547)
    body = r.new(
        "Sternum",
        p,
        idle=(0.06, 0.031, 0.033),
        step=(-0.019, 0.059, 0.147),
        pitch=-0.226 if r.kind == 8 else -0.158,
        draw=(0.23, 0, 0.098 if r.kind == 2 else 0),
        release=(-0.346, 0, -0.126),
        phase=0.13,
        hz=3.217,
    )
    # Concave notch over the flexible abdomen, with a raised centre seam.
    rows = []
    for frac, width, depth in [
        (0.203, 0.684, 0.733),
        (0.302, 0.819, 0.847),
        (0.573, 1, 1),
        (0.853, 0.918, 0.839),
        (0.96, 0.682, 0.594),
    ]:
        row = []
        for j in range(12):
            t = tau * j / 12
            x = rx * width * cos(t)
            y = ry * depth * sin(t)
            point = p + V((x, y, frac * h))
            if j in (2, 3, 4):
                point.z += (-0.027 if frac > 0.5 else 0.039) * (j == 3)
                point.y += 0.023 * (j == 3)
            row.append(point)
        rows.append(row)
    loft(rows, [c for c in [rim, color, color, rim] for _ in range(12)] + [COAL, STEEL])
    for s in SIDES:
        for j in (0, 1):
            q = p + V((s * rx * 0.434, ry * 0.766, h * (0.444 + j * 0.27)))
            tube(q, q + Y * ry * 0.168, 0.008, COPPER, n=6)
        if r.kind == 3:
            for j in range(3):
                q = p + V(
                    (
                        s * rx * (0.154 + j * 0.188),
                        ry * (0.739 - 0.119 * j),
                        0.203 + 0.017 * j,
                    )
                )
                tube(q, q + V((0, 0.019, 0.03)), 0.008, COAL, n=5)
        else:
            for j in range(3):
                q = p + V((s * rx * 0.839, 0.041, h * 0.365 + 0.011 * j))
                tube(q, q + V((s * 0.013, -0.015, 0)), 0.005, COAL, n=5)
    pipe(
        [
            p + V((0, ry * 0.793, h * 0.203 + 0.032)),
            p + V((0, ry + 0.023, h * 0.573 - 0.027)),
            p + V((0, ry * 0.842 + 0.02, h * 0.853 - 0.027)),
        ],
        0.005,
        rim,
    )
    return body


def worker_arms(r, body, z, w, spread, color, edge):
    heavy = r.kind == 3
    runner = r.kind == 8
    for s in SIDES:
        p = V((s * spread, 0, z))
        k = V((s * (spread + w * 0.846), -0.012, z - (0.154 if heavy else 0.149)))
        wrist = V((s * (spread + w * 1.241), 0.078, k.z - (0.181 if heavy else 0.137)))
        r.use(body)
        ball(p, w * 0.948, INK, 8, 4)
        phase = pi if s < 0 else 0
        draw = (
            (0.71, s * 0.522, -s * 0.211)
            if heavy
            else (
                (1.82 if s < 0 else -0.688, s * 0.481, -s * 0.102)
                if runner
                else (1.064 if s > 0 else -0.526, 0.364 * s, -s * 0.146)
            )
        )
        follow = (
            -0.211 if heavy else (1.177 if s < 0 else 1.381),
            -0.161 * s,
            0.353 * s,
        )
        bicep = r.new(
            f"Shoulder.{s}",
            p,
            body,
            idle=(0.127, s * 0.086, 0.055),
            step=(0.728 if runner else 0.619, 0.064 * s, 0.043),
            pitch=0.253 if runner else 0.145,
            draw=draw,
            release=follow,
            hz=2.8,
            phase=phase,
        )
        bellows(p, k, w * 0.674)
        shell(
            p,
            [
                (-w * 0.337, w * 0.867, w * 0.9, 0),
                (-w * 0.113, w * 1.145, w * 1.16, 0),
                (w * 0.426, w * 0.967, w * 0.983, -0.001),
                (w * 0.861, w * 0.597, w * 0.619, -0.002),
                (w * 0.999, w * 0.28, w * 0.28, 0),
            ],
            [edge, color, color, edge],
            10,
        )
        pivot(p + X * s * w * 0.679, s, w * 0.504, edge, TIN)
        if heavy:
            for j in (0, 1):
                cap = p + V((s * (0.014 + 0.016 * j), 0, 0.031 - 0.052 * j))
                shell(
                    cap,
                    [
                        (-0.048, 0.104, 0.112, 0),
                        (-0.034, 0.112, 0.119, 0),
                        (0.034, 0.096, 0.104, 0.005),
                        (0.067, 0.069, 0.082, 0),
                    ],
                    [COAL, SAFFRON, BRASS],
                )
            lamp(p + Y * 0.122 + X * 0.011 * s - Z * 0.012, 0.028, STEEL, BRASS)
            pivot(p + X * s * 0.119 + Z * 0.016, s, 0.044, BRASS, TIN)
            for j in range(3):
                q = p + V((s * 0.124, 0.026 * j - 0.026, -0.034))
                tube(q, q + V((s * 0.023, 0.013, -0.022)), 0.008, COAL, n=6)
            for j in range(2):
                pipe(
                    [
                        p + V((s * 0.074, 0.094, 0.026 * j)),
                        p + V((s * 0.114, 0.062, 0.026 * j - 0.006)),
                        p + V((s * 0.122, 0.014, 0.026 * j)),
                    ],
                    0.007,
                    INK,
                )
        elif not runner:
            for i in SIDES:
                tube(
                    p + V((i * 0.019, 0.061, 0.016)),
                    p + V((i * 0.019, 0.068, 0.016)),
                    0.006,
                    STEEL,
                    n=6,
                )
        arm = r.new(
            f"Elbow.{s}",
            k,
            bicep,
            idle=(0.108, 0, 0),
            step=(-0.192, 0, 0.034),
            pitch=0.699 if runner else (0.304 if heavy else 0.516),
            draw=(0.487 if heavy else (1.114 if s < 0 else 0.631), 0, 0.194 * s),
            release=(0.039, 0, 0.1 * s),
            phase=phase,
            hz=2.73,
        )
        pivot(k, s, w * 0.812, STEEL, TIN)
        sleeve(
            k,
            wrist,
            w * (1.071 if heavy else 0.744),
            color,
            w * (0.918 if heavy else 0.586),
        )
        if heavy:
            for j in SIDES:
                a = k + V((w * j * 0.549, 0.046, -0.013))
                q = wrist + V((w * j * 0.556, 0.053, 0))
                tube(a, q, 0.019, STEEL, n=7)
                tube(a.lerp(q, 0.09), a.lerp(q, 0.472), 0.024, BRASS, n=7)
            tube(k.lerp(wrist, 0.723), k.lerp(wrist, 0.89), w * 1.057, SAFFRON, n=10)
            tube(k.lerp(wrist, 0.889), wrist, w, STEEL, n=10)
        elif runner:
            pipe(
                [
                    k + Y * 0.009,
                    k.lerp(wrist, 0.436) + Y * w * 0.687,
                    wrist + Y * w * 0.383,
                ],
                0.006,
                MINT,
            )
            feather(
                k - X * 0.007 * s,
                k + V((s * 0.033, -0.049, 0.084)),
                (0, 0, 0),
                0.016,
                0.011,
                NEEDLE,
                JADE,
            )
        else:
            for j in range(4):
                t = 0.349 + 0.151 * j
                tube(
                    k.lerp(wrist, t),
                    k.lerp(wrist, t + 0.129),
                    w * (0.701 - 0.053 * j),
                    BONE if j % 2 else PEARL,
                    w * (0.69 - 0.053 * j),
                )
        hand(
            r,
            arm,
            wrist,
            s,
            w * (0.79 if heavy else 0.65 if not runner else 0.843),
            color,
            edge,
            close=0.117 if runner else 0.411,
            long=1.49 if runner else 1.0,
        )


def scarf(r, body):
    for j in range(3):
        ring(
            (0, 0, 0.75 + j * 0.014),
            Z,
            0.061,
            0.109 - 0.008 * j,
            0.023,
            [PLUM, SCARF, PINK][j],
            11,
        )
    crest(0, 0.089, 0.739, 0.139, 0.064, 0.049, SCARF)
    for s in SIDES:
        nodes = [
            (s * 0.058, -0.081, 0.782),
            (s * 0.116, -0.183, 0.835),
            (s * 0.19, -0.271, 0.906 if s < 0 else 0.841),
            (s * 0.236, -0.419, 0.913 if s < 0 else 0.868),
            (s * 0.378, -0.536, 0.822 if s > 0 else 0.986),
        ]
        parent = body
        for j in range(4):
            p = V(nodes[j])
            q = V(nodes[j + 1])
            parent = r.new(
                f"Ribbon.{s}.{j}",
                p,
                parent,
                idle=(0.142, s * 0.084, 0.136),
                step=(0.101, 0.114, 0.061),
                draw=(-0.141, s * 0.117, 0.065),
                release=(0.18, -s * 0.08, -0.046),
                hz=5.514,
                phase=-j * 0.858 + s * 1.67,
            )
            d = Z * 0.023
            a = p.lerp(q, 0.495) + V((s * 0.016, 0, 0.026 * sin(j + s)))
            # Bind adjacent strips with a little overlap at their hinge.
            v = (q - p) * 0.049
            for y, dy in [(0, 0), (0.001, 0.015)]:
                lift = V((0, y, dy))
                h = d * (1 if not y else 0.209)
                solid(
                    [
                        pos + lift + sec * h
                        for pos in (p - v, a, q + v)
                        for sec in (-1, 1)
                    ],
                    [(0, 2, 3, 1), (2, 4, 5, 3)],
                    PINK if y else SCARF,
                )


def welder():
    r = Rig(
        2,
        "Arc welder",
        (0, 0, 0.471),
        idle=(0.033, 0.026, 0.039),
        step=(-0.044, 0.037, -0.084),
        pitch=-0.123,
        draw=(-0.126, 0.086, 0.326),
        release=(-0.117, -0.064, -0.454),
    )
    legs(r, 0.087, 0.471, 0.059, ORANGE, COPPER, TANGERINE)
    r.use()
    ring((0, 0, 0.526), Z, 0.072, 0.118, 0.033, LEATHER, 10)
    box(0, 0.112, 0.527, 0.065, 0.024, 0.041, STEEL, 0.007)
    box(0.009, 0.124, 0.529, 0.028, 0.009, 0.023, TIN, 0.003)
    for j in range(2):
        p = V((-0.103, 0.049 - 0.086 * j, 0.489))
        r.new(
            f"Satchel.{j}",
            p + Z * 0.046,
            step=(0.312, 0.121, 0),
            draw=(0.117, 0.077, 0),
            phase=j,
        )
        box(*p, 0.064, 0.074, 0.084, LEATHER, 0.009)
        box(*p + Z * 0.029, 0.073, 0.077, 0.038, BONE, 0.011)
        box(*p - X * 0.033, 0.014, 0.026, 0.041, OX, 0.003)
    r.new(
        "Apron",
        (0, 0.103, 0.514),
        idle=(0.076, 0.049, 0.016),
        step=(0.336, 0.088, 0.171),
        draw=(0.261, 0.102, 0),
        release=(-0.284, 0, 0.06),
    )
    for j in [-1, 0, 1]:
        x = j * 0.029
        solid(
            [
                (x - 0.021, 0.101, 0.516),
                (x + 0.021, 0.101, 0.516),
                (x + 0.016, 0.141, 0.391),
                (x + 0.011, 0.166, 0.297 + 0.034 * abs(j)),
                (x - 0.017, 0.151, 0.332 + 0.019 * j),
                (x - 0.022, 0.141, 0.389),
            ],
            [(0, 1, 2, 5), (2, 3, 4, 5)],
            BONE if j else PEARL,
        )
    r.use()
    body = chest(r, (0, 0, 0.567), 0.231, 0.146, 0.1, ORANGE, COPPER)
    lamp((-0.061, 0.092, 0.719), 0.026, OX)
    for s in SIDES:
        p = V((s * 0.061, -0.109, 0.679))
        tube(p - Z * 0.068, p + Z * 0.132, 0.048, STEEL, n=9)
        tube(p + Z * 0.086, p + Z * 0.139, 0.043, COPPER, 0.024, 8)
        pipe(
            [
                p + Z * 0.118,
                p + Z * 0.176,
                p + V((s * 0.059, 0, 0.163)),
                p + V((s * 0.086, 0.083, 0.047)),
            ],
            0.013,
            INK,
        )
        for j in range(2):
            ring(p + Z * (j * 0.073), Z, 0.043, 0.054, 0.023, TIN, 9)
    neck = V((0, 0.037, 0.776))
    bellows(neck - Z * 0.023, neck + Z * 0.061, 0.064, 4)
    head = r.new(
        "Welding hood",
        neck,
        body,
        idle=(0.097, 0.072, 0.211),
        step=(0.051, -0.046, -0.066),
        pitch=0.217,
        draw=(-0.154, 0, -0.328),
        release=(0.238, 0, 0.36),
        hz=2.13,
    )
    c = V((0, 0.049, 0.854))
    ball(c, (0.081, 0.082, 0.089), ORANGE, 11, 6)
    for s in SIDES:
        pivot(c + X * s * 0.067, s, 0.031, COPPER, PEARL)
    r.new(
        "Visor",
        c + Z * 0.039,
        head,
        idle=(0.014, 0, 0),
        draw=(0.414, 0, 0),
        release=(-0.039, 0, 0),
    )
    shell(
        c,
        [
            (-0.079, 0.04, 0.022, 0.072),
            (-0.031, 0.055, 0.039, 0.072),
            (0.026, 0.078, 0.048, 0.057),
            (0.055, 0.081, 0.036, 0.048),
        ],
        [STEEL, TIN, STEEL],
        10,
    )
    for col, h, d in [(INK, 0.023, 0), (FIRE, 0.014, 0.008), (HONEY, 0.006, 0.014)]:
        box(0, 0.151 + d, 0.856, 0.11, 0.014, h, col, 0.006)
    # Separate flexible insulated cable clusters for the crown.
    for j in range(3):
        p = c + V(((j - 1) * 0.029, -0.026, 0.065))
        r.new(
            f"Braids.{j}",
            p,
            head,
            idle=(0.146, 0.193, 0.061),
            draw=(0.276, 0.212, 0),
            step=(0.185, 0.21, 0),
            release=(-0.21, -0.31, 0),
            phase=j * 0.99,
            hz=5.31,
        )
        for i in range(3):
            v = V((0.011 * (i - 1), -0.026 * i, 0.003))
            a = p + v
            b = a + V((0.016 * (j - 1), -0.021, 0.073 + 0.022 * j - 0.011 * i))
            q = b + V((0.079 * (j - 1) + 0.033, -0.038, 0.022 - 0.009 * i))
            t = q + V((0.031 * (j - 1) + 0.03, -0.032, -0.023 + 0.038 * sin(j + i)))
            pipe(
                [a, a.lerp(b, 0.73) + Y * 0.018, b, q, t, t - Y * 0.02 + Z * 0.017],
                0.015,
                COAL,
                6,
                0.009,
            )
            tube(
                q.lerp(t, 0.548),
                q.lerp(t, 0.681),
                0.014,
                COPPER if not j else STEEL,
                n=6,
            )
    worker_arms(r, body, 0.739, 0.061, 0.162, ORANGE, COPPER)
    return r


def warden():
    r = Rig(
        3,
        "Furnace warden",
        (0, 0, 0.466),
        idle=(0.034, 0.024, 0.027),
        step=(-0.037, 0.059, -0.086),
        pitch=-0.091,
        draw=(0.086, 0, 0),
        release=(-0.206, 0, 0),
        hz=2.44,
    )
    legs(r, 0.109, 0.466, 0.084, SAFFRON, BRASS, TIN)
    r.use()
    body = chest(r, (0, 0, 0.573), 0.297, 0.214, 0.152, SAFFRON, BRASS)
    ring((0, 0, 0.823), Z, 0.106, 0.155, 0.044, STEEL, 12)
    ring((0, 0, 0.845), Z, 0.101, 0.143, 0.018, TIN, 12)
    for s in SIDES:
        p = V((s * 0.068, -0.149, 0.688))
        pipe(
            [p, p - Y * 0.063, p - Y * 0.064 + Z * 0.174, p + Z * 0.176], 0.031, INK, 8
        )
        for j in range(3):
            q = p - Y * 0.061 + Z * (0.036 * j + 0.046)
            tube(q, q + Z * 0.021, 0.035, BRASS)
    neck = V((0, 0.044, 0.841))
    r.new(
        "Sentinel",
        neck,
        body,
        idle=(0.076, 0.042, 0.116),
        draw=(-0.297, 0, 0),
        release=(0.264, 0, 0),
        step=(0.05, 0.038, -0.043),
        pitch=0.197,
        hz=2.128,
    )
    p = V((0, 0.046, 0.907))
    ball(p, (0.102, 0.096, 0.113), SAFFRON, 11, 6)
    for s in SIDES:
        pivot(p + X * s * 0.089, s, 0.034, BRASS, BONE)
    for w, d, y, paint in [
        (0.164, 0.14, 0.123, OX),
        (0.142, 0.126, 0.132, FIRE),
        (0.121, 0.111, 0.139, "B03417"),
    ]:
        crest(0, y, 0.916, w, d, 0.014, paint)
    for s in SIDES:
        p = V((s * 0.013, 0.154, 0.909))
        tube(p, p + V((0.028 * s, 0, 0.017)), 0.008, WHITE, 0.012, 6)
        fin(
            [
                (s * 0.025, 0.901),
                (s * 0.043, 0.904),
                (s * 0.039, 0.874),
                (s * 0.027, 0.868),
            ],
            0.148,
            0.009,
            HONEY,
        )
    crest(0, 0.15, 0.886, 0.021, 0.035, 0.016, HONEY)
    worker_arms(r, body, 0.794, 0.096, 0.219, SAFFRON, BRASS)
    return r


def hare():
    r = Rig(
        8,
        "Jade hare",
        (0, 0, 0.49),
        idle=(0.049, 0.025, 0.088),
        step=(-0.035, 0.024, -0.068),
        pitch=-0.162,
        draw=(-0.085, -0.159, -0.361),
        release=(-0.332, 0.117, 0.304),
        hz=3.737,
    )
    legs(r, 0.067, 0.49, 0.048, JADE, NEEDLE, MINT)
    r.use()
    body = chest(r, (0, 0, 0.567), 0.192, 0.127, 0.087, JADE, NEEDLE)
    lamp((-0.055, 0.077, 0.692), 0.017, BONE)
    scarf(r, body)
    r.use(body)
    neck = V((0, 0.022, 0.777))
    head = r.new(
        "Mask",
        neck,
        body,
        idle=(0.087, 0.114, 0.171),
        step=(0.048, 0.033, -0.08),
        pitch=0.314,
        draw=(0.059, -0.181, 0.489),
        release=(0.394, 0.096, -0.138),
        hz=3.59,
    )
    c = V((0, 0.035, 0.839))
    ball(c, (0.071, 0.077, 0.083), JADE, 11, 6)
    ring(c, X, 0.074, 0.083, 0.014, MINT)
    for w, h, y, col in [
        (0.129, 0.141, 0.092, NEEDLE),
        (0.113, 0.123, 0.108, COPPER),
        (0.103, 0.108, 0.119, "AB341B"),
    ]:
        crest(0, y, 0.837, w, h, 0.024, col)
    for s in SIDES:
        r.use(head)
        pivot(c + X * s * 0.063, s, 0.036, NEEDLE, MINT)
        ball((s * 0.024, 0.134, 0.839), (0.016, 0.008, 0.026), FIRE, 7, 4)
        ball((s * 0.024, 0.141, 0.839), (0.011, 0.008, 0.021), HONEY, 7, 4)
        p = c + V((s * 0.048, -0.016, 0.056))
        r.new(
            f"Antenna.{s}",
            p,
            head,
            idle=(0.144, s * 0.078, 0.1),
            step=(0.359, s * 0.122, 0.117),
            draw=(0.912, 0.064 * s, 0),
            release=(-0.271, -0.173 * s, 0),
            hz=5.314,
            phase=s * 0.764,
        )
        feather(
            p,
            p + V((s * 0.052, -0.032, 0.176)),
            (s * 0.009, 0, 0),
            0.031,
            0.022,
            NEEDLE,
            JADE,
        )
        tube(p, p + V((s * 0.044, -0.024, 0.146)), 0.013, JADE, 0.016, 6)
        ball(p + V((0, 0.011, 0.022)), 0.011, GOLD, 6, 4)
    worker_arms(r, body, 0.706, 0.047, 0.134, JADE, NEEDLE)
    return r
