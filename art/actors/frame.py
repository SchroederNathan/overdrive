"""Shared load-bearing components of the salvage suits and the two titans."""

import itertools
from math import pi

from frontier import box, loft, tube
from mathutils import Vector as V

from .enamel import (
    BONE,
    COAL,
    INK,
    PEARL,
    SIDES,
    STEEL,
    TIN,
    X,
    Y,
    Z,
    ball,
    crest,
    pipe,
    pivot,
    shell,
)
from .rig import FOOT, LOWER, UPPER


def sleeve(a, b, r, mat, tip=None):
    # A flared collar, inset seam, three gently curved plates and lip.
    v = [
        (0.0, 0.74, INK),
        (0.076, 0.86, COAL),
        (0.15, 0.92, mat),
        (0.242, 1.0, mat),
        (0.62, 0.97, mat),
        (0.86, 0.84, mat),
        (0.914, 0.87, STEEL),
        (1.0, 0.701, STEEL),
    ]
    tip = r if tip is None else tip

    def radius(t, q):
        return (r + (tip - r) * t) * q

    for (f, w, color), (g, u, _) in itertools.pairwise(v):
        tube(a.lerp(b, f), a.lerp(b, g), radius(f, w), color, radius(g, u), 8)


def boot(p, w, s, mat, edge, light=False):
    # Inset toe, separated heel and a thick sole. The asphalt contact
    # plane is z=0 at the local ankle, including in a banked stance.
    x, y, z = p
    y += w * 0.439
    a = w * (0.794 if light else 0.984)
    b = w * (1.484 if light else 1.56)
    pts = [
        (-0.632, -1),
        (0.632, -1),
        (0.834, -0.738),
        (1, 0.614),
        (0.816, 0.903),
        (0.456, 1),
        (-0.456, 1),
        (-0.816, 0.903),
        (-1, 0.614),
        (-0.834, -0.738),
    ]

    def shape(h, scale, stretch, shift):
        return [(x + a * scale * i, y + b * (stretch * j + shift), h) for i, j in pts]

    if light:
        loft([shape(0.001, 1, 1, 0), shape(z * 0.342, 0.954, 0.929, 0)], COAL)
        loft(
            [
                shape(z * 0.301, 0.921, 0.926, 0),
                shape(z * 0.551, 0.834, 0.908, 0.02),
                shape(z * 0.846, 0.602, 0.458, -0.193),
            ],
            mat,
        )
    else:
        for j in range(5):
            box(
                x,
                y + b * (j * 0.381 - 0.771),
                z * 0.084,
                a * 1.739,
                b * 0.263,
                z * 0.168,
                INK,
                w * 0.073,
            )
        loft([shape(z * 0.135, 1, 1, 0), shape(z * 0.374, 1, 1, 0)], COAL)
        loft(
            [
                shape(z * 0.369, 0.974, 0.969, 0),
                shape(z * 0.647, 0.901, 0.872, -0.03),
                shape(z * 0.829, 0.771, 0.627, -0.221),
            ],
            edge,
        )
        box(
            x, y + b * 0.748, z * 0.524, a * 1.477, b * 0.241, z * 0.2, STEEL, w * 0.087
        )
    loft(
        [
            shape(z * 0.474, 0.926, 0.519, -0.317),
            shape(z * 0.908, 0.841, 0.48, -0.296),
            shape(z * 1.179, 0.621, 0.348, -0.332),
        ],
        mat,
    )
    pivot(p, s, w * 0.396, STEEL, edge)
    for i in SIDES:
        tube(
            p + X * w * 0.379 * i,
            p + V((w * 0.819 * i, w * 0.102, -z * 0.54)),
            w * 0.213,
            mat,
            w * 0.134,
            6,
        )


def legs(r, width, hip_z, w, mat, edge, knee_paint):
    heavy = r.kind in (3, 12, 13)
    runner = r.kind == 8
    shell(
        (0, 0, hip_z),
        [
            (-0.071, width * 0.49, 0.043, 0.007),
            (-0.023, width, 0.071, 0.02),
            (0.042, width * 1.063, 0.083, 0),
            (0.074, width * 0.934, 0.064, 0),
        ],
        [INK, mat, COAL],
        8,
    )
    crest(0, 0.087, hip_z + 0.009, width * 1.033, 0.122, 0.043, edge)
    for s in SIDES:
        r.use()
        phase = pi if s > 0 else 0
        hip = V((s * width, 0, hip_z))
        knee = V(
            (s * width * 1.236, 0.089 if heavy else 0.082, 0.268 if runner else 0.254)
        )
        foot = V((s * width * 1.477, -0.024, 0.077 if heavy else 0.058))
        ball(hip, w * 0.891, INK, 8, 4)
        thigh = r.new(f"Thigh.{s}", hip, kind=UPPER, phase=phase)
        pivot(hip, s, w * 0.774, COAL, STEEL)
        sleeve(hip, knee, w, mat, w * 0.812)
        pipe(
            [
                hip + X * s * w * 0.609,
                hip.lerp(knee, 0.39) + X * s * w * 0.981,
                hip.lerp(knee, 0.831) + X * s * w * 0.753,
            ],
            w * 0.106,
            edge,
        )
        if r.kind == 2:
            tube(
                hip.lerp(knee, 0.464),
                hip.lerp(knee, 0.592),
                w * 0.968,
                BONE,
                w * 0.932,
                n=8,
            )
        shin = r.new(f"Calf.{s}", knee, thigh, kind=LOWER, phase=phase)
        pivot(knee, s, w * 0.806, STEEL, TIN)
        sleeve(knee, foot, w * 0.833, mat, w * (0.849 if heavy else 0.643))
        wall = knee.y + 0.62 * w
        crest(knee.x, wall, knee.z, w * 1.338, w * 1.561, 0.808 * w, INK)
        crest(
            knee.x,
            wall + w * 0.194,
            knee.z,
            w * 1.131,
            w * 1.377,
            0.633 * w,
            knee_paint,
        )
        if heavy:
            for u in SIDES:
                p = knee + V((u * w * 0.368, w * 1.128, 0))
                tube(p, p + Y * w * 0.083, w * 0.083, edge, n=6)
            box(foot.x, foot.y, foot.z + 0.031, 1.408 * w, 0.123, 0.024, edge, 0.037)
        elif runner:
            p = knee.lerp(foot, 0.25)
            tube(p, foot, w * 0.477, INK, n=7)
            tube(p + Y * 0.017, foot + Y * 0.022, w * 0.522, mat, w * 0.29, 7)
        else:
            for j in range(4):
                t = 0.463 + j * 0.111
                tube(
                    knee.lerp(foot, t),
                    knee.lerp(foot, t + 0.093),
                    w * (0.764 - 0.032 * j),
                    PEARL if j % 2 else BONE,
                    w * (0.748 - 0.032 * j),
                    8,
                )
        r.new(f"Boot.{s}", foot, shin, kind=FOOT, phase=phase)
        boot(foot, w * (1.21 if runner else 1.046), s, mat, edge, not heavy)


def bellows(p, q, w, n=5):
    tube(p, q, w * 0.844, INK, n=9)
    for i in range(n):
        t = i / n
        tube(
            p.lerp(q, t),
            p.lerp(q, t + 0.713 / n),
            w * (0.857 + 0.125 * t),
            COAL,
            w * (0.924 + 0.125 * t),
            9,
        )


def hand(r, parent, wrist, s, w, cover, knuckle, *, close=0.42, long=1.0, fingers=True):
    # Dorsal plate mounted on the wrist. Three articulated fingers and
    # one opposing thumb curl toward the palm, with visible joint gaps.
    stem = r.new(
        f"Wrist.{s}",
        wrist,
        parent,
        idle=(0.104, -s * 0.077, 0.054),
        step=(0.102, 0.049 * s, 0.11),
        draw=(0.429, -s * 0.339, s * 0.174),
        release=(-0.239, s * 0.233, -s * 0.141),
        hz=3.8,
        phase=s,
    )
    pivot(wrist, s, w * 0.528, STEEL, knuckle)
    c = wrist + V((0, w * 0.151, -w * 0.696))
    ball(c, (w * 0.774, w * 0.681, w * 0.909), COAL, 8, 5)
    box(c.x, c.y - w * 0.341, c.z, w * 1.466, w * 0.87, w * 1.469, cover, w * 0.294)
    palm = c - Z * w * 0.55
    if fingers:
        r.new(
            f"Fingers.{s}",
            palm,
            stem,
            idle=(0.126, 0.034, 0),
            step=(0.103, 0.014, 0),
            draw=(0.414, 0, 0),
            release=(-0.221, 0, 0),
            phase=s,
            hz=3.82,
        )
    for j in (-1, 0, 1):
        p = palm + X * (w * j * 0.469)
        q = p + V((j * 0.056, close * 0.717, -0.628)) * w * long
        t = q + V((j * 0.031, 0.343 + 0.437 * close, -0.482 + 0.329 * close)) * w * long
        if r.kind in (2, 3, 8) and s == (-1 if r.kind == 8 else 1) and j == 0:
            r.emitter(t)
        ball(p - Y * w * 0.204, w * 0.253, knuckle, 6, 4)
        tube(p, q, w * 0.227, STEEL, w * 0.221, 6)
        tube(p.lerp(q, 0.824), q, w * 0.232, INK, n=6)
        tube(q, t, w * 0.216, cover, w * 0.16, 6)
    r.use(stem)
    p = c + V((-s * w * 0.582, w * 0.113, 0))
    q = p + V((-s * 0.389, 0.633, -0.326)) * w
    tube(p, q, w * 0.31, cover, w * 0.269, 6)
    tube(q, q + V((s * 0.338, 0.173, -0.527)) * w, w * 0.263, STEEL, w * 0.19, 6)
    return stem
