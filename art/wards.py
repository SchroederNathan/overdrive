"""Architecture of the four wards. Run in an empty Blender scene via MCP.

Metres, door at -Y, sill at z=0. A 6m footing disappears into the hill.
In each ward the two houses, works and shop have the landings specified in
world/wards.rs. Keep the middle of each landing clear for the running lines.
"""

import sys
from contextlib import contextmanager
from math import sin, cos, pi, tau
from pathlib import Path

import bpy

sys.path.insert(0, str(Path(__file__).resolve().parent))
import frontier as kit
from terraces import finish
from frontier import begin, box, tube, wheel, solid, loft, fin
from basin import arc_band, path

SOOT, IRON, PEWTER, STEAM = "1B2032", "36445C", "69808C", "B5C6BD"
COAL, BOLE, CEDAR, OCHRE = "34212C", "653435", "9F5534", "DA813F"
COPPER, BRASS, GOLD, LEMON = "BD5A32", "DF993D", "F9C35C", "FFEBA0"
WAX, SHELL, CLAY, SAND = "FBE8C2", "E7CA9A", "B67C5B", "CF9A6F"
NAVY, TEAL, SURF, ICE = "183C4B", "197B81", "43B5AC", "7BFFFB"
RED, FIRE, PINK = "CA3528", "FF6C23", "CF2F59"
BASALT, SLATE, PLUM, IRIS, STAR = "2C2440", "555074", "633561", "9955B3", "F9A3FF"
SIGNS = [-1, 1]


# 0 silhouette, 1 close trim, 2 fabric, 3 rotor, 4 hot glass, 5 needle, 6 spill.
@contextmanager
def link(i):
    prev = kit.joint
    kit.joint = i
    yield
    kit.joint = prev


@contextmanager
def turn(a, x=0, y=0):
    start = len(kit.points)
    yield
    s, c = sin(a), cos(a)
    for i in range(start, len(kit.points)):
        u, v, z = kit.points[i]
        kit.points[i] = (u * c - v * s + x, u * s + v * c + y, z)


def lathe(x, y, profile, color, n=16, phase=0):
    rings = [
        [
            (x + r * cos(phase + k * tau / n), y + r * sin(phase + k * tau / n), z)
            for k in range(n)
        ]
        for z, r in profile
    ]
    if isinstance(color, list):
        color = [c for c in color for _ in range(n)] + [color[0], color[-1]]
    loft(rings, color)


def ring(x, y, z, r, h, c, n=16):
    tube((x, y, z - h * 0.5), (x, y, z + h * 0.5), r, c, n=n)


def rail(a, b, r, c):
    tube(a, b, r, c, n=5)


def crescent(x, y, z, r, width, thick, a, b, c, n=12):
    def strip(rad, t):
        return (x + rad * cos(t), z + rad * sin(t))

    for i in range(n):
        p = a + (b - a) * i / n
        q = a + (b - a) * (i + 1) / n
        fin(
            [strip(r, p), strip(r, q), strip(r - width, q), strip(r - width, p)],
            y,
            thick,
            c,
        )


def bell(x, y, z, s=1, color=LEMON):
    with link(1):
        lathe(
            x,
            y,
            [
                (z - 0.52 * s, 0.07 * s),
                (z - 0.34 * s, 0.26 * s),
                (z + 0.12 * s, 0.29 * s),
                (z + 0.35 * s, 0.06 * s),
            ],
            [BOLE, SOOT, BRASS],
            6,
        )
        for h in [-0.33, 0.08]:
            ring(x, y, z + h * s, 0.3 * s, 0.073 * s, BRASS, 6)
    with link(4):
        ring(x, y, z - 0.13 * s, 0.271 * s, 0.333 * s, color, 6)


def pipe(points, r, c, rim):
    # Bends share a mitred octagonal joint and a second band before the elbow.
    path(points, r, c, 8)
    with link(1):
        for p, q in zip(points, points[1:]):
            a, b = kit.V(p), kit.V(q)
            if (b - a).length < r * 0.72:
                continue
            d = (b - a).normalized()
            tube(a - d * 0.12 * r, a + d * 0.4 * r, r * 1.25, rim, n=8)
            tube(b - d * 0.33 * r, b + d * 0.12 * r, r * 1.15, rim, n=8)


def arch(x, y, b, w, h, depth, c):
    a = w * 0.5
    ridge = b + h - a
    fin(
        [(x - a, b), (x + a, b)]
        + [(x + a * cos(k * pi / 8), ridge + a * sin(k * pi / 8)) for k in range(9)],
        y,
        depth,
        c,
    )


def entry(x, y, w, paint=TEAL, top=3.35):
    # A recessed, round-topped timber gate with a fanlight, sill and brass lock.
    arch(x, y - 0.048, -0.35, w + 0.72, top + 0.72, 0.2, CLAY)
    arch(x, y - 0.15, -0.3, w + 0.37, top + 0.42, 0.16, BOLE)
    arch(x, y - 0.214, -0.22, w, top + 0.15, 0.13, SOOT)
    with link(1):
        arch(x, y - 0.29, -0.19, w - 0.13, top + 0.02, 0.04, paint)
        for j in [-0.26, 0, 0.26]:
            box(x + w * j, y - 0.336, 1.04, 0.045, 0.05, 2.43, NAVY)
        for j in [-1, 1]:
            for z in [0.46, 1.95]:
                box(x + w * j * 0.35, y - 0.36, z, w * 0.27, 0.065, 0.104, COAL)
        wheel(x + 0.22, y - 0.406, 1.17, 0.094, 0.09, GOLD, 8)
        box(x, y - 0.26, -0.24, w + 0.9, 1.1, 0.54, SAND, 0.1)
        box(x, y - 0.63, -0.54, w + 1.13, 1.31, 0.37, CLAY, 0.05)
        for j in range(5):
            a = (j + 0.5) * pi / 5
            with link(4):
                wheel(
                    x + cos(a) * 0.29 * w,
                    y - 0.36,
                    top - w * 0.5 - 0.06 + sin(a) * w * 0.29,
                    0.065 * w,
                    0.064,
                    LEMON,
                    6,
                )


def windows(y, z, xs, w, h, frame=BOLE, color=NAVY, caps=False):
    for x in xs:
        box(x, y - 0.046, z, w + 0.36, 0.19, h + 0.34, frame)
        box(x, y - 0.15, z, w, 0.08, h, color)
        with link(1):
            box(x, y - 0.208, z + 0.25 * h, w, 0.072, 0.077, SOOT)
            box(x, y - 0.202, z, 0.076, 0.081, h, SOOT)
            box(x, y - 0.212, z - h * 0.5 - 0.14, w + 0.64, 0.47, 0.147, frame, 0.041)
            if caps:
                # Folded shutters on the upper hinges.
                fin(
                    [
                        (x - w * 0.65, z + h * 0.5 + 0.1),
                        (x + w * 0.65, z + h * 0.5 + 0.1),
                        (x + w * 0.63, z + h * 0.5 + 0.24),
                        (x - w * 0.63, z + h * 0.5 + 0.24),
                    ],
                    y - 0.41,
                    0.72,
                    CEDAR,
                )
                for s in SIGNS:
                    rail(
                        (x + s * w * 0.44, y - 0.175, z + 0.1),
                        (x + s * w * 0.44, y - 0.702, z + h * 0.5 + 0.1),
                        0.047,
                        COAL,
                    )


def shade(x, y, z, w, d, paint, panels=5):
    # Scalloped cloth on a bent pair of brackets. End points stay stitched.
    with link(1):
        for sign in SIGNS:
            a = x + sign * (w * 0.5 - 0.16)
            path([(a, y, z - 1.5), (a, y - d, z - 0.72), (a, y, z - 0.02)], 0.058, BOLE)
        rail(
            (x - w * 0.54, y - d, z - 0.72),
            (x + w * 0.54, y - d, z - 0.72),
            0.059,
            BRASS,
        )
    with link(2):
        for j in range(panels):
            a = x + w * (j / panels - 0.5)
            b = a + w / panels
            paint2 = paint if j % 2 == 0 else WAX
            for s, t in [(1, 0.045), (-1, -0.018)]:
                pts = [
                    (u, y - v * d, z + e + t)
                    for v, e in [(0, 0), (0.41, -0.48), (1, -0.72)]
                    for u in [a, b]
                ]
                solid(pts, [(0, 2, 3, 1)[::s], (2, 4, 5, 3)[::s]], paint2)
            fin(
                [
                    (a, z - 0.7),
                    (b, z - 0.7),
                    (b - 0.034, z - 0.92),
                    ((a + b) * 0.5, z - 1.024),
                    (a + 0.034, z - 0.92),
                ],
                y - d,
                0.064,
                paint2,
            )


def copper_gauge(x, y, z, r):
    for dy, d, c in [
        (0, 1.16, NAVY),
        (0.12, 1.04, BRASS),
        (0.18, 0.95, COAL),
        (0.23, 0.87, WAX),
    ]:
        wheel(x, y - dy * r, z, r * d, 0.22 * r, c, 24)
    with link(1):
        for k in range(13):
            a = pi * (-0.23 + 1.46 * k / 12)
            p = lambda t: (x + r * t * cos(a), y - r * 0.355, z + r * t * sin(a))
            rail(
                p(0.81),
                p(0.58 if k % 3 == 0 else 0.688),
                r * 0.029,
                RED if k < 3 else COAL,
            )
        wheel(x, y - 0.44 * r, z, r * 0.158, 0.13 * r, COPPER)
    with link(5):
        fin(
            [
                (x - 0.24 * r, z - 0.06 * r),
                (x - 0.08 * r, z - 0.212 * r),
                (x + 0.45 * r, z + 0.61 * r),
            ],
            y - 0.39 * r,
            0.052 * r,
            RED,
        )


def parapet(w, d, h, base, edge):
    box(0, 0, h - 0.47, w + 0.22, d + 0.22, 0.41, base, 0.18)
    box(0, 0, h - 0.19, w + 0.51, d + 0.51, 0.28, edge, 0.21)
    box(0, 0, h - 0.07, w + 0.08, d + 0.08, 0.14, base, 0.16)


def pottery(x, y, z, s, paint):
    lathe(
        x,
        y,
        [
            (z - 0.05 * s, 0.23 * s),
            (z + 0.26 * s, 0.39 * s),
            (z + 0.57 * s, 0.41 * s),
            (z + 0.8 * s, 0.26 * s),
            (z + 0.98 * s, 0.18 * s),
            (z + 1.02 * s, 0.232 * s),
        ],
        [paint, paint, GOLD, paint, COAL],
        8,
    )


def adobe(tall):
    w, h = (8, 12) if tall else (10, 9)
    begin("Exchange • Surveyor's loft" if tall else "Exchange • Sailmaker's house")
    box(0, 0, (h - 6.5) / 2, w, 8, h + 5.5, WAX if tall else SHELL, 0.39)
    parapet(w, 8, h, SAND, WAX)
    box(0, 0, -1.78, w + 0.12, 8.11, 4.26, CLAY, 0.32)
    box(0, 0, 3.95, w + 0.14, 8.14, 0.22, SAND, 0.18)
    entry(-1.31, -4, 1.86, RED if tall else TEAL)
    shade(2, -4.19, 3.77, 3.33, 1.45, TEAL if tall else RED)
    windows(-4, 1.79, [2], 2.36, 1.61)
    for k in range(1, 3 if tall else 2):
        z = 2.42 + 3.51 * k
        windows(-4, z, [-1.58, 1.55], 1.24, 1.87, BOLE, TEAL, True)
        with turn(pi):
            windows(-4, z, [-1.85, 0.53], 1.1, 1.54, CLAY, NAVY)
        for s in SIGNS:
            with turn(pi * 0.5 * s):
                windows(-w * 0.5, z, [-1.62, 1.62], 1.34, 1.68, CEDAR, NAVY)
    # Projecting timber balcony, clothes drying in the wind.
    box(-1.55, -4.54, 4.86, 3.34, 1.51, 0.27, BOLE, 0.074)
    shade(-1.55, -4.03, 7.62, 3.52, 1.5, RED if tall else OCHRE)
    with link(1):
        for i in range(9):
            box(i * 0.379 - 3.06, -5.19, 5.38, 0.108, 0.115, 0.99, CEDAR)
        box(-1.55, -5.19, 5.893, 3.34, 0.155, 0.17, BOLE)
        for x in [-2.87, -0.27]:
            rail((x, -3.83, 3.77), (x, -5.14, 4.79), 0.108, BOLE)
        for y in SIGNS:
            for x in range(-3, 4):
                box(x, 4 * y, h - 1, 0.21, 0.76, 0.22, BOLE, 0.01)
        for i in range(3):
            pottery(
                1.15 + i * 0.67, -4.55, 0.01, 0.73 + i * 0.19, [TEAL, CEDAR, RED][i]
            )
        for i in range(6):
            box(
                -w * 0.5 + 0.22,
                -3.9,
                1.2 + i * 0.54,
                0.75 - 0.28 * (i % 2),
                0.21,
                0.44,
                SAND,
                0.03,
            )
        for x in [-2.82, 0.11]:
            bell(x, -4.36, 2.41, 0.83)
    with turn(pi):
        pipe(
            [
                (2.61, -4.22, -2),
                (2.61, -4.22, h - 2.3),
                (2.34, -4.22, h - 1.9),
                (1.8, -4.22, h - 1.9),
                (1.8, -3.7, h - 1.9),
            ],
            0.17,
            TEAL,
            BRASS,
        )
        shade(-1.62, -4.06, 3.78, 3.13, 1.03, RED, 3)
        entry(-1.62, -4, 1.57, CEDAR, 2.73)
    finish()


def cistern():
    begin("Exchange • Bronze lung")
    box(0, 0, -1.62, 10, 10, 8.76, NAVY, 0.86)
    box(0, 0, 2.74, 10.32, 10.32, 0.52, BRASS, 0.97)
    lathe(
        0,
        0,
        [
            (2.93, 4.97),
            (4.24, 4.56),
            (5.1, 4.68),
            (6.6, 5.17),
            (9, 5.39),
            (11.6, 5.14),
            (13.9, 4.75),
            (15.32, 4.38),
            (16.6, 3.54),
            (18.1, 3.37),
            (19.94, 4.7),
        ],
        [IRON, TEAL, NAVY, TEAL, SURF, TEAL, COPPER, COPPER, BRASS, TEAL],
        20,
    )
    for z, r in [
        (4.08, 4.89),
        (6.71, 5.33),
        (11.51, 5.32),
        (14.27, 4.97),
        (18.05, 3.6),
    ]:
        ring(0, 0, z, r, 0.35, COAL, 20)
        ring(0, 0, z + 0.06, r + 0.045, 0.136, BRASS, 20)
    parapet(10, 10, 21, TEAL, BRASS)
    for a in [0, pi * 0.5, pi, pi * 1.5]:
        with turn(a):
            for u in [-4.37, 4.37]:
                box(u, -4.52, 10.07, 0.84, 0.83, 19.87, NAVY, 0.1)
                for z in [4.17, 11.56, 18.1]:
                    box(u, -4.52, z, 1.02, 1.02, 0.41, COPPER, 0.1)
            if a in [0, pi]:
                # A reading on both sides, linked to the flanged return line.
                wheel(0, -5.19, 9.36, 2.9, 0.84, TEAL, 24)
                copper_gauge(0, -5.7, 9.36, 2.27)
                pipe(
                    [
                        (-3.81, -5.43, -3),
                        (-3.81, -5.43, 14.76),
                        (-3.2, -5.43, 15.67),
                        (-2.27, -5.43, 15.95),
                        (0, -5.43, 15.95),
                        (0, -5.02, 16.47),
                        (0, -2.75, 16.47),
                    ],
                    0.43,
                    COPPER,
                    COAL,
                )
                with link(1):
                    for i in [-1, 1]:
                        for k in range(10):
                            box(i * 4.36, -5, 5 + k * 1.5, 0.38, 0.19, 0.19, GOLD)
                entry(0, -5.0, 2.05, NAVY, 2.55)
            else:
                for s in SIGNS:
                    x = s * 2.57
                    pipe(
                        [
                            (x, -3.5, 7.35),
                            (x, -5.33, 7.35),
                            (x, -5.87, 8.11),
                            (x, -5.87, 12.71),
                            (x, -5.11, 13.49),
                            (x, -3.5, 13.49),
                        ],
                        0.67,
                        COPPER,
                        NAVY,
                    )
                with link(4):
                    for k in range(5):
                        box(0, -5.34, 8 + k * 0.89, 1.08, 0.25, 0.41, ICE)
    finish()


def clothesline():
    begin("Exchange • Laundry")
    box(0, 0, -1.13, 7, 5, 9.56, CLAY, 0.27)
    box(0, 0, 2.01, 7.1, 5.08, 3.8, WAX, 0.21)
    parapet(7, 5, 4.5, BOLE, SAND)
    windows(-2.5, 1.96, [-1.24], 3, 2.06, BOLE, NAVY)
    entry(1.95, -2.5, 1.43, CEDAR, 2.93)
    shade(-1.22, -2.58, 3.57, 3.94, 1.5, TEAL)
    for j in SIGNS:
        with turn(j * pi * 0.5):
            rail((-2, -3.65, 3.87), (0, -3.81, 3.56), 0.041, BOLE)
            rail((0, -3.81, 3.56), (2, -3.65, 3.87), 0.041, BOLE)
            with link(2):
                for k, c in enumerate([TEAL, RED, WAX, OCHRE, WAX]):
                    x = -1.53 + 0.75 * k
                    z = 3.54 + abs(x) * 0.151
                    box(
                        x,
                        -3.81 + 0.081 * abs(x),
                        z - 0.55 + 0.16 * (k % 2),
                        0.64,
                        0.084,
                        1.12 - 0.29 * (k % 2),
                        c,
                        tilt=0.068,
                    )
    with link(1):
        for k in range(4):
            pottery(
                k * 0.73 - 2.49,
                -2.96,
                -0.08,
                0.69 + (k % 3) * 0.23,
                [COPPER, BRASS, TEAL, CEDAR][k],
            )
        bell(0.49, -2.83, 2.31, 0.87)
    with turn(pi):
        shade(0, -2.49, 3.82, 5.36, 1.23, RED)
        windows(-2.5, 1.92, [-1.3, 1.3], 1.8, 1.78, CEDAR, NAVY)
    finish()


def eaves(w, d, z, c, edge, depth=1.46):
    # Each row follows a catenary. The swept-up outside corners leave the
    # central landing level and the approach across each face unobstructed.
    for a in range(4):
        b, h = (w, d) if a % 2 == 0 else (d, w)
        with turn(pi * 0.5 * a):

            def pt(i, t):
                x = i / 5 - 1
                return (
                    (b / 2 + 0.83 - 1.09 * t) * x,
                    -(h / 2 + 0.83 - 1.09 * t),
                    z - 0.06 - depth * (1 - t**1.68) + (0.81 - 0.45 * t) * abs(x) ** 4,
                )

            for i in range(10):
                for j in range(3):
                    p, q = j / 3, (j + 1) / 3
                    r = [pt(i, p), pt(i + 1, p), pt(i + 1, q), pt(i, q)]
                    solid(r, [(0, 1, 2, 3)], c)
                    solid([(x, y, z - 0.084) for x, y, z in r], [(3, 2, 1, 0)], COAL)
                r1, r2 = pt(i, 0), pt(i + 1, 0)
                rail(r1, r2, 0.112, edge)
                with link(1):
                    for j in range(3):
                        rail(
                            pt(i, j / 3),
                            pt(i, (j + 1) / 3),
                            0.044,
                            edge if i in [0, 5] else NAVY,
                        )
                    rail((r1[0], -h / 2, z - depth - 0.54), r1, 0.069, BOLE)
            rail(pt(0, 0), pt(0, 1), 0.125, edge)
    box(0, 0, z - 0.14, w - 0.16, d - 0.16, 0.28, edge, 0.09)


def dorm(tall):
    begin("Air mail • Signal spire" if tall else "Air mail • Weather office")
    w, h = (8, 12) if tall else (10, 9)
    color = RED if tall else TEAL
    box(0, 0, (h - 7) / 2, w, 8, h + 5, SHELL if tall else WAX, 0.16)
    box(0, 0, -0.5, w + 0.12, 8.11, 8.82, BOLE, 0.17)
    for a in range(4):
        u = 4 if a % 2 else w * 0.5
        with turn(pi * 0.5 * a):
            y = -(w / 2 if a % 2 else 4)
            for s in SIGNS:
                x = (u - 0.39) * s
                box(x, y - 0.077, 1.06, 0.5, 0.55, 10.04, RED, 0.048)
                for z in [0.2, 3.94, 5.85]:
                    box(x, y - 0.13, z, 0.63, 0.62, 0.34, BOLE)
            box(0, y - 0.21, 4.07, 2 * u, 0.5, 0.39, COAL)
            box(0, y - 0.17, 4.26, 2 * u, 0.49, 0.18, OCHRE)
            if a % 2:
                for s in SIGNS:
                    rail(
                        (s * (u - 0.47), y - 0.29, 0.05),
                        (-s * (u - 0.47), y - 0.29, 4.01),
                        0.176,
                        COPPER,
                    )
                with link(1):
                    wheel(0, y - 0.33, 2.03, 0.58, 0.18, SOOT, 8)
                    wheel(0, y - 0.45, 2.03, 0.36, 0.15, GOLD, 8)
            else:
                entry(0, y - 0.08, 1.79, color, 3.17)
                windows(y - 0.08, 1.97, [-u + 1.51, u - 1.51], 1.12, 1.74, CEDAR, SURF)
            n = 2 if tall else 3
            for j in range(n):
                x = (j - (n - 1) * 0.5) * 2.21
                arch(x, y - 0.068, 4.94, 1.73, 4.97 if tall else 2.88, 0.17, CEDAR)
                arch(x, y - 0.16, 5.13, 1.42, 4.58 if tall else 2.51, 0.11, NAVY)
                with link(1):
                    h1 = 4.17 if tall else 2.27
                    arch(x, y - 0.247, 5.24, 1.18, h1, 0.086, SURF)
                    box(x, y - 0.303, 5.21 + 0.5 * h1, 0.091, 0.086, h1, COAL)
                    box(x, y - 0.312, 5.28 + 0.61 * h1, 1.29, 0.064, 0.09, COAL)
                    box(x, y - 0.252, 5.06, 1.82, 0.52, 0.19, CEDAR)
    eaves(w, 8, h, color, BOLE, 1.93 if tall else 1.18)
    if tall:
        eaves(w, 8, 4.93, color, COPPER, 0.99)
    else:
        shade(0, -4.27, 4, 3.86, 1.55, RED)
    for s in SIGNS:
        bell(s * 1.52, -4.48, 3.34, 1.18)
    finish()


def turbine():
    begin("Air mail • Spoon windmill")
    box(0, 0, -1.42, 10, 10, 8.81, BOLE, 0.86)
    lathe(
        0,
        0,
        [
            (2.08, 5.21),
            (4.56, 5.15),
            (11, 4.32),
            (13, 5.19),
            (17.5, 5.06),
            (19, 4.5),
            (20.65, 3.41),
            (21, 3.32),
        ],
        [STEAM, SHELL, COPPER, WAX, TEAL, TEAL, BRASS],
        16,
        pi / 16,
    )
    for z, r, c in [
        (2.87, 5.36, COPPER),
        (11.91, 5.02, BOLE),
        (12.56, 5.21, BRASS),
        (17.47, 5.15, BOLE),
        (18.11, 5.05, COPPER),
    ]:
        ring(0, 0, z, r, 0.32, c, 16)
    for k in range(12):
        with turn(tau * k / 12):
            arch(0, -5.05, 13.37, 1.84, 3.41, 0.31, CEDAR)
            arch(0, -5.26, 13.56, 1.54, 3.02, 0.17, NAVY)
            with link(1):
                arch(0, -5.362, 13.66, 1.28, 2.8, 0.092, TEAL)
                box(0, -5.43, 14.99, 0.088, 0.118, 2.75, GOLD)
            rail((-0.945, -5.72, 13.625), (0.945, -5.72, 13.625), 0.065, BOLE)
            rail((-0.93, -5.72, 12.54), (-0.93, -5.72, 13.625), 0.08, BOLE)
            box(0, -5.32, 12.46, 3.07, 1.24, 0.24, CEDAR)
    for k in range(8):
        with turn(tau * (k + 0.5) / 8):
            tube((0, -5.11, -1), (0, -4.4, 11.88), 0.63, CEDAR, tip=0.314, n=5)
            with link(1):
                rail((0, -5.11, 17.53), (0, -3.23, 20.93), 0.106, BRASS)
    for a in [0, pi * 0.5, pi, 1.5 * pi]:
        with turn(a):
            entry(0, -5.02, 2.16, RED, 3.39)
            for j in range(3):
                wheel(0, -4.89 + j * 0.14, 5.54 + j * 1.88, 0.626, 0.48, TEAL, 12)
    # A forward cantilever takes the hub well clear of the roof.
    wheel(0, -5.63, 16.04, 1.18, 2.67, BOLE)
    with link(3):
        for y, r, c in [
            (-6.73, 1.54, COPPER),
            (-7.04, 1.16, GOLD),
            (-7.31, 0.86, BOLE),
            (-7.5, 0.53, RED),
        ]:
            wheel(0, y, 16.04, r, 0.41, c, 16)
        for i in range(4):
            a = tau * i / 4

            def pt(u, v, y=-6.97):
                return (u * cos(a) + v * sin(a), y, 16.04 - u * sin(a) + v * cos(a))

            rail(pt(0, 0), pt(0.5, 7.47), 0.193, COPPER)
            sections = [
                (-0.49, 0.45, 3.22),
                (-1.02, 1.18, 4.86),
                (-1.44, 1.95, 7.89),
                (-1.22, 2.05, 9.57),
                (-0.81, 1.73, 10.42),
                (-0.12, 0.81, 11.05),
            ]
            pts = [
                p
                for lo, hi, v in sections
                for p in (
                    pt(lo, v, -6.81),
                    pt((lo + hi) * 0.5, v, -7.49),
                    pt(hi, v, -7.11),
                )
            ]
            for m in range(len(sections) - 1):
                for j in range(2):
                    k = m * 3 + j
                    panel = [pts[t] for t in [k, k + 1, k + 4, k + 3]]
                    solid(
                        panel,
                        [(0, 1, 2, 3)],
                        ([WAX, SHELL] if m < 3 else [RED, COPPER])[j],
                    )
                    solid(
                        [(x, y + 0.085, z) for x, y, z in panel], [(3, 2, 1, 0)], CLAY
                    )
                for j in [0, 2]:
                    rail(pts[m * 3 + j], pts[m * 3 + 3 + j], 0.076, CEDAR)
    finish()


def post():
    begin("Air mail • Post box")
    box(0, 0, -1.12, 7, 5, 9.61, TEAL, 0.46)
    for a in [0, pi]:
        with turn(a):
            for j in SIGNS:
                x = j * 2.4
                wheel(x, -2.54, 2.12, 0.86, 0.27, BOLE, 14)
                wheel(x, -2.72, 2.12, 0.71, 0.19, BRASS, 14)
                wheel(x, -2.84, 2.12, 0.53, 0.16, NAVY, 14)
            entry(0, -2.5, 1.57, RED, 2.74)
            bell(0, -2.94, 3.44, 0.96)
    for a in [pi * 0.5, -pi * 0.5]:
        with turn(a):
            windows(-3.53, 1.95, [-0.86, 0.86], 1.05, 1.2, WAX, NAVY)
    eaves(7, 5, 4.5, RED, BOLE, 1.19)
    finish()


def shift_clock(x, y, z, r):
    for delta, radius, c in [
        (0, 1.21, COAL),
        (0.109, 1.105, COPPER),
        (0.252, 1, BRASS),
        (0.33, 0.93, COAL),
        (0.398, 0.86, SHELL),
    ]:
        wheel(x, y - delta * r, z, r * radius, r * 0.14, c, 24)
    with link(1):
        for i in range(12):
            a = tau * i / 12
            p = lambda d: (x + r * cos(a) * d, y - 0.51 * r, z + r * sin(a) * d)
            rail(p(0.77), p(0.625), 0.043 * r, COAL)
        wheel(x, y - 0.57 * r, z, 0.15 * r, 0.135 * r, RED, 10)
    for joint, v, w in [(5, 0, 0.73), (7, -0.451, 0.36)]:
        with link(joint):
            rail(
                (x, y - r * 0.5, z),
                (x + v * r, y - r * 0.5, z + w * r),
                0.061 * r,
                COAL,
            )


def factory(tall):
    begin("Foundry • Shift bell" if tall else "Foundry • Bending shop")
    w, h = (8, 12) if tall else (10, 9)
    box(0, 0, (h - 6.52) / 2, w, 8, h + 5.41, COPPER if tall else PEWTER, 0.18)
    parapet(w, 8, h, IRON, OCHRE)
    for a in range(4):
        u = 4 if a % 2 else w * 0.5
        y = -(w * 0.5 if a % 2 else 4)
        with turn(a * pi * 0.5):
            box(0, y, -1.6, u * 2.036, 0.34, 4.23, COAL)
            for j in [-u + 0.27, u - 0.27]:
                box(j, y - 0.12, (h - 5.2) * 0.5, 0.52, 0.52, h + 4.06, IRON, 0.05)
                with link(1):
                    for z in [1.1, 1.54, 4.48, h - 1.3]:
                        wheel(j, y - 0.408, z, 0.119, 0.085, BRASS, 6)
            with link(1):
                for j in range(-7, 8):
                    box(
                        j * (u - 0.66) / 7,
                        y - 0.011,
                        (h - 4.92) * 0.5,
                        0.104,
                        0.165,
                        h + 3.59,
                        BOLE if tall else IRON,
                    )
            box(0, y - 0.11, 4.82, 2 * u, 0.46, 0.51, IRON)
            if a % 2:
                for j in SIGNS:
                    rail(
                        (j * (u - 0.53), y - 0.33, 0.33),
                        (-j * (u - 0.53), y - 0.33, 4.62),
                        0.14,
                        COAL,
                    )
                pipe(
                    [
                        (-2.75, y - 0.53, -3),
                        (-2.75, y - 0.53, 5.32),
                        (-2.16, y - 0.53, 5.93),
                        (1.82, y - 0.53, 5.93),
                        (2.32, y - 0.53, 6.41),
                        (2.32, y - 0.53, h - 1.73),
                        (2.32, y + 0.27, h - 1.73),
                    ],
                    0.34,
                    COPPER if not tall else PEWTER,
                    SOOT,
                )
                if tall:
                    windows(y - 0.14, 8.66, [-1.36, 0.25], 1.02, 1.75, SOOT, OCHRE)
            else:
                # Broken concertina shutters with a ribbon of warm working light.
                box(0, y - 0.36, 1.99, 5.46, 0.34, 4.43, BOLE, 0.05)
                box(0, y - 0.58, 1.847, 5, 0.18, 4.24, SOOT)
                # A bank of firebrick arches behind a blackened safety
                # grille. The moving light and bed of coals use link four.
                for i in [-1, 0, 1]:
                    x = i * 1.41
                    arch(x, y - 0.69, -0.31, 1.45, 2.41, 0.13, COAL)
                    arch(x, y - 0.751, -0.19, 1.29, 2.13, 0.12, COPPER)
                    with link(4):
                        arch(x, y - 0.82, 0.057, 1.095, 1.67, 0.085, FIRE)
                    for j in [-1, 1]:
                        box(x + 0.226 * j, y - 0.924, 0.822, 0.073, 0.131, 1.59, COAL)
                    box(x, y - 0.927, 0.71, 1.32, 0.098, 0.078, IRON)
                    with link(1):
                        for k in range(4):
                            box(
                                x - 0.461 + k * 0.29,
                                y - 0.878,
                                0.202 + 0.051 * (k % 2),
                                0.286,
                                0.13,
                                0.218 + 0.124 * (k % 2),
                                BOLE,
                                0.058,
                                tilt=0.047,
                            )
                box(0, y - 0.94, 0.009, 5.31, 1.34, 0.316, COAL, 0.128)
                box(0, y - 1.34, 0.227, 5.13, 0.268, 0.22, IRON, 0.032)
                for k in [-1, 1]:
                    box(k * 2.3, y - 0.83, 0.81, 0.31, 0.55, 1.67, IRON, 0.044)
                    for j in range(3):
                        wheel(
                            k * 2.31, y - 1.13, 0.36 + j * 0.51, 0.078, 0.079, GOLD, 6
                        )
                if not tall:
                    # A cantilevered rust-red loading canopy.
                    fin(
                        [(-3.57, 4.12), (3.57, 4.12), (3.39, 4.35), (-3.39, 4.35)],
                        y - 1.13,
                        1.96,
                        COPPER,
                    )
                    for k in [-1, 1]:
                        rail(
                            (k * 3.38, y - 0.14, 3.17),
                            (k * 3.38, y - 1.91, 4.16),
                            0.13,
                            IRON,
                        )
                    with link(1):
                        for j in range(-6, 7):
                            box(j * 0.508, y - 1.17, 4.359, 0.069, 1.98, 0.077, BOLE)
                    box(0, y - 2.09, 4.164, 7.26, 0.169, 0.294, SOOT, 0.044)
                for j in range(5):
                    box(
                        0,
                        y - 0.752,
                        3.85 - j * 0.474,
                        4.83,
                        0.31,
                        0.432,
                        IRON if j % 2 else PEWTER,
                    )
                for j in SIGNS:
                    box(j * 2.42, y - 0.67, 1.92, 0.26, 0.44, 4.14, OCHRE)
                    bell(j * 2.76, y - 0.721, 4.03, 1.3, FIRE)
                if tall:
                    shift_clock(0, y - 0.32, 8.04, 2.11)
                else:
                    windows(y - 0.14, 6.53, [-2.61, 0, 2.61], 1.94, 1.63, IRON, GOLD)
                with link(1):
                    for k in range(7):
                        box(
                            k * 0.713 - 2.17,
                            y - 0.936,
                            1.947,
                            0.36,
                            0.049,
                            0.41,
                            GOLD,
                            tilt=-0.13,
                        )
    finish()


def kiln():
    begin("Foundry • Bessemer furnace")
    box(0, 0, -2.37, 10, 10, 7.24, IRON, 0.61)
    lathe(
        0,
        0,
        [
            (1, 5.42),
            (3.77, 5.43),
            (5, 4.38),
            (6.9, 4.28),
            (7.78, 5.18),
            (9.2, 5.2),
            (17.33, 5.04),
            (18.69, 4.46),
            (20, 3.69),
            (21, 3.72),
        ],
        [BOLE, COPPER, IRON, COPPER, CEDAR, COPPER, CEDAR, COPPER, IRON],
        20,
    )
    for z, r in [
        (1.18, 5.6),
        (4.37, 5.29),
        (7.85, 5.39),
        (9.13, 5.4),
        (13.33, 5.34),
        (17.2, 5.27),
        (19.36, 4.32),
        # The closed top of the last collar sits just below the extractor.
        (20.71, 4.12),
    ]:
        ring(0, 0, z, r, 0.53, SOOT, 20)
        ring(0, 0, z, r + 0.041, 0.31, IRON, 20)
    for k in range(16):
        with turn(tau * k / 16):
            box(0, -5.35, 8.1, 2.52, 1.69, 0.22, OCHRE)
            rail((-1.21, -6, 8.2), (-1.21, -6, 9.36), 0.079, COAL)
            rail((-1.22, -6, 9.32), (1.22, -6, 9.32), 0.072, GOLD)
            with link(1):
                for z in [13.34, 17.16]:
                    box(0, -5.22, z, 0.49, 0.37, 0.73, SOOT, 0.03)
                    wheel(0, -5.49, z, 0.15, 0.177, OCHRE, 6)
                rail((0, -4.2, 6.55), (0, -6, 8.1), 0.095, SOOT)
    for a in [pi * 0.5, -pi * 0.5]:
        with turn(a):
            for s in SIGNS:
                x = 2.81 * s
                pipe(
                    [
                        (x, -3.42, 15),
                        (x, -5.2, 15),
                        (x, -6.14, 16.04),
                        (x, -6.14, 23.61 + (s + 1) * 1.71),
                    ],
                    0.73,
                    IRON,
                    COAL,
                )
                for dz in [18.5, 21.1, 23.5]:
                    ring(x, -6.14, dz, 0.782, 0.39, COPPER, 10)
                with link(4):
                    ring(x, -6.14, 23.68 + (s + 1) * 1.71, 0.46, 0.14, FIRE, 8)
                pipe(
                    [
                        (x, -5.76, -1),
                        (x, -5.76, 2.29),
                        (x, -5.21, 2.85),
                        (x, -3.36, 2.85),
                    ],
                    0.52,
                    IRON,
                    SOOT,
                )
    for a in [0, pi]:
        with turn(a):
            for i, (r, c) in enumerate([(2.35, SOOT), (2.1, IRON), (1.89, BOLE)]):
                wheel(0, -5.05 - 0.26 * i, 3.53, r, 0.76, c, 16)
            with link(4):
                wheel(0, -5.92, 3.53, 1.51, 0.21, FIRE, 16)
                wheel(0, -6.05, 3.53, 1.17, 0.096, LEMON, 16)
            for i in range(7):
                x = (i - 3) * 0.39
                box(x, -6.124, 3.56, 0.131, 0.21, 3.41, COAL, 0.038)
            for s in SIGNS:
                pipe(
                    [
                        (3.48 * s, -4.1, 9.91),
                        (3.48 * s, -4.8, 10.62),
                        (3.48 * s, -4.8, 16.45),
                        (3.48 * s, -3.41, 16.45),
                    ],
                    0.414,
                    OCHRE,
                    IRON,
                )
            with link(6):
                for i in range(3):
                    box(
                        0,
                        -5.35 - i * 0.28,
                        2.23 - i * 0.16,
                        1.61,
                        0.46,
                        0.28,
                        OCHRE,
                        0.05,
                    )
                for i in [-1, 0, 1]:
                    x = i * 0.336
                    tube(
                        (x, -6.28, -1.32),
                        (x, -6.13, 2.14),
                        0.267,
                        LEMON if not i else FIRE,
                        tip=0.205,
                        n=5,
                    )
            with link(1):
                for j in range(4):
                    for k in range(-3, 4):
                        x = k * 0.72 + j % 2 * 0.36
                        box(
                            x,
                            -5.117 + x * x * 0.103,
                            14.42 + j * 0.582,
                            0.67,
                            0.125,
                            0.49,
                            [CEDAR, COPPER, "AE4931"][abs(j + k) % 3],
                            turn=x * 0.195,
                        )
    finish()


def haul():
    begin("Foundry • Coal tender")
    # A siding ends in rubber stops. Rails meet the wheel treads even
    # where the ballast sinks into the ground on the back of the hill.
    box(0, 0, -1.34, 9.81, 6.57, 2.42, IRON, 0.39)
    for j in range(11):
        box((j - 5) * 0.888, 0, -0.104, 0.431, 6.23, 0.26, CEDAR, 0.036)
    for k in [-1, 1]:
        box(0, k * 2.64, 0.059, 9.62, 0.269, 0.214, PEWTER, 0.031)
        for j in [-1, 1]:
            box(j * 4.27, k * 2.64, 0.387, 0.44, 0.491, 0.66, OCHRE, 0.04)
            box(j * 4.01, k * 2.64, 0.521, 0.131, 0.55, 0.419, SOOT, 0.052)
    box(0, 0, -2, 7, 5, 6.6, COAL, 0.13)
    box(0, 0, 2.71, 6.86, 4.73, 3.13, OCHRE, 0.29)
    box(0, 0, 4.26, 7.15, 5.08, 0.49, IRON, 0.083)
    for a in [0, pi]:
        with turn(a):
            box(0, -2.39, 2.91, 6.8, 0.22, 1.77, COPPER)
            for j in range(5):
                box(-3.17 + j * 1.585, -2.55, 2.84, 0.184, 0.27, 2.47, BOLE)
            box(0, -2.51, 1.66, 7.2, 0.41, 0.46, PEWTER)
            for j in range(3):
                x = -2.23 + j * 2.23
                for k, (r, c) in enumerate(
                    [(1.08, COAL), (0.868, PEWTER), (0.69, IRON), (0.35, OCHRE)]
                ):
                    wheel(x, -2.53 - k * 0.097, 1.24, r, 0.21, c, 14)
            rail((-2.23, -2.946, 1.011), (2.23, -2.946, 1.011), 0.121, BRASS)
            with link(1):
                for i in range(9):
                    box(i * 0.75 - 3, -2.746, 1.66, 0.363, 0.09, 0.46, COAL, tilt=0.14)
    for s in SIGNS:
        with turn(pi * 0.5 * s):
            windows(-3.46, 2.91, [0], 2.84, 1.24, BOLE, SOOT)
            with link(1):
                for k in range(4):
                    box(0, -3.69, 2.41 + k * 0.322, 2.78, 0.166, 0.146, IRON)
    finish()


def star(x, y, z, r):
    with link(4):
        for a in [0, pi * 0.5]:

            def p(u, v):
                return (
                    x + r * (u * cos(a) + v * sin(a)),
                    z + r * (-u * sin(a) + v * cos(a)),
                )

            fin([p(-0.242, 0), p(0, 1), p(0.242, 0), p(0, -1)], y, 0.17 * r, ICE)
        wheel(x, y - 0.12 * r, z, r * 0.23, 0.082 * r, "FEFFF5", 8)


def sanctuary(tall):
    begin("Vigil • Pagoda" if tall else "Vigil • House of vows")
    w, h = (8, 12) if tall else (10, 9)
    box(0, 0, (h - 6.48) / 2, w, 8, h + 5.47, BASALT if tall else SLATE, 0.26)
    for z in [0.37, 4.56] + ([8.41] if tall else []):
        box(0, 0, z, w + 0.18, 8.18, 0.34, PLUM, 0.24)
        box(0, 0, z + 0.18, w + 0.28, 8.28, 0.125, BRASS, 0.23)
    for a in range(4):
        b, d = (4, w * 0.5) if a % 2 else (w * 0.5, 4)
        with turn(a * pi * 0.5):
            for s in SIGNS:
                x = s * (b - 0.63)
                box(x, -d - 0.08, 3.51, 0.51, 0.48, 10.27, PLUM, 0.091)
                ring(x, -d - 0.14, 0.83, 0.37, 0.44, GOLD, 8)
                bell(x, -d - 0.49, 3.39, 1.18, STAR if tall else LEMON)
            if a % 2 == 0:
                for ix in SIGNS:
                    box(ix * 0.99, -d - 0.19, 2.11, 1.88, 0.28, 4.69, PLUM)
                    box(ix * 0.99, -d - 0.37, 2.11, 1.52, 0.126, 4.09, BASALT)
                    with link(1):
                        box(ix * 1.76, -d - 0.49, 2.12, 0.091, 0.127, 3.98, BRASS)
                arc_band(0, -d - 0.51, 2.56, 1.41, 0.149, 0.158, GOLD, 16)
                star(0, -d - 0.66, 2.55, 0.92)
            else:
                windows(-d, 2.46, [-1, 1], 1.16, 2.45, PLUM, BASALT)
                with link(1):
                    for x in [-1, 1]:
                        for i in SIGNS:
                            box(
                                x + i * 0.28, -d - 0.201, 2.46, 0.052, 0.105, 2.27, GOLD
                            )
            for z in [6.14, 9.44] if tall else [6.21]:
                windows(-d, z, [-1.92, 0, 1.92], 1.28, 1.89, PLUM, IRIS)
                with link(1):
                    for k in range(-3, 4):
                        box(k * 0.97, -d - 0.5, z - 0.55, 0.122, 0.186, 0.96, BRASS)
                    box(0, -d - 0.514, z - 0.16, 6.24, 0.21, 0.17, BOLE)
    eaves(w, 8, h, SLATE if tall else PLUM, BRASS, 1.49)
    eaves(w + 0.92, 8.92, 5.34, PLUM if tall else BASALT, BRASS, 1.17)
    if tall:
        eaves(w + 0.46, 8.46, 8.88, BASALT, COPPER, 1.16)
    finish()


def idol():
    begin("Vigil • Lantern bearer")
    box(0, 0, -1.15, 10, 10, 9.66, BASALT, 0.96)
    for i, z in enumerate([0.44, 1.17, 3.63, 4.31]):
        box(
            0,
            0,
            z,
            10.33 - i * 0.19,
            10.33 - i * 0.19,
            0.68,
            SLATE if i % 2 == 0 else GOLD,
            1.11,
        )
    lathe(
        0,
        0.0,
        [
            (4.5, 5.18),
            (7.47, 4.69),
            (12.46, 4.05),
            (15.07, 5.32),
            (16.09, 4.31),
            (18.48, 4.15),
            (20.31, 3.21),
            (21, 3.16),
        ],
        [SLATE, PLUM, BASALT, BRASS, BASALT, SLATE, BASALT],
        12,
        pi / 12,
    )
    for j in range(12):
        with turn(tau * (j + 0.5) / 12):
            # Fluted drapery with a gilt hem.
            fin(
                [(-0.86, 4.71), (0.71, 4.71), (0.14, 11.76)],
                -4.45,
                0.66,
                PLUM if j % 3 else SLATE,
            )
            rail((-0.8, -4.48, 4.73), (0.14, -4.32, 11.76), 0.089, BRASS)
    for a in [0, pi]:
        with turn(a):
            # Lean the halo out over the mask to leave the crown unobstructed.
            arc_band(0, -2.12, 16.01, 5.01, 0.421, 0.63, BRASS, 24, tilt=0.356)
            arch(0, -3.83, 14.22, 5.13, 6.39, 0.71, PLUM)
            arch(0, -4.23, 14.57, 4.63, 5.66, 0.52, BRASS)
            arch(0, -4.62, 14.72, 4.06, 5.05, 0.35, "130D28")
            for j in SIGNS:
                with link(4):
                    fin(
                        [(j * 0.2, 16.32), (j * 1.53, 16.95), (j * 0.52, 15.96)],
                        -4.87,
                        0.22,
                        ICE,
                    )
                tube(
                    (j * 3.43, -2.89, 14.09),
                    (j * 4.67, -4.16, 9.9),
                    1.47,
                    PLUM,
                    tip=1.03,
                    n=8,
                )
                tube(
                    (j * 4.65, -4.15, 10.21),
                    (j * 2.36, -6.18, 10.76),
                    1.19,
                    SLATE,
                    tip=0.92,
                    n=8,
                )
                tube((j * 2.58, -6, 10.64), (j * 2.24, -6.34, 10.72), 1.08, GOLD, n=8)
                tube(
                    (j * 2.44, -6.19, 10.61),
                    (j * 0.61, -6.61, 10.88),
                    0.65,
                    IRON,
                    tip=0.46,
                    n=7,
                )
                lathe(
                    j * 3.98,
                    -3.37,
                    [(13.08, 1.36), (13.57, 1.83), (14.73, 1.41), (15.57, 0.24)],
                    [BRASS, BASALT, SLATE],
                    8,
                )
                with link(1):
                    for i in range(4):
                        rail(
                            (j * 1.69, -6.16 - 0.33 * i, 10.46),
                            (
                                j * (0.62 - 0.07 * i),
                                -6.14 - 0.33 * i,
                                11.51 - 0.082 * i,
                            ),
                            0.153,
                            STEAM,
                        )
                    rail((0, -4.83, 12.64), (j * 3.48, -3.77, 14.74), 0.187, GOLD)
                bell(j * 4.22, -5.18, 8.34, 1.97, STAR)
            star(0, -6.65, 13.32, 1.654)
            arc_band(0, -6.55, 13.32, 1.32, 0.113, 0.1, BRASS, 16)
            for j in SIGNS:
                with link(1):
                    for i in range(4):
                        wheel(
                            j * (0.73 + i * 0.83),
                            -4.824 + i * 0.26,
                            13.1 + 0.39 * i,
                            0.212,
                            0.213,
                            BRASS,
                            8,
                        )
            box(0, -5.06, 2.16, 3.54, 0.327, 2.31, BASALT, 0.09)
            star(0, -5.31, 2.14, 0.86)
    finish()


def brazier():
    begin("Vigil • Alms house")
    box(0, 0, -1.32, 7, 5, 9.97, BASALT, 0.55)
    for j in [0, pi]:
        with turn(j):
            arch(0, -2.51, -0.72, 2.34, 4.29, 0.26, BRASS)
            arch(0, -2.72, -0.73, 1.94, 4.02, 0.2, PLUM)
            star(0, -2.92, 1.85, 0.67)
            for s in SIGNS:
                x = s * 2.34
                box(x, -2.57, 1.34, 0.37, 0.47, 4.92, SLATE, 0.067)
                bell(x, -2.99, 2.28, 1.64, LEMON)
    for a in [pi * 0.5, -pi * 0.5]:
        with turn(a):
            crescent(0, -3.62, 1.96, 1.33, 0.31, 0.28, 0.92 * pi, 2.08 * pi, GOLD)
            star(0, -3.83, 2.13, 0.72)
    eaves(7, 5, 4.5, PLUM, BRASS, 1.15)
    finish()


def bake():
    adobe(False)
    adobe(True)
    cistern()
    clothesline()
    dorm(False)
    dorm(True)
    turbine()
    post()
    factory(False)
    factory(True)
    kiln()
    haul()
    sanctuary(False)
    sanctuary(True)
    idol()
    brazier()
    assert len(kit.models) == 16, (
        "fix: keep the four building types in world/wards.rs in order"
    )
    scene = bpy.data.scenes.new("OVERSLOP • The four wards")
    scene.display.shading.color_type = "MATERIAL"
    for i, (name, obj) in enumerate(kit.objects):
        scene.collection.objects.link(obj)
        obj.location = ((i % 4) * 24, (i // 4) * 21, 0)
        obj["model_id"] = 102 + i
        obj["landing"] = [9.0, 12.0, 21.0, 4.5][i % 4]
    scene.view_layers[0].update()
    bpy.data.libraries.write(str(kit.OUT / "Wards.blend"), {scene}, compress=True)
    (kit.OUT / "wards.bin").write_bytes(b"".join(kit.models))


if __name__ == "__main__":
    bake()
