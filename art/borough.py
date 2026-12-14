"""Neighborhood markers, fitted face-to-face or over a reclaimer lintel.

One rigid backing takes the grapple. The enamel insert (joint 1) receives
the street name in the game. Joint 2 is cloth and 3 is a light source.
The central part of the suspension cable stays level as the span changes.
"""

import sys
from math import cos, pi, sin, tau
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bpy
import frontier as kit
from actors.enamel import SIDES, Y, pipe, ring
from basin import (
    BLUE,
    BRASS,
    GOLD,
    ICE,
    INDIGO,
    INK,
    IRON,
    NIGHT,
    ORANGE,
    OX,
    PEARL,
    RED,
    RIM,
    SEA,
    SILVER,
    TURQ,
)
from frontier import begin, box, fin, finish, solid, tube, wheel

CREST = -2.898
CENTRE = 0.662
TRIM = "FFDFA0"


def plate(x, y, z, w, d, h, cut, color):
    a, b = w * 0.5, h * 0.5
    fin(
        [
            (x + dx, z + dz)
            for dx, dz in [
                (-a, -b + cut),
                (-a + cut, -b),
                (a - cut, -b),
                (a, -b + cut),
                (a, b - cut),
                (a - cut, b),
                (-a + cut, b),
                (-a, b - cut),
            ]
        ],
        y,
        d,
        color,
    )


def radial(angle, coords):
    return [
        (CREST + r * cos(angle) - q * sin(angle), r * sin(angle) + q * cos(angle))
        for r, q in coords
    ]


def backing(name, color, rim, ground):
    begin(name)
    plate(0, -0.091, 0, 7.32, 0.182, 1.372, 0.17, INK)
    plate(0, -0.186, 0, 7.194, 0.065, 1.279, 0.144, color)
    for s in SIDES:
        box(0, -0.224, s * 0.597, 6.991, 0.042, 0.038, rim)
        # Strap around the upper cable on either side of the crest.
        x = s * 2.927
        box(x, -0.082, 0.683, 0.171, 0.159, 0.245, IRON, 0.029)
        box(x, -0.115, 0.792, 0.23, 0.223, 0.117, BRASS, 0.021)
        for u in SIDES:
            wheel(s * 3.479, -0.231, 0.411 * u, 0.063, 0.047, INK, 7)
            wheel(s * 3.479, -0.260, 0.411 * u, 0.044, 0.031, rim, 6)
    plate(CENTRE, -0.223, 0, 5.546, 0.059, 1.092, 0.126, INK)
    plate(CENTRE, -0.255, 0, 5.469, 0.03, 1.023, 0.107, rim)
    plate(CENTRE, -0.274, 0, 5.395, 0.024, 0.957, 0.103, ground)
    kit.joint = 1
    solid(
        [
            (CENTRE + x, -0.296, z)
            for x, z in [(-2.61, -0.444), (2.61, -0.444), (2.61, 0.444), (-2.61, 0.444)]
        ],
        [(0, 1, 2, 3)],
        ground,
    )
    kit.joint = 0
    wheel(CREST, -0.238, 0, 0.644, 0.148, INK, 18)
    ring((CREST, -0.314, 0), Y, 0.526, 0.601, 0.061, rim, 18)
    for j in range(4):
        a = j * pi / 2
        wheel(CREST + 0.564 * cos(a), -0.352, 0.564 * sin(a), 0.038, 0.037, INK, 6)


def shade(x, rim):
    pipe(
        [
            (x, -0.117, 0.564),
            (x, -0.239, 0.708),
            (x, -0.362, 0.724),
            (x, -0.421, 0.645),
            (x, -0.421, 0.581),
        ],
        0.028,
        IRON,
    )
    tube((x, -0.421, 0.589), (x, -0.421, 0.431), 0.059, rim, 0.155, n=9)
    tube((x, -0.421, 0.462), (x, -0.421, 0.428), 0.152, INK, 0.151, n=9)
    kit.joint = 3
    tube((x, -0.421, 0.435), (x, -0.421, 0.388), 0.103, PEARL, 0.057, n=9)
    kit.joint = 0


def return_pipe(x, z):
    pipe(
        [
            (x - 0.438, -0.077, z),
            (x - 0.438, -0.231, z),
            (x - 0.334, -0.264, z - 0.14),
            (x + 0.368, -0.264, z - 0.14),
            (x + 0.424, -0.264, z),
            (x + 0.424, -0.057, z),
        ],
        0.035,
        BRASS,
    )
    for s in SIDES:
        u = x + s * 0.317
        box(u, -0.254, z - 0.14, 0.121, 0.147, 0.128, OX, 0.019)


def canal():
    backing("Canal • sun over the aqueduct", TURQ, TRIM, "103342")
    # Glazed tiles ripple along the folded storm cap.
    for j in range(29):
        x = (j - 14) * 0.244
        tube(
            (x, -0.034, 0.676),
            (x, -0.337, 0.597),
            0.123,
            SEA if j % 3 else BLUE,
            None,
            5,
        )
    wheel(CREST, -0.344, 0, 0.483, 0.079, BRASS, 16)
    for i in range(8):
        fin(
            radial(
                i * tau / 8,
                [(0.069, 0), (0.367, -0.124), (0.423, -0.046), (0.398, 0.121)],
            ),
            -0.399,
            0.047,
            GOLD if i % 2 else PEARL,
        )
    wheel(CREST, -0.414, 0, 0.098, 0.075, "FFF5B8", 8)
    for j in range(18):
        x = CENTRE + (j - 8.5) * 0.304
        fin(
            [(x - 0.113, -0.593), (x, -0.532), (x + 0.113, -0.593)], -0.249, 0.027, TRIM
        )
    shade(CENTRE, BRASS)
    return_pipe(-1.759, -0.61)
    return_pipe(2.61, -0.61)
    finish()


def stripes(x, z, width, h, base, accent):
    box(x, -0.241, z, width, 0.085, h, base, tilt=0.065)
    step = width / 4
    for i in range(4):
        box(
            x + (i - 1.5) * step,
            -0.293,
            z,
            step * 0.5,
            0.03,
            h + 0.008,
            accent,
            tilt=0.065,
        )


def post():
    backing("Airmail • northbound", BLUE, PEARL, "172641")
    for s in SIDES:
        stripes(CENTRE + 1.657 * s, 0.626, 1.491, 0.235, RED, PEARL)
        for x in [-2.08, 3.399]:
            box(x, -0.258, 0.354 * s, 0.119, 0.13, 0.551, RIM, 0.019)
            wheel(x, -0.325, 0.551 * s, 0.04, 0.033, INK, 6)
        for j in range(3):
            x = CREST + s * 0.43
            z = 0.148 - 0.126 * j
            fin(
                [
                    (x, z),
                    (x + s * (0.246 - 0.045 * j), z),
                    (x + s * (0.318 - 0.045 * j), z + 0.107),
                    (x, z + 0.107),
                ],
                -0.338,
                0.076,
                SILVER,
            )
    wheel(CREST, -0.357, 0, 0.485, 0.062, PEARL, 18)
    for i in range(16):
        fin(
            radial(
                i * pi / 8,
                [(0.306 if i % 4 == 0 else 0.389, 0), (0.459, -0.028), (0.459, 0.028)],
            ),
            -0.395,
            0.022,
            IRON,
        )
    for i, paint in enumerate([RED, INK]):
        fin(
            radial(0.901 + i * pi, [(0, -0.114), (0.417, 0), (0, 0.114)]),
            -0.421,
            0.06,
            paint,
        )
    wheel(CREST, -0.467, 0, 0.064, 0.057, BRASS, 8)
    finish()


def forge():
    backing("Reclaimers • second shift", "267480", BRASS, "2A2532")
    box(-2.132, -0.194, 0, 0.296, 0.126, 1.281, ORANGE, 0.033)
    stripes(2.581, -0.598, 1.57, 0.159, ORANGE, INK)
    for z in (-0.51, -0.24, 0.24, 0.51):
        wheel(-2.175, -0.291, z, 0.058, 0.087, IRON, 6)
    ring((CREST, -0.378, 0), Y, 0.232, 0.378, 0.113, BRASS, 20)
    for j in range(10):
        a = tau * j / 10
        fin(
            radial(
                a, [(0.348, -0.069), (0.482, -0.048), (0.482, 0.048), (0.348, 0.069)]
            ),
            -0.386,
            0.089,
            GOLD,
        )
    for j in range(5):
        fin(
            radial(
                tau * j / 5,
                [(0.079, -0.048), (0.265, -0.047), (0.265, 0.047), (0.079, 0.048)],
            ),
            -0.389,
            0.064,
            GOLD,
        )
    wheel(CREST, -0.404, 0, 0.148, 0.083, RIM, 8)
    wheel(CREST, -0.463, 0, 0.087, 0.062, GOLD, 6)
    # Rain hood with three individually fastened shades.
    box(0.589, -0.246, 0.656, 5.396, 0.381, 0.061, IRON, 0.029)
    for j in (-1, 0, 1):
        x = CENTRE + 1.823 * j
        box(x, -0.171, 0.677, 0.22, 0.213, 0.103, SILVER, 0.031)
        shade(x, BRASS)
    return_pipe(-1.658, -0.641)
    finish()


def lunar():
    backing("Vigil • the pilgrim moon", INDIGO, GOLD, NIGHT)
    # A brassy crescent, chasing a prismatic jewel.
    crescent = []
    for i in range(15):
        a = 1.102 + (tau - 2.204) * i / 14
        crescent.append((0.46 * cos(a), 0.46 * sin(a)))
    for i in range(13):
        a = 4.72 - 3.149 * i / 12
        crescent.append((0.21 + 0.376 * cos(a), 0.377 * sin(a)))
    fin([(CREST + x, z) for x, z in crescent], -0.365, 0.068, GOLD)
    for i in range(4):
        a = pi * i / 2
        fin(
            radial(a, [(0.5, 0), (0.65, -0.117), (0.766, 0), (0.65, 0.117)]),
            -0.364,
            0.068,
            BRASS,
        )
        wheel(CREST + 0.65 * cos(a), -0.408, 0.65 * sin(a), 0.049, 0.041, PEARL, 6)
        fin(
            [
                (x + 0.081, z)
                for x, z in radial(a, [(0, -0.134), (0.286, 0), (0, 0.134)])
            ],
            -0.351,
            0.041,
            TRIM,
        )
    kit.joint = 3
    wheel(CREST + 0.081, -0.412, 0, 0.14, 0.112, ICE, 6)
    kit.joint = 0
    for s in SIDES:
        fin(
            [
                (CENTRE - 0.611, s * 0.55),
                (CENTRE, s * 0.696),
                (CENTRE + 0.611, s * 0.55),
            ],
            -0.238,
            0.046,
            BRASS,
        )
        wheel(CENTRE, -0.289, s * 0.613, 0.057, 0.064, TRIM, 6)
        x = CENTRE + s * 1.491
        pipe(
            [
                (x + dx, -0.152, z)
                for dx, z in [
                    (-0.73, -0.592),
                    (-0.284, -0.759),
                    (0.284, -0.759),
                    (0.73, -0.592),
                ]
            ],
            0.024,
            BRASS,
        )
        kit.joint = 2
        for j, paint in enumerate([INDIGO, ORANGE, TRIM, INDIGO, ORANGE]):
            u = x + (j - 2) * 0.26
            z = -0.752 + (0.089 if abs(j - 2) == 2 else 0.0)
            fin(
                [
                    (u - 0.113, z + 0.047),
                    (u + 0.113, z + 0.047),
                    (u + 0.102, z - 0.215),
                    (u, z - 0.156),
                    (u - 0.079, z - 0.208),
                ],
                -0.152,
                0.042,
                paint,
            )
        kit.joint = 0
    x = -2.07
    tube((x, -0.202, -0.58), (x, -0.202, -0.847), 0.037, INK, n=6)
    tube((x, -0.202, -0.813), (x, -0.202, -1.05), 0.073, BRASS, 0.155, 9)
    tube((x, -0.202, -1.015), (x, -0.202, -1.077), 0.162, GOLD, 0.178, 9)
    wheel(x, -0.202, -1.083, 0.058, 0.072, INK, 8)
    finish()


def suspension():
    begin("Catenary • end fittings and pole extensions")
    tube((-4.82, 0, 0.793), (4.82, 0, 0.793), 0.051, INK, n=6)
    for s in SIDES:
        x = s * 8.5
        tube((x, 0, -0.251), (x, 0, 1.377), 0.095, IRON, 0.076, n=7)
        for z in [-0.121, 1.26]:
            tube((x, 0, z - 0.101), (x, 0, z + 0.095), 0.147, INK, n=7)
            tube((x, 0, z - 0.031), (x, 0, z + 0.031), 0.154, BRASS, n=7)
        tube((x, 0, 1.367), (x, 0, 1.538), 0.098, BRASS, 0.041, n=7)
        tube((4.734 * s, 0, 0.793), (x, 0, 1.26), 0.041, INK, n=6)
        for t in [0.087, 0.923]:

            def point(t, s=s):
                return (s * (4.734 + t * 3.766), 0, 0.793 + 0.467 * t)

            tube(point(t - 0.059), point(t + 0.059), 0.073, RIM, n=6)
    finish()


def bake():
    scene = bpy.data.scenes.new("OVERSLOP • Neighborhoods")
    scene.display.shading.color_type = "MATERIAL"
    canal()
    post()
    forge()
    lunar()
    suspension()
    assert len(kit.models) == 5
    for i, (_, obj) in enumerate(kit.objects):
        obj["model_id"] = 152 + i
        obj.location = (0, 0, (3 - i) * 3 if i < 4 else 9)
        scene.collection.objects.link(obj)
        if i < 4:
            other = obj.copy()
            other.rotation_euler.z = pi
            scene.collection.objects.link(other)
        else:
            for z in (0, 3, 6):
                stays = obj.copy()
                stays.location.z = z
                scene.collection.objects.link(stays)
    scene.view_layers[0].update()
    bpy.data.libraries.write(str(kit.OUT / "Borough.blend"), {scene}, compress=True)
    (kit.OUT / "borough.bin").write_bytes(b"".join(kit.models))


if __name__ == "__main__":
    bake()
