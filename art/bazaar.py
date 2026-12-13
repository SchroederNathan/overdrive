"""The water exchange. Run in Blender 5.2 via Blender MCP.

Brass taps, enamel cups and a citrus stand for the eight southern decks.
Metres, Z up, customer on -Y. Liquid, suspended mugs, canvas and sign are
separate motion groups on the baked mesh (see ink.wgsl and basin.wgsl).
"""

import sys
from math import cos, sin, tau
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import bpy
import frontier as kit
from actors.enamel import (
    FIRE,
    GOLD,
    HONEY,
    INK,
    MILK,
    SEA,
    SKY,
    X,
    Y,
    Z,
    ball,
    pipe,
    ring,
    shell,
)
from frontier import begin, box, fin, finish, loft, solid, tube, wheel
from mathutils import Vector as V

BRASS, COPPER, RUST, OX = "CA7C23", "A85D33", "8B4438", "442435"
PIPE, GREEN, GLASS = "337D78", "41A996", "78F8FF"
LIME, JAM, RUBY = "A1C937", "D53138", "932F2F"
OAK, WOOD, WAX, ROPE = "64383A", "B96734", "DE9458", "DFB26D"
SLAB, SAND, SEAM, RIM = "C4A98D", "F8DBAB", "695359", "F9E5BC"
SIDES = (-1, 1)


def turned(x, y, rows, colors, n=10):
    shell((x, y, 0), [(z, r, r, 0) for z, r in rows], colors, n)


def cistern():
    # Octagonal stepped stone. The dark bronze liner hides the water edge
    # even when the camera looks straight down into the bowl.
    turned(
        0,
        0,
        [
            (0, 1.105),
            (0.094, 1.105),
            (0.14, 1.018),
            (0.154, 0.933),
            (0.184, 0.937),
            (0.21, 0.901),
            (0.457, 0.901),
            (0.487, 0.963),
            (0.536, 0.963),
        ],
        [SEAM, SAND, RIM, OX, SLAB, SLAB, SEAM, MILK],
        8,
    )
    ring((0, 0, 0.564), Z, 0.812, 0.955, 0.088, RIM, 8)
    ring((0, 0, 0.562), Z, 0.778, 0.829, 0.073, SEA, 8)
    ring((0, 0, 0.597), Z, 0.815, 0.853, 0.029, GOLD, 8)
    for i in range(8):
        a = tau * i / 8
        axis = V((cos(a), sin(a), 0))
        pt = axis * 0.837 + Z * 0.345
        box(*pt, 0.137, 0.146, 0.326, SAND, 0.014, turn=a)
        box(*(pt + axis * 0.073), 0.045, 0.133, 0.202, BRASS, turn=a)
        box(*(pt + axis * 0.096), 0.019, 0.084, 0.138, SEA, turn=a)
        # Inlaid tile band on each face, with brass ends.
        a += tau / 16
        axis = V((cos(a), sin(a), 0))
        box(*(axis * 0.837 + Z * 0.339), 0.018, 0.524, 0.16, SEAM, turn=a)
        box(*(axis * 0.848 + Z * 0.339), 0.012, 0.482, 0.116, PIPE, turn=a)
        for s in SIDES:
            box(
                *(axis * 0.858 + Z * 0.339 + s * Z.cross(axis) * 0.207),
                0.014,
                0.033,
                0.121,
                GOLD,
                turn=a,
            )
    kit.joint = 1
    turned(0, 0, [(0.533, 0.811), (0.559, 0.811)], "29BDCD", 8)
    kit.joint = 0
    turned(
        0,
        0,
        [
            (0.542, 0.274),
            (0.613, 0.274),
            (0.659, 0.224),
            (0.729, 0.148),
            (0.821, 0.331),
            (0.94, 0.454),
            (0.983, 0.453),
        ],
        [SEA, BRASS, PIPE, SEA, GREEN, BRASS],
        12,
    )
    ring((0, 0, 0.993), Z, 0.401, 0.461, 0.049, HONEY, 12)
    kit.joint = 1
    turned(0, 0, [(0.983, 0.422), (1.001, 0.427)], "44DDDD", 12)
    kit.joint = 0
    turned(
        0,
        0,
        [
            (0.997, 0.171),
            (1.062, 0.129),
            (1.107, 0.12),
            (1.175, 0.081),
            (3.257, 0.081),
            (3.286, 0.12),
            (3.366, 0.102),
            (3.46, 0.021),
        ],
        [BRASS, GOLD, BRASS, PIPE, SEA, GOLD, HONEY],
        10,
    )
    for z in (1.254, 1.427, 1.51, 1.94, 2.126, 2.672, 3.016, 3.212):
        turned(
            0,
            0,
            [(z - 0.039, 0.096), (z + 0.022, 0.096), (z + 0.044, 0.088)],
            [BRASS, HONEY],
            8,
        )


def tap(axis, long):
    # Four valves, two send a narrow stream into the high bowl.
    end = 0.604 if long else 0.296
    h = 1.457 if long else 1.754
    loc = lambda r, z: axis * r + Z * z
    pipe(
        [loc(0.03, 1.421), loc(0.104, 1.421), loc(end - 0.19, h), loc(end - 0.106, h)],
        0.057,
        PIPE,
        7,
    )
    tube(loc(end - 0.18, h), loc(end - 0.136, h), 0.083, GOLD, n=7)
    pipe(
        [
            loc(end - 0.151, h),
            loc(end - 0.054, h),
            loc(end - 0.014, h - 0.019),
            loc(end, h - 0.064),
            loc(end, h - 0.105),
        ],
        0.049,
        BRASS,
        8,
    )
    tube(loc(end, h - 0.082), loc(end, h - 0.138), 0.066, GOLD, n=8)
    tube(loc(end - 0.097, h), loc(end - 0.097, h + 0.127), 0.032, COPPER, n=6)
    tube(loc(end - 0.206, h + 0.115), loc(end + 0.011, h + 0.115), 0.027, HONEY, n=6)
    tube(loc(end - 0.097, h + 0.086), loc(end - 0.097, h + 0.153), 0.047, JAM, n=6)
    level = 0.559 if long else 1.001
    landing = end + (0.046 if long else 0.024)
    kit.joint = 2
    pipe(
        [
            loc(end, h - 0.13),
            loc(end + 0.012, h - 0.19),
            loc(landing - 0.006, level + 0.188),
            loc(landing, level - 0.006),
        ],
        0.033,
        GLASS,
        6,
        tip=0.024,
    )
    # Irregular crown, anchored beads. Radius is shared with the ripple shader.
    xy = axis * landing
    turned(
        xy.x,
        xy.y,
        [(level - 0.01, 0.111), (level + 0.018, 0.087), (level + 0.075, 0.031)],
        ["83FAFF", "F1FFFF"],
        6,
    )
    for i in range(5):
        a = tau * i / 5
        d = V((cos(a), sin(a), 0))
        bead = xy + d * 0.081 + Z * (level + 0.088 + 0.032 * sin(i * 2.35))
        tube(xy + d * 0.044 + Z * level, bead, 0.016, "C8FFFF", 0.003, n=4)
        if i % 2:
            ball(bead + 0.013 * d + 0.024 * Z, 0.016, MILK, 4, 2)
    kit.joint = 0


def mug(side, i, row, c):
    x = side * (0.297 + i * 0.311)
    h = 2.131 + row * 0.54
    kit.joint = 3 + row
    ring((x, 0, h - 0.046), Y, 0.046, 0.061, 0.023, BRASS, 7)
    z = h - 0.307
    r = 0.093 if (i + row) % 2 else 0.081
    # The arched bail doubles as the loop on the hook.
    pipe(
        [
            (x + 0.08 * cos(tau * j / 12), 0, z + 0.146 + 0.11 * sin(tau * j / 12))
            for j in range(7)
        ],
        0.014,
        INK,
        4,
    )
    turned(
        x,
        0,
        [(z, r * 0.84), (z + 0.036, r), (z + 0.16, r * 0.895), (z + 0.172, r * 0.981)],
        [INK, c, c],
        7,
    )
    ring((x, 0, z + 0.176), Z, r * 0.797, r, 0.018, MILK, 7)
    turned(x, 0, [(z + 0.171, 0.072), (z + 0.176, 0.072)], OX, 7)
    wheel(x, -0.088, z + 0.102, 0.024, 0.011, HONEY, 6)
    kit.joint = 0


def fountain():
    begin("01 • Last cup before the climb")
    cistern()
    for s in SIDES:
        tap(X * s, True)
        tap(Y * s, False)
        for row, colors in enumerate([(FIRE, SKY, JAM), (GOLD, "4372B0", COPPER)]):
            h = 2.131 + row * 0.54
            pipe(
                [(0, 0, h - 0.162), (s * 0.207, 0, h), (s * 1.043, 0, h)], 0.032, SEA, 6
            )
            tube((s * 0.997, 0, h), (s * 1.047, 0, h), 0.058, HONEY, n=7)
            for i in range(3):
                mug(s, i, row, colors[(i + row + (s > 0)) % 3])
    # Water drop at the crown, framed by the two branch pipes.
    for s in SIDES:
        pipe(
            [
                (0, 0, 2.76),
                (0.263 * s, 0, 3.0),
                (0.257 * s, 0, 3.148),
                (0.109 * s, 0, 3.269),
            ],
            0.029,
            GOLD,
            6,
        )
    for y in [-0.111, 0.111]:
        fin(
            [
                (-0.132, 3.017),
                (0, 2.909),
                (0.132, 3.017),
                (0.115, 3.117),
                (0, 3.286),
                (-0.115, 3.117),
            ],
            y,
            0.041,
            SEA,
        )
        fin(
            [
                (-0.098, 3.025),
                (0, 2.948),
                (0.098, 3.025),
                (0.076, 3.12),
                (0, 3.225),
                (-0.076, 3.12),
            ],
            y * 1.22,
            0.025,
            GLASS,
        )
        wheel(-0.036, y * 1.383, 3.069, 0.023, 0.012, MILK, 6)
    finish()


def citrus(x, y, z, r, c, tag):
    # A flattened dimple with a single folded leaf. Only the top of the
    # lowest row is exposed above its tray.
    turned(
        x,
        y,
        [
            (z - r * 0.83, r * 0.462),
            (z, r),
            (z + r * 0.71, r * 0.737),
            (z + r * 0.926, r * 0.25),
        ],
        [c, c, HONEY if c == GOLD else c],
        6,
    )
    if tag % 3:
        s = SIDES[tag % 2]
        a = V((x, y, z + r * 0.889))
        b = a + V((s * r * 0.489, r * 0.347, r * 0.313))
        solid(
            [
                a,
                b - V((0, 0.066, 0.028)),
                b + V((s * 0.05, 0.03, 0.014)),
                b + V((0, 0.04, -0.015)),
                b,
            ],
            [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4)],
            [SEA, LIME, LIME, SEA],
        )


def bench():
    for x in (-1.149, 1.149):
        for y in (-0.709, 0.376):
            box(x, y, 0.419, 0.149, 0.146, 0.838, OAK, 0.019)
            box(x, y, 0.062, 0.176, 0.176, 0.124, SEA, 0.023)
    for j in range(4):
        box(0, 0.32 * j - 0.657, 0.809, 2.718, 0.305, 0.081, WAX if j % 2 else WOOD)
    for s in SIDES:
        box(0, -0.174 + s * 0.608, 0.677, 2.698, 0.088, 0.185, OAK)
    # Three real open-topped trays, each carrying two stacked rows.
    for i, (x, c) in enumerate([(-0.862, GOLD), (0, FIRE), (0.862, LIME)]):
        box(x, -0.196, 0.864, 0.809, 0.914, 0.037, OAK)
        for s in SIDES:
            for k in range(2):
                z = 0.936 + k * 0.112
                box(x, -0.196 + s * 0.456, z, 0.834, 0.044, 0.1, [WOOD, WAX][k])
                box(x + s * 0.377, -0.196, z, 0.055, 0.876, 0.1, [WAX, WOOD][k])
            box(x + s * 0.313, -0.685, 0.991, 0.085, 0.039, 0.245, OAK)
            for z in [0.925, 1.047]:
                wheel(x + s * 0.313, -0.709, z, 0.018, 0.019, GOLD, 5)
        for a in range(3):
            for b in range(3):
                citrus(
                    x + 0.227 * (a - 1),
                    -0.19 + 0.248 * (b - 1),
                    1.046,
                    0.124,
                    c,
                    i + a + b,
                )
        for s in SIDES:
            for u in SIDES:
                citrus(x + s * 0.114, -0.19 + 0.121 * u, 1.223, 0.122, c, i + u + 2 * s)
        box(x, -0.724, 0.973, 0.236, 0.033, 0.161, RUBY, 0.012)
        for t in range(1 + i):
            box(
                x + 0.054 * (t - 0.5 * i),
                -0.746,
                0.966,
                0.021,
                0.014,
                0.093,
                MILK,
                tilt=0.017,
            )
    # Lacquered stave barrel for the peels and an enamel pitcher.
    x, y = 1.577, -0.18
    turned(x, y, [(0, 0.246), (0.34, 0.314), (0.671, 0.246)], [OAK, WOOD], 10)
    for z, r in [(0.102, 0.278), (0.358, 0.327), (0.613, 0.268)]:
        ring((x, y, z), Z, r - 0.044, r, 0.071, SEA, 10)
    turned(x, y, [(0.665, 0.235), (0.681, 0.235)], WAX, 10)
    turned(
        x,
        y,
        [(0.677, 0.124), (0.804, 0.167), (0.948, 0.108), (1.062, 0.124)],
        [GREEN, SKY, SEA],
        8,
    )
    ring((x + 0.129, y, 0.897), Y, 0.083, 0.111, 0.029, HONEY, 8)
    ring((x, y, 1.073), Z, 0.096, 0.134, 0.028, MILK, 8)
    turned(x, y, [(1.056, 0.097), (1.063, 0.097)], SEA, 8)


def shade():
    for s in SIDES:
        for j, y in enumerate([-0.861, 0.897]):
            x = s * 1.848
            h = [2.492, 2.953][j]
            tube((x, y, 0.015), (x, y, h + 0.143), 0.061, OAK, n=7)
            for z, r, c in [
                (0, 0.108, SEA),
                (0.106, 0.083, BRASS),
                (h - 0.129, 0.082, ROPE),
                (h + 0.071, 0.081, GOLD),
            ]:
                tube((x, y, z), (x, y, z + 0.112), r, c, n=7)
            pipe([(x, y, h - 0.49), (x - s * 0.432, y, h)], 0.039, WOOD)
        tube((s * 1.848, -0.87, 2.467), (s * 1.848, 0.925, 2.891), 0.059, WOOD, n=7)
    for y, z in [(-0.861, 2.505), (0.897, 2.944)]:
        tube((-2.078, y, z), (2.078, y, z), 0.044, WOOD, n=7)
        for s in SIDES:
            tube((s * 2.007, y, z), (s * 2.106, y, z), 0.073, GOLD, n=6)
    # The tension seam follows each pole and the valance shares its
    # front edge with the canvas, even in the wind.
    kit.joint = 1
    strips = 11

    def top(x, y):
        dip = 0.101 * (1 - (x / 2.062) ** 2)
        return 2.746 + 0.247 * y + 0.178 * y * y - 0.099 - dip

    for j in range(strips):
        a = -2.062 + 4.124 * j / strips
        b = a + 4.124 / strips
        c = [MILK, "F2712B"][j % 2]
        rows = []
        for y in [-1.062, -0.868, -0.391, 0.192, 0.879, 1.077]:
            za, zb = top(a, y), top(b, y)
            rows.append(
                [(a, y, za - 0.023), (a, y, za), (b, y, zb), (b, y, zb - 0.023)]
            )
        loft(rows, c)
        ha, hb = top(a, -1.062), top(b, -1.062)
        fin(
            [
                (a, ha),
                (b, hb),
                (b, hb - 0.176),
                (b - 0.048, hb - 0.236),
                ((a + b) * 0.5, (ha + hb) * 0.5 - 0.284),
                (a + 0.048, ha - 0.236),
                (a, ha - 0.176),
            ],
            -1.064,
            0.028,
            c,
        )
        pipe([(a, -1.077, ha - 0.148), (b, -1.077, hb - 0.148)], 0.014, RUBY, 4)
    kit.joint = 0


def fruit_stand():
    begin("02 • Marmalade & Sons")
    bench()
    shade()
    # The suspended maker's mark is a cut citrus, with cream pith between
    # the wedges. Two rigid eyelets keep it over the left side of the counter.
    x, y, z = -1.314, -0.889, 1.884
    for s in SIDES:
        u = x + 0.136 * s
        tube((u, y, z + 0.222), (u, y, 2.52), 0.018, ROPE, n=5)
    kit.joint = 2
    wheel(x, y, z, 0.357, 0.103, SEA, 12)
    wheel(x, y - 0.059, z, 0.307, 0.04, GOLD, 12)
    wheel(x, y - 0.088, z, 0.269, 0.034, MILK, 12)
    for j in range(8):
        a = tau * j / 8
        fin(
            [
                (x + 0.051 * cos(a), z + 0.051 * sin(a)),
                *[
                    (x + 0.231 * cos(a + t), z + 0.231 * sin(a + t))
                    for t in [-0.312, 0, 0.312]
                ],
            ],
            y - 0.109,
            0.021,
            FIRE if j % 2 else "FF921A",
        )
    kit.joint = 0
    finish()


def bake():
    fountain()
    fruit_stand()
    scene = bpy.data.scenes.new("OVERSLOP • Water for citrus")
    scene.display.shading.color_type = "MATERIAL"
    for i, (_, obj) in enumerate(kit.objects):
        obj["model_id"] = 130 + i
        obj.location = (4.1 * i, 0, 0)
        scene.collection.objects.link(obj)
    scene.view_layers[0].update()
    bpy.data.libraries.write(str(kit.OUT / "Exchange.blend"), {scene}, compress=True)
    (kit.OUT / "exchange.bin").write_bytes(b"".join(kit.models))


if __name__ == "__main__":
    bake()
