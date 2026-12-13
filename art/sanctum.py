"""The Hollow Court's four keepers and broken eclipse. Blender 5.2 + MCP.

Recess the votaries into a double-sided wall. The jambs, footings, shoulders
and offerings must fit between the two player limits even in the 31 m bays.
Front faces -Y. The swept metal on the arch wraps around the original seal.
"""

import sys
from math import cos, sin, tau
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import bpy
import frontier as kit
from actors.enamel import Y, pipe, ring, shell
from frontier import begin, box, fin, finish, tube, wheel
from mathutils import Vector as V
from wilds import rings

SEAM, INK, STONE, MORTAR = "100E23", "28233E", "4D4668", "716281"
RED, BRASS, DUSK, GOLD, LIGHT = "FF3D14", "D57B36", "783D39", "FFBF3D", "FFDA7A"
HEM, SILK, SATIN, BLUE = "331B55", "50327C", "8655A8", "372659"
GLOW, GLASS, BRIGHT, JADE = "68F9FF", "227A99", "CEFFFF", "53CDBC"
SIDES = (-1, 1)


def diamond(x, y, z, w, h, d, c):
    fin([(x - w, z), (x, z - h), (x + w, z), (x, z + h)], y, d, c)


def niche():
    # Reversible pier. Five lancets on the reverse side continue the inner
    # rampart's repeating rhythm through the two bays backing the entrance.
    box(0, 1.38, 15.0, 23.14, 2.59, 36.0, INK, 0.22)
    for j in range(5):
        x = (j - 2) * 4.6
        top = [34, 38, 41, 38, 34][j]
        box(
            x,
            2.49,
            top * 0.5 - 0.75,
            4.43,
            0.93,
            top,
            STONE if j % 2 == 0 else INK,
            0.19,
        )
        box(x, 2.98, 17, 3.64, 0.3, 27, INK, 0.103)
        for r, y, c in [(1.52, 3.16, SEAM), (0.196, 3.27, GLOW)]:
            fin([(x - r, 30), (x, 8), (x + r, 30)], y, 0.132, c)
        for r, y, c in [(1.14, 3.28, DUSK), (0.752, 3.4, GOLD), (0.468, 3.55, RED)]:
            diamond(x, y, 30, r, 1.57 * r, 0.192, c)
        for z in [2.0, 6.0, top - 2]:
            box(x, 3.0, z, 4.41, 0.548, 0.672, BRASS, 0.142)
            box(x, 3.29, z + 0.18, 4.29, 0.132, 0.12, GOLD)
    for s in SIDES:
        for x, h, r in [(10.38, 34, 2.19), (8.69, 36, 1.27), (7.62, 37, 0.895)]:
            u = x * s
            box(u, -1.15, h * 0.5 - 1, r, 3.35, h, STONE if x > 10 else INK, 0.21)
            box(u, -2.835, h * 0.5, r * 0.71, 0.16, h * 0.79, SEAM, 0.046)
            for z in [1.4, 3.0, h - 4.4]:
                box(u, -1.758, z, r * 1.036, 2.74, 0.821, DUSK, 0.17)
                box(u, -1.75, z + 0.32, r * 1.052, 2.87, 0.181, GOLD, 0.09)
            box(u, -2.996, 16, 0.139, 0.164, 19.0, BRASS)
            diamond(u, -3.072, 27, r * 0.57, r, 0.178, BRASS)
            diamond(u, -3.209, 27, r * 0.338, r * 0.62, 0.174, LIGHT)
        # Split gable frames the pointed headdress.
        roof = [(-8.6 * s, 29), (-8.6 * s, 34), (-0.07 * s, 41), (0, 36)]
        fin(roof, -0.51, 4.34, INK)
        pipe(
            [(-8.7 * s, -2.78, 29), (-5.7 * s, -2.78, 31.36), (0, -2.78, 36.3)],
            0.253,
            BRASS,
            5,
        )
        pipe([(-8.7 * s, -2.76, 34), (0, -2.76, 41.23)], 0.34, GOLD, 5)
        for j in range(4):
            x = s * (1.0 + 1.89 * j)
            diamond(x, -2.832, 37.8 - 1.54 * j, 0.44, 0.85, 0.186, LIGHT)
        # Hanging shrine lamps, graduated to follow the eaves.
        for j in range(2):
            x = s * (6.06 + 0.77 * j)
            h = 25.7 - 4 * j
            tube((x, -1.3, h + 1.76), (x, -1.3, 34), 0.073, BRASS, n=5)
            shell(
                (x, -1.3, h),
                [
                    (-1, 0.055, 0.055, 0),
                    (-0.43, 0.429, 0.388, 0),
                    (0.567, 0.429, 0.388, 0),
                    (1.098, 0.08, 0.08, 0),
                ],
                [BRASS, LIGHT, BRASS],
                6,
            )
            tube((x, -1.3, h + 0.89), (x, -1.3, h + 2), 0.094, GOLD, n=5)
    diamond(0, -2.81, 39, 0.69, 2.48, 0.33, BRASS)
    diamond(0, -3.04, 39, 0.37, 1.34, 0.22, GLOW)
    # Cross-section of the stepped landing, all the way down to the floor.
    for z, h, w, y, c in [
        (-0.2, 2.8, 23.18, -3.81, INK),
        (1.32, 0.31, 22.81, -3.77, BRASS),
        (1.71, 0.62, 19.4, -3.61, MORTAR),
        (2.34, 0.96, 14.11, -3.69, STONE),
        (2.96, 0.32, 14.26, -3.83, GOLD),
        (3.24, 0.41, 12.9, -3.49, INK),
    ]:
        box(0, (y + 0.68) * 0.5, z, w, 0.68 - y, h, c, 0.44)
    for j in range(-3, 4):
        diamond(j * 1.75, -3.777, 2.384, 0.38, 0.39, 0.19, BRASS)


def mantle():
    # Folded edge shared along the hem. Alternating facets pick up the
    # reflected light, with a fitted central cloth split across the knees.
    rows = []
    paints = []
    n = 28
    for z, w, d, y, c in [
        (3.39, 5.87, 1.629, -1.23, INK),
        (3.71, 6.02, 1.72, -1.23, BRASS),
        (4.13, 5.81, 1.792, -1.23, GOLD),
        (7.4, 4.64, 1.67, -1.248, HEM),
        (12.48, 3.58, 1.364, -1.23, SILK),
        (18.79, 3.53, 1.2, -0.98, SILK),
        (21.47, 4.93, 1.26, -0.91, HEM),
        (23.197, 3.91, 1.183, -1.08, SATIN),
        (24.75, 1.84, 1.0, -1.19, BLUE),
    ]:
        pts = []
        line = []
        for i in range(n):
            a = i * tau / n
            k = 1 if i % 2 else 0.856
            pts.append((w * k * cos(a), y + d * k * sin(a), z + 0.256 * cos(4 * a)))
            line.append([HEM, SILK, SATIN, SILK][i % 4] if c == SILK else c)
        rows.append(pts)
        if len(rows) > 1:
            paints.append(line)
    rings(rows, paints, True)
    for r, c, y in [(1.0, BRASS, -3.065), (0.89, INK, -3.196), (0.78, BLUE, -3.29)]:
        fin(
            [
                (0, 4.12 + 2.37 * (1 - r)),
                (-1.28 * r, 6.13),
                (-1.14 * r, 14.11),
                (1.14 * r, 14.11),
                (1.28 * r, 6.13),
            ],
            y,
            0.185,
            c,
        )
    for z in [6.46, 8.63, 10.80, 12.97]:
        diamond(0, -3.441, z, 0.607, 0.99, 0.12, GOLD)
        diamond(0, -3.539, z, 0.372, 0.636, 0.12, INK)
        diamond(0, -3.643, z, 0.144, 0.307, 0.12, JADE)
    for s in SIDES:
        pipe(
            [
                (x * s, y, z)
                for x, y, z in [
                    (5.62, -1.9, 3.99),
                    (4.27, -1.82, 7.6),
                    (3.13, -1.84, 13.8),
                    (4.0, -1.76, 20.4),
                ]
            ],
            0.201,
            GOLD,
        )
        # Heavy stepped armour over the shoulders.
        for j, col in enumerate([INK, BRASS, GOLD, SILK]):
            fin(
                [
                    (s * x, 18.93 + z + j * 0.373)
                    for x, z in [
                        (2.0, 1.0),
                        (4.24, -0.756),
                        (6.48, -0.906),
                        (5.43, 1.41),
                        (2.0, 3.36),
                    ]
                ],
                -1.338,
                2.08 + j * 0.065,
                col,
            )
        diamond(4.29 * s, -2.69, 21.254, 0.946, 1.211, 0.28, BRASS)
        diamond(4.29 * s, -2.875, 21.254, 0.522, 0.752, 0.14, LIGHT)
        # Fall of the oversized sleeves, edged in brass.
        a = V((4.48 * s, -1.499, 20.12))
        b = V((4.14 * s, -1.89, 14.07))
        c = V((2.708 * s, -2.785, 14.269))
        tube(a, b, 1.098, HEM, 1.39, 8)
        tube(b, c, 1.36, SATIN, 1.027, 9)
        for t, r, p in [
            (0.57, 1.213, BRASS),
            (0.79, 1.129, INK),
            (0.903, 1.082, LIGHT),
        ]:
            tube(b.lerp(c, t), b.lerp(c, t + 0.112), r, p, n=9)
        # Curved metal fingers wrap under the offering, thumb visible above.
        tube(c, (1.83 * s, -2.938, 14.041), 0.614, BRASS, 0.739, 7)
        for i in range(4):
            y = -3.55 + 0.34 * i
            x = s * (0.63 + abs(i - 1.7) * 0.13)
            pipe(
                [(s * 2.12, y, 14.09), (s * 1.45, y, 13.985), (x, y, 14.337)],
                0.158,
                LIGHT,
                6,
            )
        pipe(
            [
                (2.24 * s, -3.503, 14.129),
                (2.017 * s, -3.692, 14.619),
                (1.393 * s, -3.609, 14.812),
            ],
            0.192,
            GOLD,
        )
    for r, z, h, c in [
        (0.777, 14.186, 0.395, BRASS),
        (1.384, 14.543, 0.306, INK),
        (1.581, 14.822, 0.361, GOLD),
        (1.392, 15.12, 0.175, JADE),
    ]:
        shell(
            (0, -2.923, z), [(0, r, r * 0.723, 0), (h, r * 1.05, r * 0.745, 0)], c, 12
        )


def effigy():
    # Halo stands behind the face. The centre of the cowl is a black
    # opening around a single recessed lens, like the King's own mask.
    for d, r, w, c in [
        (-0.286, 5.713, 0.554, INK),
        (-0.524, 5.495, 0.188, BRASS),
        (-0.583, 4.966, 0.078, GOLD),
    ]:
        ring((0, d, 26.3), Y, r - w, r, 0.214, c, 32)
    for i in range(18):
        a = i * tau / 18
        x, z = cos(a) * 5.571, 26.3 + sin(a) * 5.571
        diamond(x, -0.709, z, 0.219, 0.38, 0.164, GOLD if i % 3 else GLOW)
    shell(
        (0, -1.13, 22.0),
        [
            (-0.64, 1.86, 0.972, 0),
            (1.98, 2.81, 1.22, 0),
            (5.54, 2.37, 1.29, -0.107),
            (8.712, 0.29, 0.734, 0.338),
        ],
        [INK, BLUE, SILK],
        10,
    )
    for r, y, col in [
        (1.0, -2.57, BRASS),
        (0.913, -2.733, SATIN),
        (0.826, -2.872, SEAM),
    ]:
        fin(
            [
                (x * r, 25.927 + z * r)
                for x, z in [
                    (-2.45, -2.56),
                    (-1.78, 2.208),
                    (0, 3.86),
                    (1.78, 2.208),
                    (2.45, -2.56),
                    (0, -3.46),
                ]
            ],
            y,
            0.231,
            col,
        )
    for s in SIDES:
        # Outer cowl extends down to the brooch.
        fin(
            [
                (s * x, z)
                for x, z in [
                    (1.746, 28.15),
                    (2.753, 25.614),
                    (3.177, 22.062),
                    (2.044, 20.56),
                    (1.61, 24.311),
                ]
            ],
            -2.68,
            0.417,
            SILK,
        )
        pipe(
            [
                (1.778 * s, -2.939, 28.24),
                (1.624 * s, -3.09, 24.23),
                (2.12 * s, -3.0, 20.59),
            ],
            0.134,
            GOLD,
        )
        pipe(
            [(s * 2.55, -2.714, 23.084), (s * 1.0, -2.553, 21.667), (0, -2.77, 21.42)],
            0.165,
            BRASS,
        )
    diamond(0, -2.981, 21.04, 1.22, 1.365, 0.256, GOLD)
    diamond(0, -3.238, 21.04, 0.828, 0.909, 0.329, JADE)
    for y, w, h, c in [
        (-3.043, 1.518, 0.567, GLASS),
        (-3.134, 1.354, 0.391, GLOW),
        (-3.226, 0.198, 0.326, BRIGHT),
    ]:
        diamond(0, y, 25.85, w, h, 0.146, c)
    diamond(0, -1.93, 31.32, 1.98, 4.558, 0.66, BRASS)
    diamond(0, -2.327, 31.47, 1.536, 3.872, 0.371, LIGHT)
    diamond(0, -2.614, 31.47, 1.196, 3.12, 0.317, INK)
    diamond(0, -2.876, 31.47, 0.626, 1.754, 0.217, JADE)
    # The floating charge and the satellites are the only moving parts.
    kit.joint = 1
    for j in range(4):
        a = j * tau / 4
        tube(
            (0, -3.282, 17.752),
            (2.38 * cos(a), -3.282, 17.752 + 2.164 * sin(a)),
            0.471,
            GLOW,
            0.01,
            5,
        )
    diamond(0, -3.611, 17.752, 0.581, 0.783, 0.411, BRIGHT)
    kit.joint = 2
    for i in range(7):
        a = i * tau / 7
        diamond(
            2.741 * cos(a), -3.357, 17.752 + 2.741 * sin(a), 0.133, 0.332, 0.222, JADE
        )
    finish()


def eclipse():
    begin("02 • The hour of closure")
    # Mount both arms over the flanking towers. The old keystone remains
    # visible in the aperture, with chains bowed by the weight of the disc.
    for side in SIDES:
        outline = []
        for i in range(32):
            t = i / 31
            a = -1.002 + t * 2.112
            r = 24.56
            w = 0.081 + 4.786 * sin(t * tau * 0.5) ** 1.048
            outline.append(((r * cos(a)) * side, r * sin(a) + 5.68, w))
        for reach, d, y, c in [
            (1.0, 1.88, 0.0, DUSK),
            (0.88, 0.591, -1.11, GOLD),
            (0.627, 0.277, -1.477, BRASS),
            (0.45, 0.124, -1.671, LIGHT),
        ]:
            for i in range(len(outline) - 1):
                q = []
                for j, k in [(i, -1), (i + 1, -1), (i + 1, 1), (i, 1)]:
                    x, z, w = outline[j]
                    q.append((x + side * k * reach * w, z))
                fin(q, y, d, c)
        for i in [10, 20]:
            x, z, w = outline[i]
            fin(
                [
                    (x - w - 1, z - 1.48),
                    (x + w + 1, z - 0.865),
                    (x + w + 1, z + 0.93),
                    (x - w - 1, z + 1.13),
                ],
                0,
                4.18,
                INK,
            )
            for h, r, c in [
                (-2.158, 1.583, BRASS),
                (-2.361, 1.043, GOLD),
                (-2.57, 0.713, JADE),
            ]:
                wheel(x, h, z, r, 0.306, c, 8)
        x, z, _ = outline[20]
        last = V((x, 0, z))
        for i in range(1, 16):
            t = i / 15
            pos = V(
                (x * (1 - t) + side * 6.1 * t, 0, z * (1 - t) + 3 * t - 7 * t * (1 - t))
            )
            tube(last, pos, 0.416 if i % 2 else 0.257, INK, n=5)
            last = pos
    for r, q, y, c in [
        (7.763, 5.711, 0, INK),
        (7.583, 6.918, -1.071, GOLD),
        (6.909, 6.019, -1.073, BRASS),
        (6.029, 5.67, -1.229, LIGHT),
    ]:
        ring((0, y, 0), Y, q, r, 0.413 if y != 0 else 2.076, c, 36)
    for i in range(16):
        a = i * tau / 16
        b = 10.961 if i % 2 == 0 else 9.117
        fin(
            [
                (7.42 * cos(a - 0.126), 7.42 * sin(a - 0.126)),
                (b * cos(a), b * sin(a)),
                (7.42 * cos(a + 0.126), 7.42 * sin(a + 0.126)),
            ],
            0,
            1.772,
            GOLD,
        )
        wheel(7.178 * cos(a), -1.487, 7.178 * sin(a), 0.26, 0.514, GLOW, 6)
    finish()


def bake():
    begin("01 • Keeper of the last light")
    niche()
    mantle()
    effigy()
    eclipse()
    scene = bpy.data.scenes.new("OVERSLOP • The hour of closure")
    scene.display.shading.color_type = "MATERIAL"
    for i, (_, obj) in enumerate(kit.objects):
        obj["model_id"] = 128 + i
        obj.location = (i * 56, 0, i * 16)
        scene.collection.objects.link(obj)
    scene.view_layers[0].update()
    bpy.data.libraries.write(str(kit.OUT / "Sanctum.blend"), {scene}, compress=True)
    (kit.OUT / "sanctum.bin").write_bytes(b"".join(kit.models))


if __name__ == "__main__":
    bake()
