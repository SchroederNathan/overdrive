"""Ground wildlife salvaged by the reclamation crew.

The hermit wears a piece of boiler plating. The hunter, field coil and
marsh heron carry the same articulated toe and a different suspension.
"""

import itertools
from math import cos, pi, sin, tau

from frontier import box, tube
from mathutils import Vector as V

from .enamel import (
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
    joint,
    lamp,
    pipe,
    pivot,
    ring,
    shell,
)
from .rig import FOOT, LOWER, UPPER, Rig

BLUE, DEEP, EDGE = "416CBC", "1D3569", "87AFF5"
LEAF, HERB, MOSS = "497970", "A9C386", "3B5D4B"


def toes(p, w, s, forward, paint, tip):
    # Articulated spring cover, spreading claws and shorter rear dewclaw.
    c = V((p.x, p.y, 0))
    ball(c + Z * w * 0.57, (w * 0.92, w * 1.11, w * 0.55), paint, 7, 4)
    tube(c + Z * w * 0.53, p, w * 0.5, COAL, w * 0.734, 7)
    pivot(p, s, w * 0.67, STEEL, paint)
    for j in (-1, 0, 1, 2):
        d = (V((0, -1, 0)) if j == 2 else V((j * 0.59, 1.0, 0))).normalized()
        d = V((d.x * forward.y + d.y * forward.x, d.y * forward.y - d.x * forward.x, 0))
        reach = w * (1.55 if j == 2 else 2.64 - abs(j) * 0.46)
        start = c + d * w * 0.47 + Z * w * 0.51
        knuckle = c + d * reach * 0.61 + Z * w * 0.53
        cap = c + d * reach * 0.82 + Z * w * 0.4
        tube(start, knuckle, w * 0.365, paint, w * 0.315, 5)
        tube(knuckle, cap, w * 0.329, INK, w * 0.219, 5)
        tube(
            knuckle.lerp(cap, 0.34), c + d * reach + Z * 0.004, w * 0.242, tip, 0.004, 5
        )


def leg(r, s, slot, hip, knee, ankle, w, coating, edge, phase, dir=(0, 1, 0)):
    # Upper, lower and foot are consecutive in the runtime table. The
    # authored knee sits on the intended side of the pole for the solve.
    hip, knee, ankle = map(V, (hip, knee, ankle))
    r.use()
    label = f"{slot}.{'L' if s < 0 else 'R'}"
    ball(hip, w * 1.29, COAL, 7, 4)
    top = r.new("Coxa." + label, hip, kind=UPPER, phase=phase)
    pivot(hip, s, w * 1.12, edge, coating)
    if r.kind == 6:
        # The cat has an overlapping curved shoulder bell and a gold boss.
        d = hip.lerp(knee, 0.314)
        ball(d, (w * 1.32, w * 1.47, w * 1.71), coating, 9, 5)
        pivot(d + X * w * s * 0.68, s, w * 1.018, GOLD, BONE)
        joint(d, knee, w, PEARL, w * 0.81)
    elif r.kind == 11:
        joint(hip, knee, w * 1.48, COPPER, w * 1.02)
        tube(hip.lerp(knee, 0.456), hip.lerp(knee, 0.72), w * 0.72, BONE, n=6)
        for i in range(3):
            tube(
                hip.lerp(knee, 0.57 + 0.06 * i),
                hip.lerp(knee, 0.593 + 0.06 * i),
                w * 0.76,
                COAL,
                n=6,
            )
    else:
        joint(hip, knee, w * 0.87, RED if r.kind == 5 else STEEL, n=6)
    low = r.new("Shank." + label, knee, top, kind=LOWER, phase=phase)
    pivot(knee, s, w * 0.91, edge, TIN)
    if r.kind in (5, 10):
        # Cutaway greave over a rubber concertina.
        tube(knee, ankle, w * 0.48, INK, n=7)
        tube(
            knee.lerp(ankle, 0.065),
            knee.lerp(ankle, 0.34),
            w * 0.81,
            coating,
            w * 1.27,
            7,
        )
        tube(
            knee.lerp(ankle, 0.338),
            knee.lerp(ankle, 0.706),
            w * 1.27,
            coating,
            w * 0.8,
            7,
        )
        tube(
            knee.lerp(ankle, 0.705),
            knee.lerp(ankle, 0.76),
            w * 0.809,
            edge,
            w * 0.75,
            7,
        )
        for j in range(4):
            f = 0.784 + j * 0.046
            tube(knee.lerp(ankle, f), knee.lerp(ankle, f + 0.03), w * 0.748, COAL, n=7)
    elif r.kind == 6:
        joint(knee, ankle, w * 0.978, MILK, w * 0.83)
        tube(
            knee.lerp(ankle, 0.55),
            knee.lerp(ankle, 0.746),
            w * 0.953,
            GOLD,
            w * 0.715,
            7,
        )
    else:
        tube(knee, ankle, w * 0.43, TIN, n=6)
        for i in range(5):
            f = 0.139 + i * 0.046
            tube(knee.lerp(ankle, f), knee.lerp(ankle, f + 0.031), w * 0.81, COAL, n=7)
        tube(
            knee.lerp(ankle, 0.34),
            knee.lerp(ankle, 0.79),
            w * 0.618,
            COPPER,
            w * 0.467,
            7,
        )
        tube(knee.lerp(ankle, 0.822), ankle, w * 0.57, BONE, w * 0.68, 7)
    r.new("Paw." + label, ankle, low, kind=FOOT, phase=phase)
    toes(
        ankle,
        w * 0.95,
        s,
        V(dir).normalized(),
        coating if r.kind == 5 else STEEL,
        PEARL if r.kind != 5 else COPPER,
    )
    r.use()


def hermit():
    r = Rig(
        5,
        "Boiler hermit",
        (0, 0, 0.503),
        idle=(0.039, 0.029, 0.027),
        step=(-0.041, 0.056, 0),
        draw=(-0.139, 0, 0),
        release=(0.226, 0, 0),
        hz=4.23,
    )
    shell(
        (0, 0, 0.508),
        [
            (-0.245, 0.226, 0.284, 0),
            (-0.182, 0.349, 0.395, 0),
            (-0.104, 0.448, 0.446, 0),
            (0.023, 0.462, 0.49, 0),
            (0.141, 0.402, 0.407, 0),
            (0.206, 0.183, 0.229, 0),
        ],
        [BONE, PEARL, OX, RUST, COAL],
        14,
    )
    ring((0, 0, 0.527), Z, 0.439, 0.476, 0.03, COPPER)
    # A hatch with an armoured lip and six crown seams. Warm
    # honeycomb cells are normally hidden underneath the shell.
    for a in range(7):
        x = 0.209 * cos(tau * a / 7)
        y = 0.209 * sin(tau * a / 7)
        tube((x, y, 0.61), (x, y, 0.721), 0.098, INK, n=6)
        tube((x, y, 0.719), (x, y, 0.753), 0.073, FIRE, n=6)
        tube((x, y, 0.742), (x, y, 0.776), 0.046, HONEY, n=6)
    pivot((0, -0.397, 0.627), 1, 0.107, BONE)
    r.new(
        "Carapace",
        (0, -0.397, 0.627),
        idle=(0.037, 0, 0),
        step=(0.073, 0, 0),
        draw=(0.86, 0, 0),
        release=(0.039, 0, 0),
        hz=4.57,
    )
    shell(
        (0, 0, 0.641),
        [
            (-0.061, 0.448, 0.497, 0),
            (-0.039, 0.515, 0.54, 0),
            (0.03, 0.542, 0.563, 0),
            (0.157, 0.437, 0.45, -0.021),
            (0.227, 0.278, 0.31, -0.049),
            (0.263, 0.102, 0.133, -0.082),
        ],
        [INK, OX, RED, "EB623D", RUST],
        14,
    )
    # Heat exchanger on the reverse of the hatch. It is visible only
    # while the carapace is open, forming a bright warning bullseye.
    ring((0, 0, 0.572), Z, 0.356, 0.426, 0.021, RUST, 18)
    ring((0, 0, 0.564), Z, 0.279, 0.305, 0.028, COPPER, 18)
    tube((0, 0, 0.543), (0, 0, 0.588), 0.178, OX, n=12)
    tube((0, 0, 0.524), (0, 0, 0.544), 0.131, FIRE, n=12)
    tube((0, 0, 0.517), (0, 0, 0.529), 0.078, HONEY, n=12)
    for j in range(12):
        a = tau * j / 12
        d = X * cos(a) + Y * sin(a)
        t = Z.cross(d)
        tube(
            d * 0.167 + t * 0.059 + Z * 0.565,
            d * 0.287 + Z * 0.565,
            0.021,
            GOLD if j % 3 else FIRE,
            0.034,
            6,
        )
        tube(d * 0.395 + Z * 0.542, d * 0.395 + Z * 0.574, 0.022, STEEL, n=6)
    for s in SIDES:
        for i in range(3):
            a = 0.47 + i * 0.63
            p = V((s * 0.47 * sin(a), 0.507 * cos(a), 0.673))
            mid = V((s * 0.366 * sin(a), 0.385 * cos(a) - 0.016, 0.822))
            top = V((s * 0.181 * sin(a), 0.181 * cos(a) - 0.046, 0.903))
            pipe([p, mid, top], 0.022, OX, 5, 0.012)
            ball(p + V((s * sin(a) * 0.039, cos(a) * 0.039, 0)), 0.034, COPPER, 6, 3)
    face = V((0, 0.368, 0.495))
    head = r.new(
        "Hearth",
        face,
        idle=(0.055, 0.051, 0.112),
        draw=(0.162, 0, 0),
        release=(-0.302, 0, 0),
        hz=2.17,
    )
    ball(face, (0.286, 0.22, 0.185), OX, 12, 6)
    r.emitter(face + V((0, 0.252, -0.053)))
    shell(
        face,
        [
            (-0.021, 0.324, 0.249, 0.012),
            (0.027, 0.336, 0.246, 0.008),
            (0.125, 0.248, 0.183, 0),
            (0.178, 0.12, 0.096, -0.02),
        ],
        [RUST, RED, "FC7955"],
    )
    for j in range(-2, 3):
        p = face + V((j * 0.059, 0.209 - j * j * 0.0056, -0.053))
        ball(p, (0.023, 0.026, 0.062), FIRE, 7, 4)
        tube(p - Z * 0.026 + Y * 0.024, p + Z * 0.034 + Y * 0.024, 0.009, HONEY, n=5)
    for s in SIDES:
        p = face + V((s * 0.163, 0.167, 0.031))
        r.new(
            f"Eye.{s}",
            p,
            head,
            idle=(0.163, s * 0.131, 0.096),
            draw=(-0.287, s * 0.311, 0),
            hz=3.3,
            phase=s,
        )
        high = p + V((s * 0.052, 0.055, 0.158))
        tube(p, high, 0.031, OX, 0.022, 7)
        lamp(high, 0.052, COPPER)
        p = face + V((s * 0.171, 0.137, -0.05))
        r.new(
            f"Feelers.{s}",
            p,
            head,
            idle=(0.142, 0.176 * s, 0.056),
            draw=(0.347, s * 0.177, 0.25 * s),
            hz=4.6,
        )
        pipe(
            [
                p,
                p + V((s * 0.13, 0.121, -0.014)),
                p + V((s * 0.222, 0.136, 0.038)),
                p + V((s * 0.261, 0.141, 0.135)),
                p + V((s * 0.208, 0.131, 0.173)),
            ],
            0.014,
            STEEL,
            5,
            0.005,
        )
        p = face + V((s * 0.117, 0.145, -0.124))
        r.new(
            f"Fang.{s}",
            p,
            head,
            draw=(0.11, -s * 0.494, 0),
            release=(-0.36, -0.42 * s, 0),
        )
        pipe(
            [p, p + V((s * 0.017, 0.075, -0.044)), p + V((-0.089 * s, 0.121, -0.091))],
            0.05,
            PEARL,
            7,
            0.007,
        )
        for i in range(3):
            side = i - 1
            leg(
                r,
                s,
                i,
                (s * (0.348 - 0.079 * abs(side)), 0.25 * side, 0.442),
                (s * (0.894 - abs(side) * 0.26), side * 0.556, 0.576),
                (s * (0.947 - 0.247 * abs(side)), side * 0.756, 0.092),
                0.081,
                RED,
                RUST,
                pi * ((i + int(s == 1)) % 2),
                (s * 0.718, side + 0.31, 0),
            )
    return r


def hunter():
    r = Rig(
        6,
        "Sundial lynx",
        (0, 0, 0.463),
        idle=(0.037, 0.013, 0.021),
        step=(-0.088, 0.037, 0.061),
        draw=(0.091, 0, 0),
        release=(-0.234, 0, 0),
        hz=3.5,
    )
    ball((0, 0.031, 0.481), (0.194, 0.409, 0.155), COAL, 11, 6)
    ball((0, -0.327, 0.441), (0.208, 0.206, 0.154), PEARL, 10, 5)
    for j in range(6):
        p = V((0, 0.159 - 0.09 * j, 0.477))
        ring(p, Y, 0.129, 0.172 - 0.011 * sin(j * 0.614), 0.047, STEEL, 9)
        box(
            p.x,
            p.y,
            0.624 - 0.022 * sin(j * 0.806),
            0.146,
            0.068,
            0.057,
            PEARL if j % 3 else GOLD,
            0.013,
        )
    shell(
        (0, 0.257, 0.477),
        [
            (-0.186, 0.091, 0.082, 0),
            (-0.144, 0.177, 0.172, 0.015),
            (-0.059, 0.227, 0.197, 0.013),
            (0.088, 0.213, 0.202, 0),
            (0.168, 0.134, 0.153, 0.01),
            (0.201, 0.047, 0.111, 0),
        ],
        [GOLD, PEARL, MILK, PEARL, GOLD],
        10,
    )
    crest(0, 0.448, 0.436, 0.11, 0.139, 0.03, BONE)
    crest(0, 0.462, 0.438, 0.078, 0.113, 0.028, GOLD)
    for s in SIDES:
        pipe(
            [
                (s * 0.025, 0.424, 0.416),
                (s * 0.087, 0.438, 0.471),
                (s * 0.163, 0.399, 0.528),
            ],
            0.013,
            BONE,
            6,
        )
    collar = V((0, 0.348, 0.563))
    neck = r.new(
        "Neck",
        collar,
        idle=(0.094, 0.041, 0.076),
        step=(0.13, 0, 0.046),
        draw=(-0.47, 0, 0),
        release=(0.131, 0, 0),
        phase=0.39,
    )
    skull = V((0, 0.55, 0.708))
    tube(collar, skull, 0.112, COAL, n=10)
    for j in range(4):
        t = j * 0.206
        tube(
            collar.lerp(skull, t),
            collar.lerp(skull, t + 0.126),
            0.123 + j * 0.004,
            STEEL,
            n=9,
        )
    head = r.new(
        "Brow",
        skull,
        neck,
        idle=(-0.067, 0.039, -0.112),
        draw=(0.351, 0, 0),
        release=(-0.183, 0, 0),
        hz=1.831,
    )
    shell(
        skull,
        [
            (-0.129, 0.083, 0.114, 0.047),
            (-0.106, 0.119, 0.139, 0.054),
            (-0.018, 0.157, 0.159, 0.026),
            (0.048, 0.143, 0.14, 0.01),
            (0.116, 0.106, 0.132, 0),
            (0.149, 0.037, 0.07, 0),
        ],
        [OX, PEARL, INK, MILK, PEARL],
        10,
    )
    for s in SIDES:
        ear = skull + V((0.117 * s, 0, 0.051))
        pivot(ear, s, 0.055, BONE, GOLD)
        r.new(
            f"Tuft.{s}",
            ear,
            head,
            idle=(0.169, s * 0.092, 0),
            draw=(0.587, 0.227 * s, 0),
            release=(-0.13, 0, 0),
            hz=3.984,
            phase=s,
        )
        feather(
            ear,
            ear + V((s * 0.052, -0.071, 0.196)),
            (0, -0.037, 0),
            0.068,
            0.037,
            PEARL,
            MILK,
        )
        feather(
            ear + Y * 0.024,
            ear + V((s * 0.05, -0.044, 0.15)),
            (0, 0, 0),
            0.027,
            0.029,
            OX,
            GOLD,
        )
        r.use(head)
        # Offset the nested lens layers along the surface normal so the
        # outer socket never hides the luminous slit.
        for col, y, h in [
            (INK, 0.179, 0.028),
            (FIRE, 0.195, 0.02),
            (HONEY, 0.208, 0.01),
        ]:
            p = skull + V((s * 0.022, y, 0.002))
            tube(p, p + V((s * 0.098, -0.046, 0.029)), h * 0.708, col, h, 6)
        pipe(
            [
                skull + V((s * 0.047, 0.18, -0.032)),
                skull + V((s * 0.129, 0.119, -0.006)),
                skull + V((s * 0.164, 0.045, 0.016)),
            ],
            0.018,
            MILK,
            6,
            0.029,
        )
        pipe(
            [
                skull + V((s * 0.024, 0.187, 0.046)),
                skull + V((s * 0.121, 0.137, 0.079)),
                skull + V((s * 0.163, -0.062, 0.113)),
            ],
            0.029,
            MILK,
            6,
            0.017,
        )
        p = skull + V((s * 0.067, 0.149, -0.078))
        tube(p, p + V((s * 0.005, 0.027, -0.063)), 0.021, WHITE, 0.003, 6)
    crest(0, 0.675, 0.79, 0.093, 0.133, 0.053, GOLD)
    crest(0, 0.747, 0.732, 0.057, 0.089, 0.035, MILK)
    ball((0, 0.744, 0.667), (0.071, 0.047, 0.049), PEARL, 7, 4)
    crest(0, 0.793, 0.656, 0.064, 0.049, 0.026, INK)
    r.new(
        "Jaw",
        skull + V((0, 0.04, -0.079)),
        head,
        idle=(0.082, 0, 0),
        draw=(-0.813, 0, 0),
        release=(0.168, 0, 0),
        hz=5.62,
    )
    ball((0, 0.693, 0.593), (0.087, 0.091, 0.039), BONE, 8, 4)
    ball((0, 0.703, 0.616), (0.06, 0.077, 0.021), FIRE, 8, 4)
    r.emitter((0, 0.787, 0.621))
    for s in SIDES:
        leg(
            r,
            s,
            "Fore",
            (s * 0.174, 0.277, 0.526),
            (s * 0.216, 0.171, 0.274),
            (s * 0.239, 0.404, 0.074),
            0.079,
            MILK,
            BONE,
            0 if s < 0 else pi,
        )
        leg(
            r,
            s,
            "Hind",
            (s * 0.161, -0.314, 0.479),
            (s * 0.189, -0.146, 0.261),
            (s * 0.212, -0.388, 0.074),
            0.078,
            PEARL,
            GOLD,
            pi if s < 0 else 0,
        )
    # A counterbalancing segmented tail uncoils as the forelegs crouch.
    nodes = [
        (-0.413, 0.477),
        (-0.573, 0.526),
        (-0.686, 0.613),
        (-0.739, 0.746),
        (-0.703, 0.882),
        (-0.592, 0.957),
        (-0.47, 0.953),
        (-0.381, 0.878),
    ]
    parent = 0
    for j, ((a, b), (c, d)) in enumerate(itertools.pairwise(nodes)):
        p = V((0, a, b))
        q = V((0, c, d))
        parent = r.new(
            f"Tail {j + 1}",
            p,
            parent,
            idle=(0.05, 0.037, 0.083),
            step=(0.069, 0.039, 0.027),
            draw=(0.087 if j < 4 else -0.123, 0.03, 0),
            release=(-0.14 if j < 3 else 0.074, 0, 0),
            phase=-j * 0.583,
            hz=3.19,
        )
        ball(p, 0.049, COAL, 7, 4)
        tube(p.lerp(q, 0.14), p.lerp(q, 0.88), 0.047, MILK, 0.054, 8)
        tube(p.lerp(q, 0.738), p.lerp(q, 0.862), 0.055, GOLD if j % 2 else BONE, n=8)
    pipe(
        [q - Y * 0.022, q + Y * 0.044 - Z * 0.069, q + Y * 0.037 - Z * 0.147],
        0.042,
        STEEL,
        7,
        0.003,
    )
    return r


def coil():
    r = Rig(
        10,
        "Blue induction weaver",
        (0, 0, 0.408),
        idle=(0.043, 0.038, 0.039),
        step=(0.073, 0.076, 0),
        draw=(-0.184, 0, 0),
        release=(0.246, 0, 0),
        hz=3.61,
    )
    ball((0, -0.16, 0.434), (0.227, 0.252, 0.202), BLUE, 12, 6)
    ring((0, -0.139, 0.432), Y, 0.208, 0.234, 0.037, DEEP, 14)
    ball((0, 0.132, 0.378), (0.208, 0.202, 0.16), DEEP, 11, 6)
    ring((0, 0.124, 0.377), X, 0.117, 0.15, 0.241, COPPER, 11)
    for s in SIDES:
        pivot((s * 0.199, -0.118, 0.445), s, 0.058, EDGE, COPPER)
        # Copper field windings lead to the live gimbals.
        p = V((s * 0.127, 0.112, 0.464))
        q = p + V((s * 0.144, 0.014, 0.167))
        tube(p, q, 0.036, INK, n=8)
        for j in range(7):
            t = 0.102 * j + 0.129
            tube(
                p.lerp(q, t),
                p.lerp(q, t + 0.079),
                0.046,
                COPPER if j < 6 else PEARL,
                n=8,
            )
        pipe(
            [
                q,
                q + Z * 0.074 - Y * 0.044,
                (s * 0.206, -0.031, 0.799),
                (s * 0.165, -0.047, 0.774),
            ],
            0.008,
            COPPER,
        )
        pipe(
            [
                (s * 0.102, 0.035, 0.461),
                (s * 0.102, -0.043, 0.605),
                (s * 0.08, -0.083, 0.681),
            ],
            0.032,
            STEEL,
        )
        for i in SIDES:
            leg(
                r,
                s,
                i,
                (s * 0.179, i * 0.13, 0.355),
                (s * 0.439, i * 0.379, 0.513),
                (s * 0.532, i * 0.455, 0.066),
                0.054,
                BLUE,
                DEEP,
                pi if i == s else 0,
                (s * 0.41, 1.0, 0),
            )
    head = r.new(
        "Face",
        (0, 0.231, 0.389),
        idle=(0.111, 0.103, 0.151),
        step=(-0.079, 0, 0),
        draw=(-0.118, 0, 0),
        hz=2.13,
    )
    ball((0, 0.304, 0.381), (0.154, 0.13, 0.127), BLUE, 10, 5)
    for s in SIDES:
        r.use(head)
        for j in range(3):
            lamp(
                (
                    s * (0.052 + 0.044 * (j % 2)),
                    0.428 - 0.019 * (j % 2),
                    0.375 + 0.045 * j,
                ),
                0.038 if not j else 0.02,
                DEEP,
            )
        root = V((s * 0.095, 0.371, 0.322))
        r.new(
            f"Hook.{s}",
            root,
            head,
            idle=(0.13, s * 0.172, 0),
            draw=(0.106, s * 0.734, 0),
            release=(-0.389, -s * 0.268, 0),
            hz=4.123,
        )
        pipe(
            [
                root,
                root + V((s * 0.063, 0.053, -0.064)),
                root + V((s * 0.044, 0.118, -0.107)),
                root + V((-0.04 * s, 0.127, -0.126)),
            ],
            0.036,
            STEEL,
            6,
            0.005,
        )
        ball(root + V((-0.046 * s, 0.057, -0.036)), (0.035, 0.051, 0.06), DEEP, 7, 4)
    p = V((0, -0.064, 0.775))
    r.new("Gimbal", p, spin=(0, 0, 1.79), draw=(0, 0, 2.83))
    ring(p, Y, 0.159, 0.184, 0.038, COPPER, 20)
    ring(p - Y * 0.018, Y, 0.164, 0.169, 0.009, HONEY, 20)
    for s in SIDES:
        pivot(p + X * 0.169 * s, s, 0.035, GOLD, OX)
    r.new("Armillary", p, spin=(3.28, 0, 0), draw=(2.12, 0, 0))
    ring(p, Z, 0.121, 0.142, 0.024, GOLD, 18)
    r.new("Inductor", p, spin=(0, 2.861, 0), draw=(0, 1.32, 0))
    ring(p, X, 0.094, 0.109, 0.019, PEARL, 17)
    ball(p, 0.069, FIRE, 9, 5)
    r.emitter(p)
    for axis in [X, Y, Z]:
        tube(p - axis * 0.083, p + axis * 0.083, 0.035, HONEY, n=7)
    return r


def heron():
    r = Rig(
        11,
        "Marsh heliograph",
        (0, 0, 0.548),
        idle=(0.056, 0.026, 0.013),
        step=(-0.063, 0.077, 0.027),
        draw=(0.173, 0, 0),
        release=(-0.206, 0, 0),
        hz=2.162,
    )
    shell(
        (0, 0, 0.539),
        [
            (-0.105, 0.094, 0.142, -0.042),
            (-0.057, 0.143, 0.236, 0.004),
            (0.026, 0.179, 0.272, 0),
            (0.105, 0.133, 0.178, -0.067),
            (0.114, 0.071, 0.124, -0.063),
        ],
        [BONE, HERB, LEAF, MOSS],
        12,
    )
    for s in SIDES:
        for i in SIDES:
            leg(
                r,
                s,
                i,
                (s * 0.117, i * 0.118, 0.525),
                (s * 0.163, i * 0.276, 0.307),
                (s * 0.201, i * 0.206, 0.041),
                0.037,
                LEAF,
                COPPER,
                pi if i == s else 0,
                (s * 0.327, 1, 0),
            )
        pivot((s * 0.149, 0.053, 0.602), s, 0.048, COPPER, HERB)
        wing = r.new(
            f"Wing.{s}",
            (s * 0.127, 0.049, 0.614),
            idle=(0.044, s * 0.1, 0),
            step=(0.086, s * 0.18, 0),
            draw=(-0.387, 0.29 * s, 0.781 * s),
            release=(0.16, -0.29 * s, 0),
            hz=2.218,
        )
        ball((s * 0.149, -0.103, 0.608), (0.064, 0.158, 0.084), LEAF, 9, 5)
        for j in range(4):
            p = V((s * (0.142 + 0.012 * j), -0.041, 0.644 - 0.022 * j))
            t = V((s * (0.167 + 0.037 * j), -0.433 + 0.024 * j, 0.558 - 0.031 * j))
            feather(
                p, t, (s * 0.022, 0, 0.041), 0.047, 0.02, HERB if j % 2 else LEAF, MOSS
            )
        r.new(
            f"Tail fan.{s}",
            (s * 0.053, -0.187, 0.582),
            wing,
            idle=(0.039, 0.021, 0.09),
            step=(0.176, 0, 0),
            draw=(-0.136, 0, s * 0.21),
        )
        feather(
            (s * 0.053, -0.187, 0.582),
            (s * 0.097, -0.536, 0.441),
            (0, 0, 0.043),
            0.069,
            0.032,
            MOSS,
            COAL,
        )
        r.new(
            f"Pendant.{s}",
            (s * 0.092, 0.175, 0.55),
            idle=(0.151, 0.084 * s, 0.060),
            step=(-0.298, 0.09, 0),
            draw=(-0.246, 0, 0),
            phase=s,
        )
        p = V((s * 0.092, 0.175, 0.55))
        pipe(
            [p, p + V((0.025 * s, 0.011, -0.131)), p + V((s * 0.014, 0.05, -0.241))],
            0.022,
            GOLD,
            5,
            0.009,
        )
    p = V((0, 0.178, 0.594))
    q = V((0, 0.239, 0.708))
    t = V((0, 0.198, 0.852))
    spine = r.new(
        "Breast",
        p,
        idle=(-0.092, 0, -0.041),
        step=(0.127, 0, 0),
        draw=(-0.693, 0, 0),
        release=(0.432, 0, 0),
        hz=2.171,
    )
    joint(p, q, 0.058, LEAF)
    r.new(
        "Neck",
        q,
        spine,
        idle=(0.092, 0.07, 0),
        step=(0.171, 0, 0),
        draw=(-0.306, 0, 0),
        release=(0.306, 0, 0),
        phase=1.64,
    )
    pivot(q, 1, 0.053, BONE, COPPER)
    joint(q, t, 0.049, COPPER)
    neck = r.new(
        "Telescope",
        t,
        spine + 1,
        idle=(-0.117, 0.081, 0.189),
        step=(-0.191, 0.066, -0.053),
        draw=(0.873, 0, 0),
        release=(-0.312, 0, 0),
        hz=2.027,
    )
    ball(t, (0.098, 0.106, 0.089), LEAF, 10, 6)
    for s in SIDES:
        pivot(t + X * s * 0.065, s, 0.048, COPPER, GOLD)
        tip = t + V((0.083 * s, -0.204, 0.178))
        feather(
            t + V((0.051 * s, -0.015, 0.038)),
            tip,
            (0, 0, 0.019),
            0.038,
            0.021,
            PEARL,
            COPPER,
        )
        pipe(
            [
                t + X * s * 0.051,
                q + V((s * 0.114, 0.015, 0.098)),
                q + V((0.092 * s, 0, 0.034)),
                q,
            ],
            0.008,
            COAL,
        )
    end = t + Y * 0.164
    tube(t, end, 0.069, STEEL, 0.046, n=12)
    for f in (0.51, 0.87):
        tube(t.lerp(end, f), t.lerp(end, f + 0.077), 0.067, BONE, n=11)
    lamp(end, 0.075, COPPER)
    r.emitter(end + Y * 0.058)
    for s in SIDES:
        p = t + V((s * 0.061, -0.063, 0))
        r.new(
            f"Lanyard.{s}",
            p,
            neck,
            idle=(0.21, 0.073, 0.107),
            step=(0.141, 0, 0.149),
            draw=(0.399, 0, 0.255 * s),
            hz=4.302,
            phase=s,
        )
        pipe(
            [
                p,
                p + V((s * 0.056, -0.016, -0.084)),
                p + V((s * 0.151, -0.091, -0.071)),
                p + V((s * 0.184, -0.182, -0.034)),
                p + V((s * 0.223, -0.259, -0.061)),
            ],
            0.014,
            HONEY,
            4,
            0.009,
        )
    return r
