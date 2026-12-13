"""Loading doors, hillside hatches and utility racks for the long depots.

Run in an empty Blender scene. The ribbed wall lies at Y=0, the street is
at -Y and Z=0 is the upper edge of the foundation. The jambs, reveals and
door panels reach below the walking surface on the downhill side.
"""

import sys
from math import cos, sin, tau
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import bpy
import frontier as kit
from actors.enamel import (
    COAL,
    COPPER,
    FIRE,
    GOLD,
    HONEY,
    INK,
    MILK,
    SEA,
    SIDES,
    SKY,
    Y,
    pipe,
    ring,
)
from frontier import begin, box, fin, finish, tube, wheel

PANEL, EDGE, SHADE = "71858D", "BFC6BB", "3C4961"
STRIPE, STEEL_BLUE, WARNING = "FFBE21", "275571", "E74721"
IRON, RIM, SLATE, BOLT = "34465A", "A4A999", "4F5F6D", "DDC48D"


def pilot(x, z, wide=1):
    box(x, -0.215, z, 0.424 * wide, 0.223, 0.215, INK, 0.03)
    kit.joint = 4
    box(x, -0.34, z, 0.292 * wide, 0.074, 0.111, MILK, 0.024)
    kit.joint = 0


def loading():
    begin("Freight • lifting bay")
    # Sunken roller, green power box and separate folded steel returns.
    box(0, -0.052, 1.494, 4.618, 0.348, 4.795, INK)
    kit.joint = 1
    box(0, -0.244, 1.417, 4.377, 0.056, 4.624, PANEL)
    kit.joint = 0
    for side in SIDES:
        box(side * 2.42, -0.097, 1.565, 0.382, 0.471, 5.208, SHADE, 0.057)
        box(side * 2.415, -0.341, 1.651, 0.25, 0.073, 4.847, EDGE)
        box(side * 2.294, -0.391, 1.581, 0.064, 0.039, 4.914, IRON)
        for z in [1.544, 2.49, 3.417]:
            wheel(side * 2.43, -0.395, z, 0.047, 0.057, COAL, n=6)
        box(side * 2.341, -0.311, 0.226, 0.764, 0.421, 2.353, IRON, 0.082)
        box(side * 2.34, -0.529, 0.281, 0.532, 0.052, 2.117, COAL)
        kit.joint = 2
        box(side * 2.342, -0.576, 0.477, 0.383, 0.058, 1.511, STRIPE)
        kit.joint = 0
        box(side * 2.34, -0.568, 1.273, 0.641, 0.055, 0.111, HONEY)
        # Two diagonal stays carry the cantilever.
        tube(
            (side * 2.435, -0.286, 3.35), (side * 2.435, -0.921, 4.022), 0.077, INK, n=5
        )
        box(side * 2.393, -0.586, 4.018, 0.184, 0.901, 0.121, IRON)
        box(side * 1.403, -0.293, 0.526, 0.653, 0.098, 0.15, INK)
        box(side * 1.403, -0.357, 0.563, 0.452, 0.063, 0.056, RIM)
    box(0, -0.269, 0.144, 4.431, 0.141, 0.18, IRON)
    box(0, -0.317, 0.069, 4.397, 0.096, 0.055, RIM)
    box(0, -0.124, 3.873, 5.342, 0.39, 0.364, IRON, 0.051)
    # The reels share a rail above the door. Leave the centre of the
    # number clear, even with the hook swinging to the inside.
    box(0, -0.426, 3.966, 5.568, 0.231, 0.127, COPPER)
    box(0, -0.531, 4.125, 5.622, 1.19, 0.092, SLATE)
    for j in range(19):
        box((j - 9) * 0.296, -0.546, 4.194, 0.051, 1.17, 0.071, RIM)
    box(0, -1.124, 4.115, 5.681, 0.114, 0.137, FIRE)
    box(0, -1.174, 4.048, 5.68, 0.026, 0.036, INK)
    pilot(0, 3.816, 2.2)
    box(-1.412, -0.773, 3.988, 0.486, 0.56, 0.133, INK)
    wheel(-1.412, -0.756, 3.815, 0.228, 0.172, INK)
    wheel(-1.412, -0.849, 3.815, 0.168, 0.057, GOLD)
    wheel(-1.412, -0.911, 3.815, 0.063, 0.092, STEEL_BLUE)
    kit.joint = 5
    for dx in (-0.081, 0.081):
        tube(
            (-1.412 + dx, -0.776, 3.726), (-1.412 + dx, -0.776, 3.066), 0.027, INK, n=5
        )
    wheel(-1.412, -0.776, 3.038, 0.139, 0.138, IRON, n=8)
    wheel(-1.412, -0.855, 3.038, 0.085, 0.044, GOLD, n=6)
    ring((-1.412, -0.776, 2.796), Y, 0.088, 0.166, 0.084, STRIPE, 10, tau * 0.77, 0.2)
    kit.joint = 0
    # An enclosed alarm and access reader on the opposite return.
    box(2.442, -0.429, 2.066, 0.388, 0.255, 0.722, SEA, 0.066)
    box(2.442, -0.579, 2.163, 0.264, 0.074, 0.299, INK)
    box(2.442, -0.621, 2.199, 0.166, 0.037, 0.103, SKY)
    for j in (-1, 1):
        wheel(
            2.442 + j * 0.075,
            -0.594,
            1.903,
            0.049,
            0.084,
            WARNING if j < 0 else HONEY,
            n=7,
        )
    finish()


def hatch():
    begin("Freight • service hatch")
    # Chamfered in the plane of the wall, with a square corner on the hinge side.
    for width, base, step, r, y, t, c in [
        (1.196, -2.17, 3.176, 0.397, -0.016, 0.282, INK),
        (1.104, -2.144, 3.077, 0.367, -0.159, 0.188, EDGE),
        (0.959, -2.126, 2.931, 0.327, -0.232, 0.16, SHADE),
        (0.862, -2.092, 2.813, 0.315, -0.334, 0.089, PANEL),
    ]:
        fin(
            [
                (-width, base),
                (width, base),
                (width, step - r),
                (width - r, step),
                (-width, step),
            ],
            y,
            t,
            c,
        )
    # A fixed ladder under the threshold. Only the steps above grade
    # are exposed on a hillside. The deepest stringer reaches 2 m down.
    for side in SIDES:
        box(side * 0.623, -0.419, -1.01, 0.114, 0.17, 2.239, IRON)
    for i in range(7):
        z = -0.062 - i * 0.308
        box(0, -0.517, z, 1.363, 0.269, 0.093, IRON)
        box(0, -0.653, z + 0.009, 1.274, 0.039, 0.052, GOLD)
    for z in (0.38, 1.421, 2.48):
        box(-0.945, -0.436, z, 0.49, 0.091, 0.198, IRON, 0.027)
        tube(
            (-0.979, -0.504, z - 0.156), (-0.979, -0.504, z + 0.156), 0.065, COPPER, n=7
        )
        wheel(-0.797, -0.493, z, 0.045, 0.046, BOLT, n=6)
    box(0, -0.356, 0.22, 1.851, 0.134, 0.225, IRON)
    kit.joint = 2
    box(0, -0.436, 0.221, 1.701, 0.035, 0.135, STRIPE)
    kit.joint = 1
    box(-0.044, -0.4, 2.12, 1.135, 0.031, 0.792, SHADE)
    kit.joint = 0
    for j in range(4):
        box(-0.27, -0.419, 0.65 + 0.11 * j, 0.637, 0.066, 0.058, INK)
    box(0.596, -0.437, 1.258, 0.258, 0.13, 0.81, IRON, 0.032)
    pipe(
        [
            (0.596, -0.461, 1.548),
            (0.596, -0.615, 1.548),
            (0.596, -0.615, 1.014),
            (0.596, -0.461, 1.014),
        ],
        0.054,
        HONEY,
    )
    # Access intercom with power brought down from the bulkhead lamp.
    pipe(
        [
            (0.229, -0.164, 3.09),
            (0.229, -0.164, 3.294),
            (1.334, -0.164, 3.294),
            (1.334, -0.164, 1.53),
        ],
        0.056,
        INK,
    )
    box(1.342, -0.118, 1.409, 0.379, 0.41, 0.627, COAL, 0.043)
    box(1.342, -0.341, 1.416, 0.273, 0.064, 0.455, EDGE)
    box(1.342, -0.386, 1.49, 0.167, 0.031, 0.141, SEA)
    wheel(1.342, -0.388, 1.313, 0.057, 0.049, WARNING, n=7)
    pilot(-0.362, 3.112, 1.46)
    finish()


def cooling():
    begin("Freight • salt condenser")
    # The coolant loop runs under the inlet and around the pressure dial.
    box(0, 0.029, 1.339, 2.67, 0.252, 2.464, SLATE, 0.108)
    box(0, -0.108, 1.34, 2.537, 0.078, 2.312, IRON)
    box(-0.344, -0.156, 1.606, 1.674, 0.128, 1.657, EDGE)
    wheel(-0.344, -0.271, 1.607, 0.739, 0.251, INK, n=16)
    ring((-0.344, -0.468, 1.607), Y, 0.714, 0.795, 0.197, SHADE, 16)
    ring((-0.344, -0.576, 1.607), Y, 0.687, 0.747, 0.065, COPPER, 16)
    # Pivots are local to the steel inlet, never the centre of the whole panel.
    kit.joint = 3
    for i in range(7):
        a = i * tau / 7

        def at(x, z, a=a):
            return (-0.344 + x * cos(a) - z * sin(a), 1.607 + x * sin(a) + z * cos(a))

        fin(
            [
                at(x, z)
                for x, z in [
                    (0.09, -0.047),
                    (0.463, -0.178),
                    (0.635, -0.07),
                    (0.649, 0.11),
                    (0.473, 0.037),
                    (0.133, 0.081),
                ]
            ],
            -0.47,
            0.061,
            RIM,
        )
    kit.joint = 0
    wheel(-0.344, -0.566, 1.607, 0.184, 0.154, SHADE)
    wheel(-0.344, -0.649, 1.607, 0.104, 0.055, STRIPE, n=7)
    for j in (-1, 1):
        for i in (-1, 1):
            wheel(-0.344 + j * 0.749, -0.279, 1.608 + i * 0.723, 0.055, 0.168, INK, n=6)
    pipe(
        [
            (-1.085, -0.06, 0.469),
            (-1.085, -0.383, 0.469),
            (0.81, -0.383, 0.469),
            (0.81, -0.383, 2.196),
            (0.81, -0.059, 2.196),
        ],
        0.13,
        COPPER,
    )
    for x in (-0.717, 0.351):
        tube((x - 0.068, -0.383, 0.469), (x + 0.068, -0.383, 0.469), 0.173, SEA, n=7)
    for z in (0.732, 1.964):
        tube((0.81, -0.383, z - 0.064), (0.81, -0.383, z + 0.064), 0.163, GOLD, n=7)
    for y, t, r, c in [
        (-0.399, 0.297, 0.351, SHADE),
        (-0.561, 0.119, 0.31, COPPER),
        (-0.626, 0.061, 0.237, MILK),
    ]:
        wheel(0.818, y, 1.323, r, t, c, n=12)
    tube((0.818, -0.675, 1.323), (0.922, -0.675, 1.448), 0.029, INK, n=5)
    wheel(0.818, -0.692, 1.323, 0.047, 0.028, WARNING, n=7)
    for z in (0.28, 2.48):
        box(0, -0.176, z, 2.68, 0.12, 0.076, COAL)
    finish()


def bake():
    scene = bpy.data.scenes.new("OVERSLOP • Freight exchange")
    scene.display.shading.color_type = "MATERIAL"
    for i, model in enumerate((loading, hatch, cooling)):
        model()
        _, obj = kit.objects[-1]
        obj["model_id"] = 132 + i
        obj.location = (i * 6, 0, 0)
        scene.collection.objects.link(obj)
    scene.view_layers[0].update()
    bpy.data.libraries.write(str(kit.OUT / "Freight.blend"), {scene}, compress=True)
    (kit.OUT / "freight.bin").write_bytes(b"".join(kit.models))


if __name__ == "__main__":
    bake()
