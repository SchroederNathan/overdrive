"""Water-powered pressure lifts on the dry faces of the twelve working dams.

The intake runs along +Y. The runner heads south into the print on the
turbine. Blender shows an eighteen-metre rig with an animated impeller.
Repeat the straight four-metre riser to fit the actual crest in game.
"""

import sys
from math import cos, sin, tau
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import bmesh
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
    OX,
    SEA,
    SIDES,
    SKY,
    TURQ,
    Z,
    ball,
    pipe,
    ring,
    shell,
)
from frontier import begin, box, fin, finish, loft, tube, wheel

BLUE, STEEL, SILVER, RIM = "245576", "394C63", "96B4C0", "DD8849"
PULSE, VALVE, VANE = 4, 2, 1
X0 = 2.03
LINE = 1.024


def sign(x, y, z, w, paint, thickness, floor=False):
    corners = [(-1, -0.23), (-1, 0.092), (0, 0.773), (1, 0.092), (1, -0.23), (0, 0.406)]
    if floor:
        base = [(x + a * w, y - b * w) for a, b in corners]
        loft([[(a, b, z + thickness * j) for a, b in base] for j in (0, 1)], paint)
    else:
        fin([(x + a * w, z + b * w) for a, b in corners], y, thickness, paint)


def dial(x, y, z, k):
    tube((x, y, z - k * 1.5), (x, y, z), 0.163 * k, COPPER, n=7)
    for d, r, h, c in [
        (0, 1, 0.51, INK),
        (0.29, 0.92, 0.19, GOLD),
        (0.39, 0.8, 0.12, MILK),
    ]:
        wheel(x, y + k * d, z, k * r, h * k, c, 12)
    for i in range(-3, 4):
        a = i * 0.65
        tube(
            (x + k * 0.57 * sin(a), y + 0.47 * k, z + k * 0.57 * cos(a)),
            (x + k * 0.76 * sin(a), y + 0.47 * k, z + k * 0.76 * cos(a)),
            k * 0.044,
            FIRE if i >= 2 else STEEL,
            n=4,
        )
    kit.joint = VALVE
    tube(
        (x, y + 0.51 * k, z),
        (x + k * 0.36, y + 0.51 * k, z + k * 0.54),
        k * 0.068,
        INK,
        n=5,
    )
    kit.joint = 0
    wheel(x, y + 0.565 * k, z, k * 0.142, k * 0.101, OX, 7)


def impeller():
    begin("Updraft • bellows and turbine")
    # Sunken pan, gasket, castellated trim and four exposed air springs.
    tube((0, 0, -0.173), (0, 0, 0.016), 1.675, INK, 1.574, 24)
    for inner, outer, z, depth, color in [
        (1.2, 1.654, 0.029, 0.113, BLUE),
        (1.561, 1.641, 0.091, 0.046, SILVER),
        (1.219, 1.559, 0.081, 0.036, INK),
        (1.067, 1.215, 0.074, 0.12, COPPER),
        (1.071, 1.168, 0.139, 0.035, HONEY),
        (0.977, 1.082, 0.058, 0.078, COAL),
    ]:
        ring((0, 0, z), Z, inner, outer, depth, color, 24)
    for i in range(12):
        a = i * tau / 12
        ring(
            (0, 0, 0.104),
            Z,
            1.235,
            1.531,
            0.039,
            FIRE if i % 3 else RIM,
            3,
            0.465,
            a - 0.233,
        )
        x, y = 1.42 * cos(a), 1.42 * sin(a)
        tube((x, y, 0.106), (x, y, 0.137), 0.047, STEEL, n=6)
    for side in SIDES:
        x = side * 1.76
        for d in SIDES:
            y = d * 0.539
            box(x, y, 0.017, 0.679, 0.406, 0.341, STEEL, 0.075)
            for t in [-0.135, -0.051, 0.033, 0.117]:
                box(x + t, y, 0.063, 0.047, 0.451, 0.31, RIM, 0.019)
            box(x + side * 0.26, y, 0.052, 0.098, 0.485, 0.365, BLUE, 0.032)
            pipe(
                [
                    (x - side * 0.29, y, 0.061),
                    (x - side * 0.204, y + 0.342 * d, 0.097),
                    (x - side * 0.495, y + 0.52 * d, 0.064),
                ],
                0.053,
                COPPER,
            )
        dial(x, 0.713, 0.301, 0.139)
    kit.joint = VANE
    for i in range(3):

        def blade(r, t, z, sector=i):
            a = sector * tau / 3 + t
            return (cos(a) * r, sin(a) * r, z)

        edges = [
            (0.256, -0.104),
            (0.88, -0.403),
            (1.02, -0.313),
            (1.037, 0.312),
            (0.871, 0.533),
            (0.341, 0.501),
        ]
        loft(
            [[blade(r, t, h + 0.024 * t) for r, t in edges] for h in (0.032, 0.074)],
            BLUE,
        )
        pipe([blade(r, t, 0.087 + 0.024 * t) for r, t in edges[1:5]], 0.023, HONEY, n=4)
    kit.joint = 0
    tube((0, 0, 0.032), (0, 0, 0.147), 0.487, STEEL, 0.447, 16)
    ring((0, 0, 0.148), Z, 0.365, 0.441, 0.053, GOLD, 16)
    kit.joint = PULSE
    sign(0, 0.05, 0.168, 0.263, TURQ, 0.032, True)
    ring((0, 0, 0.065), Z, 0.934, 0.966, 0.067, SKY, 24)
    kit.joint = 0
    finish()


def intake():
    begin("Updraft • air chest and manometers")
    for side in SIDES:
        # Copper return and fluted diaphragm on a steel shoe in the slope.
        x = side * 3.04
        box(x, 0.948, 0.177, 1.551, 1.821, 0.798, INK, 0.16)
        for u in (-0.49, 0.49):
            box(x + u, 0.976, 0.405, 0.25, 1.89, 0.903, BLUE, 0.083)
            tube((x + u, 1.646, 0.792), (x + u, 1.646, 0.896), 0.087, GOLD, n=6)
        for j, c in enumerate([COPPER, OX, COPPER, COAL, COPPER, OX, COPPER]):
            wheel(x, 0.56 + 0.153 * j, 1.075, 0.678 - (j % 2) * 0.085, 0.161, c, 12)
        for y, r, h, c in [
            (0.342, 0.75, 0.328, STEEL),
            (1.625, 0.729, 0.277, STEEL),
            (1.754, 0.655, 0.132, GOLD),
            (1.821, 0.566, 0.111, BLUE),
        ]:
            wheel(x, y, 1.075, r, h, c, 12)
        dial(x, 1.863, 1.075, 0.443)
        pipe(
            [
                (x, LINE, 1.368),
                (x, LINE, 2.03),
                (x - 0.179 * side, LINE, 2.24),
                (side * 2.309, LINE, 2.552),
                (side * X0, LINE, 2.792),
                (side * X0, LINE, 4.015),
            ],
            0.259,
            COPPER,
            n=10,
        )
        for a, z, k in [(3.04, 1.767, 0.364), (X0, 3.626, 0.341), (X0, 3.957, 0.329)]:
            tube(
                (a * side, LINE, z - 0.109), (a * side, LINE, z + 0.109), k, STEEL, n=10
            )
        # The pressure line sinks into the ground beside the launch deck.
        pipe(
            [
                (x, 1.602, 0.654),
                (x, 2.115, 0.593),
                (x - 0.372 * side, 2.693, 0.295),
                (x - 0.663 * side, 3.29, 0.106),
                (x - 0.935 * side, 3.49, -0.024),
            ],
            0.138,
            COPPER,
            n=8,
        )
    box(0, 0.181, 1.59, 2.932, 1.354, 3.792, STEEL, 0.127)
    box(0, 0.851, 1.68, 2.774, 0.174, 3.486, INK, 0.072)
    for i, z in enumerate([0.689, 1.736, 2.784]):
        sign(0, 0.994, z, 1.193, BLUE, 0.173)
        sign(0, 1.09, z, 1.127, GOLD, 0.067)
        kit.joint = PULSE
        sign(0, 1.137, z + 0.025, 1.018, TURQ, 0.054)
        kit.joint = 0
        for side in SIDES:
            wheel(1.092 * side, 1.15, z - 0.074, 0.054, 0.063, STEEL, n=6)
    finish()


def riser():
    begin("Updraft • four metre pressure line")
    for side in SIDES:
        x = side * X0
        box(x, 0.12, 1.97, 1.34, 1.442, 1.355, STEEL, 0.19)
        box(x, 0.843, 1.97, 1.222, 0.108, 1.293, BLUE, 0.039)
        for i in SIDES:
            for j in SIDES:
                wheel(x + 0.48 * i, 0.927, 1.97 + 0.488 * j, 0.081, 0.126, HONEY, n=6)
        tube((x, LINE, 0), (x, LINE, 4.0), 0.259, COPPER, n=10)
        for z, w, k, c in [
            (1.97, 0.813, 0.336, INK),
            (1.97, 0.49, 0.38, STEEL),
            (1.647, 0.13, 0.404, RIM),
            (2.293, 0.13, 0.404, RIM),
            (0.0, 0.132, 0.307, STEEL),
        ]:
            tube((x, LINE, z - w * 0.5), (x, LINE, z + w * 0.5), k, c, n=10)
        kit.joint = PULSE
        tube((x, LINE, 1.871), (x, LINE, 2.069), 0.392, TURQ, n=10)
        box(x, LINE + 0.239, 0.839, 0.122, 0.067, 0.966, SKY, 0.021)
        box(x, LINE + 0.239, 3.16, 0.122, 0.067, 0.966, SKY, 0.021)
        kit.joint = 0
    finish()


def release():
    begin("Updraft • overflow and brass bell")
    for side in SIDES:
        x = side * X0
        # Turn the high pipes back over the drowned side on either side
        # of the running lane. Keep both elbows below the lip at X0.
        pipe(
            [
                (x, LINE, -1.993),
                (x, LINE, -1.386),
                (x + 0.192 * side, LINE, -1.101),
                (x + 0.399 * side, LINE, -0.971),
                (3.25 * side, LINE, -0.971),
                (3.498 * side, LINE, -0.851),
                (3.675 * side, LINE, -0.648),
                (3.675 * side, LINE, 0.821),
            ],
            0.259,
            COPPER,
            n=10,
        )
        box(side * 3.411, -0.351, -0.682, 2.108, 3.521, 1.16, STEEL, 0.239)
        box(side * 3.554, 0.065, -0.087, 1.799, 2.803, 0.241, BLUE, 0.132)
        m = side * 3.675
        shell(
            (m, 0.424, 0.04),
            [
                (0, 0.58, 0.58, 0),
                (0.241, 0.718, 0.718, 0),
                (0.881, 0.718, 0.718, 0),
                (1.422, 0.628, 0.628, 0),
                (1.616, 0.474, 0.474, 0),
                (1.779, 0.152, 0.152, 0),
            ],
            FIRE,
            n=12,
        )
        for z in [0.19, 0.871, 1.525]:
            ring((m, 0.424, z), Z, 0.562, 0.762 if z < 1.0 else 0.64, 0.143, GOLD, 12)
        tube((m, 0.424, 1.68), (m, 0.424, 1.991), 0.173, SEA, n=8)
        kit.joint = PULSE
        wheel(m, 1.161, 0.51, 0.187, 0.061, TURQ, 10)
        kit.joint = 0
        box(side * 3.42, 1.473, -0.564, 1.929, 0.161, 0.223, HONEY, 0.04)
    # The bell sits below the landing rather than in the flight path.
    box(0, 0.158, -0.473, 4.965, 1.218, 0.42, STEEL, 0.086)
    box(0, 0.73, -0.323, 1.001, 0.994, 0.31, GOLD, 0.119)
    kit.joint = 3
    shell(
        (0, 0.939, -1.354),
        [
            (0, 0.517, 0.476, 0),
            (0.121, 0.533, 0.506, 0),
            (0.239, 0.438, 0.401, 0),
            (0.618, 0.276, 0.259, 0),
            (0.746, 0.116, 0.106, 0),
            (0.969, 0.091, 0.084, 0),
        ],
        GOLD,
    )
    ball((0, 0.938, -1.419), 0.138, RIM, 8, 4)
    kit.joint = 0
    finish()


def edit_rotor(scene, casing):
    # Leave an editable 60 fps preview of the same pivot and sense of
    # rotation used by the game. The binary stays a single indexed mesh.
    shaft = bpy.data.objects.new("Three vanes • Z bearing", casing.data.copy())
    scene.collection.objects.link(shaft)
    shaft.location = casing.location
    for obj in (shaft, casing):
        mesh = bmesh.new()
        mesh.from_mesh(obj.data)
        code = mesh.faces.layers.int["joint"]
        omit = [f for f in mesh.faces if (f[code] == VANE) != (obj == shaft)]
        bmesh.ops.delete(mesh, geom=omit, context="FACES")
        mesh.to_mesh(obj.data)
        mesh.free()
        obj.data.update()
    shaft.driver_add("rotation_euler", 2).driver.expression = "-(frame-1)*0.08"


def bake():
    scene = bpy.data.scenes.new("OVERSLOP • Spillway lift")
    scene.display.shading.color_type = "MATERIAL"
    scene.render.fps = 60
    scene.frame_end = 240
    for i, (model, at) in enumerate(
        [
            (impeller, (0, 4, 0)),
            (intake, (0, 0, 0)),
            (riser, (0, 0, 4)),
            (release, (0, 0, 18)),
        ]
    ):
        model()
        _, obj = kit.objects[-1]
        obj["model_id"] = 137 + i
        obj.location = at
        scene.collection.objects.link(obj)
        if i == 0:
            edit_rotor(scene, obj)
        if i == 2:
            for z in (8, 12):
                link = obj.copy()
                link.location = (0, 0, z)
                scene.collection.objects.link(link)
    scene.view_layers[0].update()
    assert len(kit.models) == 4
    bpy.data.libraries.write(str(kit.OUT / "Updraft.blend"), {scene}, compress=True)
    (kit.OUT / "updraft.bin").write_bytes(b"".join(kit.models))


if __name__ == "__main__":
    bake()
