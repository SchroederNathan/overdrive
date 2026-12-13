"""Stone crossings and working aqueducts for the four wards. Run via Blender MCP.

The editable examples are 64 metres long. The first 17 vertices store the
crest used by world::Span. Apply the measured bank-to-bank slope in game,
both to the arch and to its underside, light and rope silhouette.
"""

import sys
from math import cos, sin
from pathlib import Path
from random import Random

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bpy
import frontier as kit
from frontier import begin, box, finish, loft, solid, tube, wheel
from mathutils import Vector as V

# The surface rises above the line joining the two landings.
CROWNS = [
    [
        0,
        1.26,
        3.34,
        5.69,
        7.88,
        9.41,
        10.79,
        11.32,
        11.6,
        11.44,
        10.84,
        9.66,
        8.36,
        7.04,
        4.76,
        2.44,
        0,
    ],
    [
        0,
        1.78,
        3.42,
        5.18,
        6.51,
        8.79,
        10.09,
        11.18,
        11.6,
        11.64,
        11.34,
        10.51,
        8.54,
        6.47,
        4.21,
        1.96,
        0,
    ],
    [
        0,
        1.41,
        3.55,
        5.94,
        8.27,
        9.94,
        11.04,
        11.46,
        11.6,
        11.46,
        11.04,
        9.94,
        8.27,
        5.94,
        3.55,
        1.41,
        0,
    ],
    [
        0,
        1.59,
        4.08,
        6.83,
        7.88,
        9.95,
        10.14,
        11.36,
        11.6,
        11.55,
        10.87,
        8.83,
        7.46,
        6.42,
        3.25,
        2.09,
        0,
    ],
]
STONE, CLAY, GOLD, LIP, CREAM, SHADE, DUSK = (
    "BD946A",
    "A06D56",
    "D8A166",
    "F1CEA2",
    "E9C591",
    "493746",
    "614450",
)
SOOT, NAVY, HULL, TEAL, PATINA, COPPER, BOLT, AQUA = (
    "181D30",
    "2D354A",
    "744033",
    "176672",
    "499B91",
    "EB8030",
    "FFD460",
    "83FFFF",
)
UP = V((0, 0, 1))
SIGNS = (-1, 1)


def crown(i, rng):
    heights = CROWNS[i]
    slab = [(j * 4.0 - 32, s * 1.84, h) for s in SIGNS for j, h in enumerate(heights)]
    solid(
        slab, [(j, j + 1, j + 18, j + 17) for j in range(16)], TEAL if i == 2 else CREAM
    )

    # One continuous dark underlayer closes the spaces behind the eroded
    # faces. Its haunches turn down into the rock on either side of the cut.
    def arch(j):
        t = abs(j - 8) * 0.125
        depth = [3.12, 2.01, 1.38, 2.6][i] + (t**3) * [6.4, 4.21, 1.33, 6.7][i]
        return heights[j] - depth

    for j in range(16):
        a, b = 4 * j - 32, 4 * j - 28
        za, zb = heights[j : j + 2]
        floor0, floor1 = arch(j), arch(j + 1)
        # Cap one segment with a box missing its top.
        solid(
            [
                (x, y, z)
                for x, high, low in [(a, za, floor0), (b, zb, floor1)]
                for z in (high, low)
                for y in (-1.84, 1.84)
            ],
            [(1, 5, 7, 3), (4, 0, 2, 6), (6, 2, 3, 7), (1, 3, 2, 0), (4, 6, 7, 5)],
            NAVY if i == 2 else DUSK,
        )
        if i == 2:
            continue
        for sign in SIGNS:
            # The narrow tongue at each end is flush with the basalt landing.
            def point(
                u, y, t, sign=sign, a=a, za=za, zb=zb, floor0=floor0, floor1=floor1
            ):
                z = za + u * (zb - za)
                return (
                    a + u * 4,
                    y * sign,
                    z - t * (z - (floor0 + u * (floor1 - floor0))),
                )

            for level, (lo, hi, front) in enumerate(
                [
                    (0, 0.111, 2.46),
                    (0.122, 0.53, 2.667),
                    (0.55, 0.726, 2.438),
                    (0.745, 1.03, 2.186),
                ]
            ):
                size = rng.uniform(0.9, 1.1) * front
                t0, t1 = rng.uniform(0.868, 1.0), rng.uniform(0.891, 1.0)
                layers = []
                for side, ratio in [
                    (lo, 0.899),
                    (lo + 0.19 * (hi - lo), 1.0),
                    (hi - 0.18 * (hi - lo), 1.0),
                    (hi, 0.892),
                ]:
                    bevel = 0.041 if ratio < 1 else 0.016
                    r = 1.72 + (size - 1.72) * ratio
                    loop = [
                        point(bevel, 1.64, side),
                        point(1.0 - bevel, 1.64, side),
                        point(1.0 - bevel, (r - 0.141) * t1, side),
                        point(0.883, r * t1, side),
                        point(rng.uniform(0.29, 0.62), r, side),
                        point(0.093, r * t0, side),
                        point(bevel, (r - 0.21) * t0, side),
                    ]
                    layers.append(loop[::-1] if sign > 0 else loop)
                pigment = [
                    LIP,
                    rng.choice([STONE, CREAM, LIP, STONE]),
                    GOLD,
                    rng.choice([CLAY, DUSK]),
                ][level]
                loft(
                    layers,
                    [pigment] * 14 + [DUSK] * 7 + [pigment, SHADE],
                )
            if j in (1, 2, 4, 10, 13, 14):
                tip = V(point(0.46, 2.05, 0.121))
                bottom = V(point(0.412, 2.36, 0.842))
                tube(tip, bottom, 0.339, STONE, 0.206, n=5)
                tube(tip, tip.lerp(bottom, 0.32), 0.369, CREAM, 0.361, n=5)
            if i in (0, 1):
                vine(V(point(0.61, 2.57, 0.037)), rng, (j + 2 * i) % 3 == 1, sign)
            else:
                tooth(V(point(0.56, 2.5, 0.413)), rng, sign, j)
            border(Random(76 + j * 167 + sign), point, i)
    return heights


def border(rng, point, kind):
    # Plant clumps along the cracks. Preserve the entire inner run.
    kit.joint = 2
    colors = (
        ["293D55", "6C4279", "B6649C", "E095C5"]
        if kind == 3
        else ["365236", "639137", "C1CE54", "ACC644"]
    )
    for _ in range(rng.randint(4, 9)):
        t = rng.uniform(0.103, 0.9)
        p = V(point(t, rng.uniform(1.29, 1.873), 0.014))
        for j in range(7):
            a = 2.4 * j
            d = V((cos(a), sin(a), 0))
            side = d.cross(UP) * 0.071
            h = rng.uniform(0.14, 0.541)
            m = p + d * 0.13 + UP * h * 0.637
            end = p + d * rng.uniform(0.167, 0.364) + UP * h
            solid(
                [p - side, p + side, m + side, m - side, end],
                [(0, 1, 2, 3), (3, 2, 4)],
                [colors[j % 2], colors[j % 3 + 1]],
            )
    kit.joint = 0


def vine(p, rng, tall, side):
    kit.joint = 2
    start = p - V((0, side * 0.795, 0))
    colors = ("1B5433", "54933D", "A6C446", "81AA37")
    for n in range(3 if tall else 2):
        angle = rng.uniform(-0.23, 0.23)
        q = p + V((n * 0.362 - 0.25, side * 0.33, -0.214))
        tube(start, q, 0.092, "695732", 0.049, n=4)
        length = rng.uniform(3.1, 6.55) if tall else rng.uniform(0.69, 2.66)
        for j in range(7):
            here = q + V(
                (
                    angle + sin(j * 1.6 + n) * 0.18,
                    side * (0.078 - 0.023 * j),
                    -length / 7.0,
                )
            )
            tube(q, here, 0.069 - j * 0.006, "526627", 0.061 - j * 0.006, n=4)
            # Heart-shaped ivy, with a light midrib.
            for s in SIGNS:
                axis = V((s * (0.194 + 0.08 * sin(j * 1.61)), side * 0.186, -0.192))
                tip = q + axis * 1.74
                rib = q + axis + V((0, side * 0.128, 0.12))
                far = V((s * 0.165, 0, 0.169))
                solid(
                    [q, q + axis + far, rib, q + axis - far, tip],
                    [(0, 2, 1), (2, 4, 1), (0, 3, 2), (2, 3, 4)],
                    list(colors),
                )
            q = here
    kit.joint = 0


def tooth(p, rng, s, j):
    for k in range(3):
        size = rng.uniform(0.195, 0.482)
        a = p + V((0.51 * (k - 1), -0.49 * s, -0.177))
        b = a + V(
            ((k - 1) * 0.352, 0.683 * s, rng.uniform(0.76, 2.97) * (-1 if j % 2 else 1))
        )
        colors = ["65418D", "3C315E", "4A4274", "C39FEF", "9777D6"]
        tube(a, b, size, colors + colors[:2], size * 0.61, n=5)
        tube(b, b + (b - a) * 0.277, size * 0.62, "9CFAF7", 0.014, n=5)


def viaduct(z):
    for side in SIGNS:
        y = 1.913 * side
        for j, h in enumerate(z):
            x = j * 4 - 32
            box(x, y, h - 0.6, 0.32, 0.45, 1.78, SOOT, 0.054)
            box(x, y, h + 0.19, 0.51, 0.594, 0.153, COPPER, 0.046)
            wheel(x, y + 0.244 * side, h - 0.468, 0.141, 0.214, BOLT, 6)
            if j % 4 == 0 and j not in (0, 16):
                # Pressure towers and linked expansion joints.
                box(x, side * 2.031, h - 0.88, 1.361, 1.11, 4.11, HULL, 0.163)
                for k in (-2.7, -1.51, 0.117, 1.21):
                    box(x, side * 2.031, h + k, 1.542, 1.228, 0.169, COPPER, 0.097)
                p = V((x, side * 2.031, h + 1.56))
                tube(p - UP * 0.34, p + UP * 0.235, 0.284, AQUA, n=8)
                for dz in (-0.296, 0.028, 0.262):
                    tube(p + UP * dz, p + UP * (dz + 0.058), 0.326, NAVY, n=8)
                tube(p + UP * 0.32, p + UP * 0.464, 0.367, COPPER, 0.123, n=8)
                for k in range(4):
                    foot = p + V((cos(k * 1.5708), sin(k * 1.5708), 0)) * 0.28
                    tube(foot - UP * 0.311, foot + UP * 0.282, 0.034, SOOT, n=4)
                for a in (-0.495, 0.495):
                    tube(
                        (x + a, side * 2.552, h - 1.4),
                        (x + a, side * 2.552, h + 1.12),
                        0.102,
                        SOOT,
                        n=5,
                    )
            if j == 16:
                break
            right = z[j + 1]
            a, b = V((x, y, h)), V((x + 4, y, right))
            for r, dz, c in [
                (0.094, 0.197, BOLT),
                (0.198, -0.11, PATINA),
                (0.124, -1.339, COPPER),
            ]:
                tube(a + UP * dz, b + UP * dz, r, c, n=5)
            for dz in [0.0, 1.31]:
                tube(a - UP * dz, b - UP * (1.31 - dz), 0.107, TEAL, n=5)
            # Riveted flanges around the two black transfer lines.
            a += V((0, side * 0.24, -1.866))
            b += V((0, side * 0.24, -1.866))
            tube(a, b, 0.467, NAVY, n=8)
            tube(a, a.lerp(b, 0.163), 0.547, COPPER, n=8)
            tube(a.lerp(b, 0.017), a.lerp(b, 0.051), 0.597, HULL, n=8)
            tube(a.lerp(b, 0.127), a.lerp(b, 0.16), 0.58, HULL, n=8)
            for k in range(5):
                pt = a.lerp(b, 0.351 + 0.147 * k)
                tube(pt, pt.lerp(b, 0.054), 0.491, TEAL, n=7)
            if j % 4 == 0:
                last = a.copy()
                for k in range(1, 13):
                    t = k / 12
                    p = V(
                        (
                            a.x + 16 * t,
                            a.y,
                            (1.0 - t) * h + t * z[j + 4] - 1.866 - 19.4 * t * (1.0 - t),
                        )
                    )
                    tube(last, p, 0.079, SOOT, n=4)
                    if k % 2 == 0:
                        u = V((p.x, p.y, p.z - 0.426))
                        tube(p, u, 0.059, COPPER, n=4)
                        box(u.x, u.y, u.z, 0.366, 0.318, 0.39, BOLT, 0.069)
                    last = p


def bake():
    for i, name in enumerate(
        [
            "Raincut • hanging gardens",
            "Wind gap • blue limestone",
            "Exchange • pipe viaduct",
            "Vesper • amethyst fault",
        ]
    ):
        begin(name)
        heights = crown(i, Random(17 + i))
        if i == 2:
            viaduct(heights)
        kit.points[:] = [(x / 32, y / 16, z / 10) for x, y, z in kit.points]
        finish()
        obj = kit.objects[-1][1]
        obj["model_id"] = 118 + i
        obj.location = (0, i * 24, 0)
        obj.scale = (32, 16, 10)
    scene = bpy.data.scenes.new("OVERSLOP • Basin crossings")
    scene.display.shading.color_type = "MATERIAL"
    for _, obj in kit.objects:
        scene.collection.objects.link(obj)
    scene.view_layers[0].update()
    bpy.data.libraries.write(str(kit.OUT / "Passages.blend"), {scene}, compress=True)
    (kit.OUT / "passages.bin").write_bytes(b"".join(kit.models))


if __name__ == "__main__":
    bake()
