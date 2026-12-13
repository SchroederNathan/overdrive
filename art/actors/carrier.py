"""Quarry carrier. A walking kiln with a tipping salvage cage."""

from math import cos, sin, tau

from frontier import box, loft, tube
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
    RED,
    RUST,
    SIDES,
    STEEL,
    TIN,
    X,
    ball,
    lamp,
    pipe,
    pivot,
    ring,
)
from .rig import AXLE, ROLLER, TREAD, Rig, track

CHERRY, TOMATO, GLASS, SKY = "A93429", "E3533B", "263440", "81BAC2"


def running_gear(r):
    # Paired shoes share a bone. A four-piece dark inner track closes
    # the clearances between moving pads at the end of each run.
    for s in SIDES:
        x = s * 0.303
        box(x, 0, 0.194, 0.194, 2 * AXLE, 0.277, INK, 0.023)
        box(x, 0, 0.194, 0.202, 2 * AXLE, 0.184, STEEL, 0.021)
        for j in SIDES:
            ring((x, j * AXLE, 0.194), X, 0.121, 0.158, 0.183, INK, 18)
    for n in range(20):
        phase = (n + 0.5) * tau / 20
        c, pitch = track(phase)
        r.new(f"Shoe pair {n + 1}", c, kind=TREAD, phase=phase)
        axis = V((0, cos(pitch), sin(pitch)))
        down = axis.cross(X)
        for s in SIDES:
            p = c + X * s * 0.303

            def plate(w, d, z, q, paint, p=p, axis=axis, down=down):
                loft(
                    [
                        [
                            p + axis * (u * d) + X * (v * w) + down * height
                            for u, v in [(-1, -1), (-1, 1), (1, 1), (1, -1)]
                        ]
                        for height in [q, z]
                    ],
                    paint,
                )

            plate(0.114, 0.049, -0.017, 0.013, COAL)
            plate(0.097, 0.021, 0.012, 0.024, STEEL)
            cap = p + X * s * 0.11
            tube(cap, cap + X * s * 0.012, 0.019, BONE, n=6)
    for j, y in enumerate([-AXLE, -0.089, 0.089, AXLE]):
        big = j in (0, 3)
        radius = 0.139 if big else 0.078
        p = V((0, y, 0.194 if big else 0.134))
        r.new(f"Wheel pair {j}", p, kind=ROLLER, hz=2 if big else 4)
        tube(p - X * 0.343, p + X * 0.343, 0.067, STEEL, n=8)
        for s in SIDES:
            for f, d, q, mat in [
                (0.23, 0.165, 1, INK),
                (0.381, 0.034, 0.856, STEEL),
                (0.408, 0.012, 0.698, BONE),
                (0.419, 0.009, 0.58, COAL),
                (0.426, 0.009, 0.291, COPPER),
            ]:
                tube(p + X * s * f, p + X * s * (f + d), radius * q, mat, n=12)
            for t in range(6 if big else 4):
                a = t * tau / (6 if big else 4)
                d = p + X * s * 0.423 + V((0, sin(a), cos(a))) * (0.48 * radius)
                tube(d, d + X * s * 0.008, radius * 0.089, TIN, n=5)
    r.use()


def cab(r):
    # Wraparound glass protected by painted pillars, bolted runners,
    # amber hazard lamps and a pair of outboard inspection mirrors.
    box(0, 0.157, 0.578, 0.412, 0.346, 0.427, CHERRY, 0.058)
    box(0, 0.173, 0.674, 0.426, 0.326, 0.226, INK, 0.048)
    box(0, 0.17, 0.678, 0.437, 0.344, 0.173, GLASS, 0.061)
    for s in SIDES:
        x = 0.211 * s
        box(x, 0.173, 0.661, 0.021, 0.034, 0.211, OX)
        box(x, 0.276, 0.652, 0.024, 0.026, 0.213, RED)
        box(x, 0.154, 0.531, 0.024, 0.244, 0.139, RED, 0.011)
        box(x * 1.042, 0.105, 0.556, 0.019, 0.076, 0.018, TIN, 0.006)
        pipe(
            [(x, 0.291, 0.573), (x * 1.331, 0.292, 0.601), (x * 1.331, 0.292, 0.737)],
            0.009,
            STEEL,
        )
        box(x * 1.337, 0.29, 0.695, 0.051, 0.021, 0.114, OX, 0.009)
        box(x * 1.337, 0.304, 0.695, 0.044, 0.016, 0.096, TIN, 0.006)
        box(x * 1.044, 0.183, 0.438, 0.045, 0.284, 0.027, STEEL, 0.012)
        for j in range(4):
            y = 0.37 + j * 0.046
            box(s * 0.184, y, 0.493, 0.023, 0.021, 0.069, INK, 0.007)
    box(0, 0.159, 0.791, 0.457, 0.411, 0.043, TOMATO, 0.048)
    box(0, 0.339, 0.682, 0.024, 0.033, 0.202, RED)
    for s in SIDES:
        box(s * 0.143, 0.341, 0.684, 0.021, 0.031, 0.186, RED)
        for j in range(2):
            a = V((s * (0.128 - 0.048 * j), 0.344, 0.738))
            tube(a, a + V((-s * 0.061, 0, -0.085)), 0.006 if not j else 0.003, SKY, n=4)
        lamp((s * 0.139, 0.311, 0.832), 0.041, OX)
        tube((s * 0.139, 0.31, 0.754), (s * 0.139, 0.31, 0.833), 0.025, STEEL)
    for j in range(3):
        box(0, 0.072 + j * 0.061, 0.815, 0.342, 0.039, 0.017, RED, 0.009)


def hopper(r):
    p = V((0, -0.387, 0.539))
    r.new(
        "Tip cage",
        p,
        idle=(0.028, 0, 0),
        step=(0.097, 0, 0),
        draw=(0.683, 0, 0),
        release=(-0.053, 0, 0),
        hz=5.49,
    )
    box(0, -0.218, 0.559, 0.518, 0.406, 0.061, OX, 0.013)
    box(0, -0.218, 0.588, 0.532, 0.409, 0.019, STEEL)
    r.emitter((0, 0.022, 0.929))
    # Riveted cage, expanding toward the lip.
    for j in range(4):
        t = j / 3
        w = 0.259 + 0.064 * t
        d = 0.194 + 0.046 * t
        z = 0.591 + t * 0.31
        for s in SIDES:
            box(s * w, -0.218, z, 0.028, d * 2, 0.037, STEEL if j == 3 else COAL)
            box(
                0,
                -0.218 + s * d,
                z,
                w * 2 + 0.022,
                0.031,
                0.037,
                STEEL if j == 3 else COAL,
            )
            for i in SIDES:
                q = V((s * w, -0.218 + i * d, z))
                tube(q, q + X * 0.024 * s, 0.012, TIN, n=6)
    for j in [-1, 0, 1]:
        for s in SIDES:
            a = V((0.257 * s, -0.218 + 0.194 * j, 0.56))
            q = V((0.321 * s, -0.218 + 0.24 * j, 0.919))
            tube(a, q, 0.022, COAL, n=5)
            if not j:
                tube(
                    (0, -0.218 + 0.194 * s, 0.561),
                    (0, -0.218 + 0.24 * s, 0.92),
                    0.022,
                    COAL,
                    n=5,
                )
    for i in range(5):
        x = (i - 2) * 0.083
        ball(
            (x, -0.237 + 0.04 * sin(i * 7), 0.627),
            (0.097, 0.144, 0.099),
            RUST if i % 2 else COAL,
            7,
            4,
        )
        ring(
            (x, -0.222, 0.686),
            V((1, i - 2, 1)),
            0.051,
            0.084,
            0.032,
            COPPER if i % 2 else STEEL,
            8,
        )
    r.use()


def kiln():
    r = Rig(
        9,
        "The rolling smelter",
        (0, 0, 0.341),
    )
    running_gear(r)
    box(0, 0, 0.314, 0.547, 0.769, 0.149, STEEL, 0.046)
    box(0, -0.131, 0.398, 0.427, 0.629, 0.164, RUST, 0.056)
    for s in SIDES:
        box(0.314 * s, 0, 0.393, 0.249, 0.591, 0.028, COAL, 0.012)
        for j in range(3):
            box(0.314 * s, 0.171 * (j - 1), 0.414, 0.158, 0.031, 0.028, GOLD, 0.011)
        for j in range(2):
            y = -0.134 - j * 0.201
            p = V((s * 0.202, y, 0.473))
            tube(p, p + X * s * 0.146, 0.092, RED, 0.076, 11)
            ring(p + X * s * 0.144, X, 0.057, 0.083, 0.022, COPPER, 12)
            tube(p + X * s * 0.146, p + X * s * 0.167, 0.057, FIRE, 0.048, 11)
            tube(p + X * s * 0.165, p + X * s * 0.175, 0.041, HONEY, 0.037, 11)
        pivot((s * 0.189, 0.323, 0.424), s, 0.072, BONE, COPPER)
    hopper(r)
    cab_joint = r.new(
        "Cab springs",
        (0, 0.17, 0.381),
        idle=(0.013, 0, 0),
        step=(0.052, 0.038, 0),
        draw=(0.092, 0, 0),
        release=(-0.117, 0, 0),
        hz=8.31,
    )
    cab(r)
    # Vented hood tapers toward the cab.
    box(0, 0.422, 0.511, 0.347, 0.316, 0.204, RED, 0.061)
    for i in range(4):
        box(0, 0.354 + i * 0.049, 0.619, 0.213, 0.026, 0.019, RUST, 0.007)
    for j in SIDES:
        # Upper and lower firebrick jaws share a pair of bearings.
        p = V((0, 0.407, 0.472))
        r.new(
            "Grate" if j < 0 else "Hood",
            p,
            cab_joint,
            idle=(0.071 * j, 0, 0),
            step=(0.04 * j, 0, 0),
            draw=(0.399 * j, 0, 0),
            release=(-0.125 * j, 0, 0),
            hz=6.4,
        )
        box(0, 0.529, 0.472 + j * 0.086, 0.342, 0.19, 0.073, RUST, 0.021)
        box(0, 0.59, 0.472 + j * 0.088, 0.391, 0.103, 0.065, STEEL, 0.019)
        box(0, 0.605, 0.472 + j * 0.114, 0.33, 0.081, 0.032, TIN, 0.012)
        for i in range(5):
            x = (i - 2) * 0.066
            z = 0.472 + j * 0.068
            tube((x, 0.622, z), (x, 0.631, z - 0.043 * j), 0.023, PEARL, 0.009, 6)
        for s in SIDES:
            pipe(
                [
                    (s * 0.152, 0.411, 0.472),
                    (s * 0.18, 0.508, 0.472 + 0.074 * j),
                    (s * 0.18, 0.602, 0.472 + 0.034 * j),
                ],
                0.026,
                STEEL,
                6,
            )
            tube(
                (s * 0.153, 0.635, 0.472 + j * 0.09),
                (s * 0.153, 0.65, 0.472 + j * 0.09),
                0.011,
                COAL,
                n=5,
            )
    r.use(cab_joint)
    lamp((0, 0.557, 0.472), 0.106, OX)
    for s in SIDES:
        ball((s * 0.088, 0.589, 0.472), (0.059, 0.027, 0.052), FIRE, 9, 4)
        ball((s * 0.091, 0.605, 0.472), (0.043, 0.013, 0.044), HONEY, 8, 4)
    return r
