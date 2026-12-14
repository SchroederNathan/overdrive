"""The overflow lip, bronze cheeks and upstream paving at the headgates.

Only stretch the central sheet and vent along X. Each rail has its own
rivets and triangular bracket. The last two vertices of the rolled water
meet the full-width curtain in src/landscape.rs.
"""

import sys
from math import cos, pi, sin
from pathlib import Path
from random import Random

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bpy
import frontier as kit
from actors.enamel import SIDES, Z, ring
from basin import BRASS, GOLD, ICE, INK, IRON, RIM, SEA, TURQ
from frontier import begin, box, finish, loft, solid, tube

PALE, ASH, SCRATCH, TAR = "E7CFAD", "A79681", "FCE6BA", "463A40"
FLOW = 1


def lip():
    begin("Weir • boiling water")
    # The slot grille fills the rear third. Face UVs for the water are
    # measured in local metres down the slope and in world metres across.
    box(0, 0.446, -0.162, 1.0, 2.236, 0.383, IRON, 0.017)
    box(0, 0.968, 0.045, 1.0, 0.878, 0.054, INK, 0.014)
    for y in [1.48, 0.468]:
        box(0, y, 0.079, 1.0, 0.146, 0.127, RIM)
        box(0, y, 0.147, 1.0, 0.041, 0.016, BRASS)
    for i in range(5):
        box(0, 0.613 + i * 0.169, 0.096, 1.0, 0.081, 0.063, SEA)
        box(0, 0.584 + i * 0.169, 0.128, 1.0, 0.016, 0.017, TURQ)
    box(0, -0.065, 0.004, 1.0, 0.928, 0.093, ASH)

    # A stone nose follows the same quarter circle inside the water.
    def sample(t, r):
        return (-0.62 - r * sin(t * pi * 0.5), -0.314 + r * cos(t * pi * 0.5))

    for i in range(6):
        loft(
            [
                [
                    (x, y, z)
                    for x, r in [
                        (-0.5, 0.037),
                        (0.5, 0.037),
                        (0.5, 0.333),
                        (-0.5, 0.333),
                    ]
                    for y, z in [sample(t, r)]
                ]
                for t in [i / 6, (i + 1) / 6]
            ],
            PALE if i % 2 else ASH,
        )
    # Hold the tangent to the incoming open-channel flow. No thin end cap
    # crosses the join with the vertical water mesh.
    kit.joint = FLOW
    rows = [
        (1.398, 0.075),
        (0.882, 0.092),
        (0.568, 0.091),
        (0.392, 0.119),
        (0.176, 0.086),
        (-0.133, 0.086),
    ] + [sample(i / 8, 0.4) for i in range(9)]
    solid(
        [(x, y, z) for y, z in rows for x in SIDES_HALF],
        [(i, i + 2, i + 3, i + 1) for i in range(0, 2 * len(rows) - 2, 2)],
        ICE,
    )
    kit.joint = 0
    finish()


SIDES_HALF = (-0.5, 0.5)


def cheek():
    begin("Weir • bronze cheek and bracket")
    box(0, 0.546, -0.027, 0.169, 2.322, 0.383, SEA, 0.028)
    box(0, 0.563, 0.164, 0.166, 2.319, 0.044, RIM, 0.021)
    for s in SIDES:
        box(s * 0.063, 0.56, 0.194, 0.023, 2.321, 0.019, BRASS)
    for i in range(7):
        tube(
            (0, -0.446 + 0.328 * i, 0.173),
            (0, -0.446 + 0.328 * i, 0.214),
            0.038,
            GOLD,
            n=6,
        )
    for x, w, inner, outer, c in [
        (0, 0.162, 0.093, 0.47, SEA),
        (0, 0.163, 0.454, 0.498, RIM),
        (-0.058, 0.026, 0.493, 0.509, BRASS),
        (0.058, 0.026, 0.493, 0.509, BRASS),
    ]:
        rows = []
        for i in range(8):
            a = pi * 0.5 * i / 7
            rows.append(
                [
                    (x + u * w, -0.62 - r * sin(a), -0.314 + r * cos(a))
                    for u, r in [
                        (-0.5, inner),
                        (0.5, inner),
                        (0.5, outer),
                        (-0.5, outer),
                    ]
                ]
            )
        loft(rows, c)
    box(0, -0.904, -0.391, 0.167, 0.459, 0.179, IRON, 0.017)
    box(0, -0.782, -0.794, 0.142, 0.184, 0.897, IRON, 0.021)
    tube((0, -0.837, -1.197), (0, -1.074, -0.442), 0.056, SEA, n=5)
    for z in [-1.141, -0.567]:
        tube((0, -0.91, z), (0, -0.853, z), 0.062, GOLD, n=6)
    finish()


def deck():
    begin("Weir • maintenance path")
    rng = Random(9317)
    # Fit a full course at each end. The outer stones break up into
    # smaller pieces as the pressurised pipes come back out of the rock.
    for j in range(8):
        y = (j - 3.5) * 1.091
        for i in [-1, 0, 1]:
            h = 0.025 + rng.uniform(-0.008, 0.008)
            box(
                i * 1.104,
                y,
                h - 0.054,
                1.084,
                1.068,
                0.108,
                rng.choice([PALE, ASH, PALE, "D6BE96"]),
                rng.uniform(0.033, 0.102),
            )
        for s in SIDES:
            x = s * 1.734
            box(x, y, -0.034, 0.126, 1.072, 0.159, TAR, 0.031)
            box(x, y, 0.043, 0.032, 1.034, 0.021, BRASS)
            for d in SIDES:
                k = rng.uniform(0.28, 0.574)
                if j in (0, 7):
                    k *= 0.724
                box(
                    s * (1.797 + k / 2),
                    y + d * 0.266,
                    -0.041,
                    k,
                    0.516,
                    0.133,
                    ASH if d < 0 else PALE,
                    0.084,
                )
    # Sunken badge. Four interchangeable crests key into this same ring.
    tube((0, 0, 0.02), (0, 0, 0.047), 1.292, TAR, n=24)
    ring((0, 0, 0.05), Z, 1.122, 1.247, 0.046, BRASS, 24)
    ring((0, 0, 0.065), Z, 1.169, 1.221, 0.026, GOLD, 24)
    tube((0, 0, 0.042), (0, 0, 0.068), 1.124, IRON, n=24)
    for i in range(12):
        a = pi * i / 6
        x, y = 1.187 * cos(a), 1.187 * sin(a)
        tube((x, y, 0.066), (x, y, 0.09), 0.032, TAR, n=6)
    for s in SIDES:
        for j in range(3):
            y = (1.598 + j * 1.096) * s
            for d in SIDES:
                x = d * 0.816
                tile(
                    [
                        (x - 0.239, y + 0.084),
                        (x, y - 0.139),
                        (x + 0.239, y + 0.084),
                        (x + 0.239, y + 0.187),
                        (x, y - 0.026),
                        (x - 0.239, y + 0.187),
                    ],
                    0.009,
                    0.041,
                    IRON,
                )
    finish()


def tile(outline, z, h, c):
    area = sum(
        a[0] * b[1] - a[1] * b[0] for a, b in zip(outline, outline[1:] + outline[:1])
    )
    if area < 0:
        outline = outline[::-1]
    loft([[(x, y, z + dz) for x, y in outline] for dz in [0, h]], c)


def points(a, tips):
    return [(r * cos(a) - q * sin(a), r * sin(a) + q * cos(a)) for r, q in tips]


def badges():
    begin("Canal • sun tile")
    tube((0, 0, 0.066), (0, 0, 0.096), 0.462, TURQ, n=20)
    for j in range(8):
        tile(
            points(
                j * pi / 4,
                [
                    (0.49, 0),
                    (0.653, -0.131),
                    (0.892, -0.087),
                    (1.075, 0.056),
                    (0.861, 0.012),
                    (0.67, 0.086),
                    (0.552, 0.122),
                ],
            ),
            0.061,
            0.039,
            TURQ,
        )
    ring((0, 0, 0.084), Z, 0.383, 0.434, 0.042, ICE, 20)
    finish()
    begin("Cloud Reach • compass tile")
    ring((0, 0, 0.076), Z, 0.692, 0.791, 0.026, RIM, 16)
    for j in range(8):
        for s in SIDES:
            tile(
                points(
                    j * pi / 4,
                    [
                        (0.08, 0),
                        (0.331, 0.206 * s),
                        (1.068 if j % 2 == 0 else 0.746, 0),
                    ],
                ),
                0.061,
                0.041,
                SCRATCH if s < 0 else "94C9D9",
            )
    tube((0, 0, 0.061), (0, 0, 0.111), 0.164, BRASS, n=9)
    finish()
    begin("Rust Ridge • cog tile")
    ring((0, 0, 0.082), Z, 0.526, 0.842, 0.035, GOLD, 20)
    for j in range(8):
        tile(
            points(
                j * pi / 4,
                [(0.753, -0.145), (0.982, -0.139), (1.023, 0.116), (0.758, 0.148)],
            ),
            0.061,
            0.041,
            GOLD,
        )
    ring((0, 0, 0.084), Z, 0.431, 0.527, 0.045, BRASS, 20)
    tube((0, 0, 0.068), (0, 0, 0.101), 0.253, GOLD, n=8)
    finish()
    begin("Titan Gate • lunar tile")
    rows = []
    for j in range(17):
        a = pi * 0.266 + 1.468 * pi * j / 16
        b = 0.442 * pi + 1.116 * pi * j / 16
        outer = (0.982 * cos(a), 0.982 * sin(a))
        inner = (0.516 + 0.777 * cos(b), 0.777 * sin(b))
        rows.append(
            [(*outer, 0.061), (*inner, 0.061), (*inner, 0.102), (*outer, 0.102)]
        )
    loft(rows, "CB82FF")
    tile(
        [
            (0.59, 0.431),
            (0.671, 0.115),
            (0.984, 0.044),
            (0.68, -0.065),
            (0.577, -0.43),
            (0.462, -0.091),
            (0.23, 0.04),
            (0.502, 0.117),
        ],
        0.061,
        0.047,
        ICE,
    )
    finish()


def bake():
    scene = bpy.data.scenes.new("OVERSLOP • Spillway fittings")
    scene.display.shading.color_type = "MATERIAL"
    lip()
    cheek()
    deck()
    badges()
    for i, (_, obj) in enumerate(kit.objects):
        obj["model_id"] = 145 + i
        if i == 0:
            obj.scale.x = 4.0
        if i == 1:
            obj.location.x = -2.063
            mate = obj.copy()
            mate.location.x = 2.063
            scene.collection.objects.link(mate)
        if i == 2:
            obj.location.y = 6.03
        if i >= 3:
            obj.location = ((i - 3) * 3.1, 6.03, 0.0)
        scene.collection.objects.link(obj)
    scene.view_layers[0].update()
    assert len(kit.models) == 7
    bpy.data.libraries.write(str(kit.OUT / "Sluices.blend"), {scene}, compress=True)
    (kit.OUT / "sluices.bin").write_bytes(b"".join(kit.models))


if __name__ == "__main__":
    bake()
