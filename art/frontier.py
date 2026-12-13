"""OVERSLOP's field kit. Run in an empty Blender scene, including via Blender MCP.

Each model has one mesh with indexed enamel colours. The face attribute "joint"
drives linked hips, knees, elbows, rotors and attack poses on the GPU. +Y is forward.
"""

import random
import runpy
import struct
import sys
from math import cos, sin, tau
from pathlib import Path

import bpy
from mathutils import Vector as V

OUT = Path(__file__).resolve().parent.parent / "assets"
INK, COAL, STEEL, ALLOY = "162032", "30394C", "576477", "9BACAE"
SUN, HONEY, RUST, RED = "FFBC1B", "FFDF51", "C66936", "F14326"
WHITE, GLOW, EYE, BLUE = "FFF1D1", "5EFFFF", "FF5719", "3385AE"
rng = random.Random(7208)
models, paints, objects = [], {}, []


def material(color):
    if color not in paints:
        m = bpy.data.materials.new("OD / " + color)
        m.diffuse_color = (*[(n / 255) ** 2.2 for n in bytes.fromhex(color)], 1)
        paints[color] = m
    return paints[color]


def begin(name):
    global points, faces, palette, surfaces, joint, joints, title
    title = name
    points, faces, palette, surfaces, joints = [], [], [], [], []
    joint = 0


def solid(pts, polys, color):
    off = len(points)
    points.extend(pts)
    colors = color if isinstance(color, list) else [color] * len(polys)
    for face, paint in zip(polys, colors, strict=True):
        if paint not in palette:
            palette.append(paint)
        faces.append(tuple(off + i for i in face))
        surfaces.append(palette.index(paint))
        joints.append(joint)


def loft(rings, color):
    n = len(rings[0])
    sides = []
    for k in range(len(rings) - 1):
        for i in range(n):
            a, b = k * n + i, k * n + (i + 1) % n
            sides.append((a, b, b + n, a + n))
    sides.extend(
        [tuple(reversed(range(n))), tuple(range(n * (len(rings) - 1), n * len(rings)))]
    )
    solid([p for row in rings for p in row], sides, color)


def box(x, y, z, w, d, h, c, b=0, tilt=0, turn=0):
    a, e = w * 0.5, d * 0.5
    b = min(b, a * 0.85, e * 0.85)
    xy = (
        [(-a, -e), (a, -e), (a, e), (-a, e)]
        if not b
        else [
            (-a + b, -e),
            (a - b, -e),
            (a, -e + b),
            (a, e - b),
            (a - b, e),
            (-a + b, e),
            (-a, e - b),
            (-a, -e + b),
        ]
    )
    loft(
        [
            [
                (
                    x + u * cos(turn) - v * sin(turn) + tilt * i,
                    y + u * sin(turn) + v * cos(turn),
                    z + h * 0.5 * i,
                )
                for u, v in xy
            ]
            for i in (-1, 1)
        ],
        c,
    )


def tube(a, b, r, c, tip=None, n=8):
    a, b = V(a), V(b)
    axis = (b - a).normalized()
    i = axis.orthogonal().normalized()
    j = axis.cross(i)
    circle = [i * cos(tau * k / n) + j * sin(tau * k / n) for k in range(n)]
    loft(
        [
            [p + u * rad for u in circle]
            for p, rad in ((a, r), (b, r if tip is None else tip))
        ],
        c,
    )


def wheel(x, y, z, r, thick, c, n=10):
    tube((x, y - thick * 0.5, z), (x, y + thick * 0.5, z), r, c, n=n)


def arc(x, y, z, r, w, c, n=16, horizontal=False):
    def at(t):
        return (
            (x + r * cos(t), y + r * sin(t), z)
            if horizontal
            else (x + r * cos(t), y, z + r * sin(t))
        )

    for i in range(n):
        tube(at(tau * i / n), at(tau * (i + 1) / n), w, c, n=5)


def finish(height=None, *, uvs=None):
    mesh = bpy.data.meshes.new(title)
    if height:
        base = min(p[2] for p in points)
        scale = height / (max(p[2] for p in points) - base)
        points[:] = [(x * scale, y * scale, (z - base) * scale) for x, y, z in points]
    mesh.from_pydata(points, [], faces)
    mesh.update()
    for c in palette:
        mesh.materials.append(material(c))
    mesh.polygons.foreach_set("material_index", surfaces)
    mesh.attributes.new("joint", "INT", "FACE").data.foreach_set("value", joints)
    if uvs:
        layer = mesh.uv_layers.new(name="Leaf brush")
        for loop in mesh.loops:
            if loop.vertex_index in uvs:
                u, v = uvs[loop.vertex_index]
                layer.uv[loop.index].vector = (u, 1 - v)
    assert not mesh.validate(), title
    obj = bpy.data.objects.new(title, mesh)
    objects.append((title, obj))
    obj["overslop_kit"] = True
    bpy.context.collection.objects.link(obj)
    obj.location = (len(models) % 6 * 5, len(models) // 6 * 6, 0)
    mesh.calc_loop_triangles()
    # Vertex identifiers are local to each model. Face normals are recovered by the importer.
    data = bytearray(struct.pack("<II", len(mesh.vertices), len(mesh.loop_triangles)))
    for v in mesh.vertices:
        # Leaf patches carry paint coordinates in the three bytes that
        # normally hold a smoothed ink-hull direction. The renderer gets
        # the normal for light from the three actual positions.
        normal = v.normal if not uvs or v.index not in uvs else (*uvs[v.index], 0)
        data.extend(struct.pack("<3f3bx", *v.co, *(round(q * 127) for q in normal)))
    for tri in mesh.loop_triangles:
        data.extend(
            struct.pack(
                "<HHH3sB",
                *tri.vertices,
                bytes.fromhex(palette[tri.material_index]),
                joints[tri.polygon_index],
            )
        )
    models.append(data)
    print(len(models) - 1, title, len(mesh.loop_triangles))


def fin(outline, y, width, c):
    """Extrude a panel drawn in the XZ plane, fixing its winding on reflection."""
    area = sum(
        a[0] * b[1] - b[0] * a[1] for a, b in zip(outline, outline[1:] + outline[:1])
    )
    if area > 0:
        outline = outline[::-1]
    loft(
        [[(x, y + delta, z) for x, z in outline] for delta in (-width / 2, width / 2)],
        c,
    )


def hinge(x, y, z, r):
    """A two-tone exposed bearing on the outside of a left or right limb."""
    s = 1 if x > 0 else -1
    for d, a, c in [
        (0.0, 1.0, INK),
        (0.21, 0.77, ALLOY),
        (0.33, 0.49, COAL),
        (0.46, 0.21, SUN),
    ]:
        tube((x + s * d * r, y, z), (x + s * (d + 0.24) * r, y, z), r * a, c, n=7)


def hollow_king():
    """Ritual machine suspended in a shattered, counter-rotating eclipse."""
    global joint
    begin("The Hollow King")
    gold, brass, ash = "F6AB38", "A64F28", "D8D1AA"
    night, violet, iris = "19172D", "514271", "FF492A"

    def shard(x, z, h, w, lean, y, c):
        fin(
            [
                (x - w / 2, z),
                (x - w * 0.53 + lean * 0.35, z + h * 0.46),
                (x + lean, z + h),
                (x + w * 0.46 + lean * 0.35, z + h * 0.31),
                (x + w / 2, z),
            ],
            y,
            w * 0.52,
            c,
        )

    # 0..4 in model space. Planes facing +Y. Two floating segmented
    # calendars surround the axial void, with luminous keys around its iris.
    for joint, rad, y, count, thick in [
        (1, 1.63, -0.56, 20, 0.119),
        (2, 1.377, -0.44, 12, 0.057),
    ]:
        for i in range(count):
            t = (i + 0.5) * tau / count

            def polar(delta, r, t=t, count=count):
                a = t + tau / count * delta
                return (cos(a) * r, 2.27 + sin(a) * r)

            a, b = polar(-0.435, rad), polar(0.435, rad)
            corners = [
                polar(-0.46, rad - thick),
                polar(0.46, rad - thick),
                polar(0.41, rad + thick),
                polar(-0.41, rad + thick),
            ]
            fin(corners, y, 0.229 if joint == 1 else 0.126, night)
            fin(
                [
                    polar(-0.32, rad - thick * 0.57),
                    polar(0.42, rad - thick * 0.57),
                    polar(0.42, rad + thick * 0.57),
                    polar(-0.32, rad + thick * 0.57),
                ],
                y + 0.087,
                0.093,
                brass if i % 3 else gold,
            )
            tube(
                (a[0], y + 0.149, a[1]),
                (b[0], y + 0.149, b[1]),
                0.022,
                GLOW if joint == 2 else gold,
                n=5,
            )
            if i % 2 == 0:
                x, z = polar(0, rad)
                wheel(x, y + 0.147, z, thick * 0.81, 0.071, night, 7)
                wheel(x, y + 0.187, z, thick * 0.46, 0.025, iris, 7)
                if joint == 1:
                    fin(
                        [
                            polar(-0.21, rad + 0.086),
                            polar(0.21, rad + 0.086),
                            polar(0, rad + 0.34),
                        ],
                        y,
                        0.122,
                        brass,
                    )
    joint = 0
    for z, r1, r2, c in [
        (0.811, 0.21, 0.296, night),
        (0.982, 0.259, 0.359, brass),
        (1.185, 0.306, 0.415, night),
        (1.396, 0.425, 0.518, violet),
        (1.62, 0.409, 0.607, night),
        (1.877, 0.512, 0.766, brass),
        (2.102, 0.67, 0.809, night),
        (2.301, 0.742, 0.823, night),
    ]:
        tube((0, 0, z), (0, 0, z + 0.226), r1, c, r2, 8)
    shard(0, 0.74, -0.73, 0.4, 0, 0, gold)
    for i in range(5):
        z = 1.05 + 0.204 * i
        box(0, 0.287 + 0.057 * i, z, 0.419 + 0.096 * i, 0.159, 0.116, night, 0.032)
        box(0, 0.381 + 0.057 * i, z, 0.206, 0.028, 0.043, GLOW)
    # Sunken core in a frame of blade-shaped ribs.
    for s in [-1, 1]:
        for k in range(3):
            z = 2.423 - 0.241 * k
            fin(
                [
                    (s * x, h)
                    for x, h in [
                        (0.22, z - 0.188),
                        (0.731 - 0.046 * k, z + 0.148),
                        (0.976 - 0.089 * k, z + 0.172),
                        (0.775 - 0.056 * k, z - 0.116),
                        (0.269, z - 0.273),
                    ]
                ],
                0.397,
                0.337,
                ash if k == 0 else brass,
            )
        for k in range(3):
            x = 0.32 + 0.115 * k
            shard(
                s * x,
                1.682 + 0.074 * k,
                -1.276 + 0.183 * k,
                0.245,
                s * (0.074 + 0.152 * k),
                0.215 - 0.122 * k,
                brass if k % 2 == 0 else night,
            )
        tube((s * 0.449, 0, 2.37), (s * 1.107, 0.06, 2.287), 0.226, COAL, 0.144, 7)
    joint = 3
    for y, r, c in [
        (0.482, 0.514, night),
        (0.617, 0.45, brass),
        (0.674, 0.4, night),
        (0.742, 0.32, GLOW),
        (0.801, 0.29, violet),
        (0.867, 0.229, night),
        (0.921, 0.081, iris),
    ]:
        wheel(0, y, 1.968, r, 0.076, c, 16)
    for k in range(8):
        t = tau * k / 8
        x, z = 0.368 * cos(t), 1.968 + 0.368 * sin(t)
        wheel(x, 0.759, z, 0.047, 0.056, gold, 6)
    # Split ivory death mask and a four-pronged diadem.
    joint = 4
    box(0, 0.193, 2.864, 0.741, 0.643, 0.716, night, 0.147)
    for s in [-1, 1]:
        fin(
            [
                (s * x, z)
                for x, z in [
                    (0.016, 3.18),
                    (0.351, 3.253),
                    (0.463, 3.018),
                    (0.319, 2.874),
                    (0.045, 2.976),
                ]
            ],
            0.546,
            0.21,
            ash,
        )
        fin(
            [
                (s * x, z)
                for x, z in [
                    (0.066, 2.848),
                    (0.401, 2.927),
                    (0.324, 2.73),
                    (0.211, 2.493),
                    (0.102, 2.563),
                ]
            ],
            0.49,
            0.203,
            brass,
        )
        fin(
            [
                (s * x, z)
                for x, z in [
                    (0.049, 2.878),
                    (0.38, 2.978),
                    (0.213, 2.87),
                    (0.101, 2.843),
                ]
            ],
            0.608,
            0.052,
            iris,
        )
        shard(s * 0.309, 3.062, 0.825, 0.237, s * 0.316, 0.256, gold)
        shard(s * 0.412, 2.946, 0.569, 0.218, s * 0.437, 0.122, brass)
        shard(s * 0.471, 3.0, -0.653, 0.155, s * 0.08, 0.239, night)
    shard(0, 3.07, 0.861, 0.283, 0, 0.386, gold)
    wheel(0, 0.634, 3.065, 0.119, 0.119, night)
    wheel(0, 0.706, 3.066, 0.081, 0.028, GLOW)
    for i in [-1, 0, 1]:
        box(i * 0.067, 0.533, 2.643, 0.032, 0.068, 0.192, ash, tilt=i * 0.014)
    # Hinged pauldrons, upper arms, reaching forearms, grasping claws.
    for s in [-1, 1]:
        joint = 5 if s == 1 else 6
        tube(
            (s * 1.08, 0.048, 2.365), (s * 1.309, 0.031, 1.632), 0.185, STEEL, 0.141, 8
        )
        hinge(s * 1.33, 0.025, 1.62, 0.232)
        box(s * 1.087, 0.069, 2.43, 0.646, 0.783, 0.491, night, 0.097, tilt=s * 0.061)
        for i in range(3):
            x = 0.933 + i * 0.164
            shard(
                s * x,
                2.483,
                0.647 - i * 0.092,
                0.194,
                s * (0.164 + i * 0.054),
                0.176,
                gold if i == 1 else brass,
            )
            box(s * x, 0.461, 2.413, 0.122, 0.092, 0.263, brass, 0.026, tilt=-s * 0.037)
            wheel(s * x, 0.524, 2.439, 0.051, 0.06, iris, 6)
        joint += 2
        tube(
            (s * 1.31, 0.031, 1.624), (s * 1.461, 0.724, 1.291), 0.226, night, 0.278, 8
        )
        for k in range(4):
            a = V((s * 1.31, 0.031, 1.624))
            delta = V((s * 0.151, 0.693, -0.333))
            tube(
                a + delta * (0.221 * k),
                a + delta * (0.221 * k + 0.147),
                0.257 + 0.013 * k,
                brass if k % 2 == 0 else violet,
                0.285 + 0.013 * k,
                8,
            )
        box(s * 1.463, 0.82, 1.245, 0.572, 0.351, 0.417, night, 0.107)
        wheel(s * 1.463, 1.003, 1.265, 0.151, 0.054, iris)
        wheel(s * 1.463, 1.041, 1.265, 0.097, 0.028, WHITE)
        joint += 2
        for i in [-1.5, -0.5, 0.5, 1.5]:
            a = V((s * (1.46 + 0.137 * i), 0.891, 1.198 - 0.035 * abs(i)))
            b = a + V((s * 0.074 * i, 0.112, -0.278 + 0.073 * abs(i)))
            c = b + V((-s * 0.019 * i, 0.216, -0.139))
            tube(a, b, 0.088, brass, 0.069, 6)
            tube(b, c, 0.078, ash, 0.016, 6)
        tube(
            (s * 1.234, 0.828, 1.227), (s * 1.037, 1.046, 1.188), 0.094, brass, 0.08, 7
        )
        tube((s * 1.037, 1.046, 1.188), (s * 1.072, 1.198, 1.147), 0.08, ash, 0.019, 6)
    # Fractured stone orbits under its levitating body.
    for k in range(8):
        a = k * tau / 8
        joint = 11 + k
        x, y = cos(a) * 0.717, sin(a) * 0.717
        shard(x, 0.561, -0.241 - 0.178 * (k % 2), 0.168, x * 0.163, y, violet)
        box(x, y, 0.55, 0.103, 0.112, 0.081, GLOW)
    points[:] = [(x * 0.25, y * 0.25, z * 0.25) for x, y, z in points]
    finish()


def props():
    begin("Salvage vault")
    box(0, 0, 0.37, 1.67, 1.01, 0.72, COAL, 0.14)
    box(0, 0, 0.46, 1.72, 1.04, 0.41, SUN, 0.14)
    box(0, 0, 0.78, 1.78, 1.11, 0.28, INK, 0.14)
    box(0, 0, 0.86, 1.68, 1.12, 0.27, SUN, 0.135)
    for s in (-1, 1):
        box(s * 0.52, 0, 0.5, 0.19, 1.19, 1.05, STEEL, 0.043)
        box(s * 0.52, -0.606, 0.51, 0.075, 0.033, 0.58, INK)
        for j in range(3):
            box(s * (0.19 + j * 0.088), -0.54, 0.46, 0.056, 0.04, 0.21, INK, tilt=0.043)
    box(0, -0.585, 0.65, 0.4, 0.11, 0.43, INK)
    box(0, -0.65, 0.65, 0.26, 0.04, 0.16, GLOW)
    finish()
    begin("Launch pad")
    for z, r, c in [
        (0, 1.75, INK),
        (0.06, 1.64, STEEL),
        (0.12, 1.38, COAL),
        (0.14, 1.21, BLUE),
        (0.151, 0.9, GLOW),
    ]:
        tube((0, 0, z - 0.08), (0, 0, z), r, c, n=16)
    for i in range(8):
        a = tau * i / 8
        box(cos(a) * 1.46, sin(a) * 1.46, 0.12, 0.45, 0.45, 0.24, SUN, 0.056, turn=a)
    for sign in (-1, 1):
        box(sign * 0.29, 0, 0.163, 0.71, 0.164, 0.017, BLUE, turn=-sign * 0.56)
    finish()
    begin("Flux ring")
    arc(0, 0, 0, 1, 0.124, INK, 16)
    arc(0, 0, 0, 0.86, 0.054, GLOW, 16)
    for i in range(8):
        t = tau * i / 8
        tube(
            (0.926 * cos(t), 0, 0.926 * sin(t)),
            (1.22 * cos(t), 0, 1.22 * sin(t)),
            0.166,
            SUN,
            0.11,
            n=6,
        )
    finish()
    begin("Relay")
    for z, r, c in [
        (0, 2.0, INK),
        (0.15, 1.85, ALLOY),
        (0.3, 1.62, COAL),
        (0.45, 1.21, BLUE),
        (0.51, 1.05, GLOW),
    ]:
        tube((0, 0, z - 0.15), (0, 0, z), r, c, n=12)
    for i in range(6):
        x, y = cos(i * tau / 6), sin(i * tau / 6)
        tube((x * 1.53, y * 1.53, 0.2), (x * 1.89, y * 1.89, 2.8), 0.31, STEEL, 0.18)
        tube((x * 1.89, y * 1.89, 2.8), (x * 1.92, y * 1.92, 3.16), 0.185, SUN, 0.1)
        tube((x * 1.45, y * 1.45, 0.44), (x * 1.73, y * 1.73, 2.9), 0.104, GLOW, 0.06)
    finish()
    begin("Spire")
    # Irregular octagonal stratum edges share the rectangular collision footprint.
    for i, (z, h, s, c) in enumerate(
        [
            (0, 0.27, 1, "B45936"),
            (0.27, 0.29, 0.994, "D87845"),
            (0.56, 0.22, 0.98, "EB945A"),
            (0.78, 0.18, 1, "DB7745"),
            (0.96, 0.04, 1, "FFB56B"),
        ]
    ):
        box(0, 0, z + h * 0.5, s, s, h, c, 0.07 if i % 2 else 0.12)
    finish()
    begin("Depot wall")
    box(0, 0, 0.5, 1, 1, 1, STEEL, 0.018)
    for s in (-1, 1):
        for j in range(5):
            box((j - 2) * 0.197, s * 0.5, 0.475, 0.172, 0.026, 0.78, "84969C", 0.006)
            box(s * 0.5, (j - 2) * 0.197, 0.475, 0.026, 0.172, 0.78, "84969C", 0.006)
        for z in (0.08, 0.87, 0.96):
            box(0, s * 0.502, z, 1.02, 0.058, 0.026, INK)
            box(s * 0.502, 0, z, 0.058, 1.02, 0.026, INK)
        box(0, s * 0.51, 0.915, 1, 0.049, 0.057, "FF691E")
        box(s * 0.51, 0, 0.915, 0.049, 1, 0.057, "FF691E")
        for t in (-1, 1):
            box(s * 0.466, t * 0.466, 0.5, 0.087, 0.087, 1.023, COAL, 0.012)
    finish()
    begin("Freight")
    box(0, 0, 0.5, 1, 1, 1, "BD4F2A", 0.02)
    for s in (-1, 1):
        for i in range(9):
            box((i - 4) * 0.108, s * 0.5, 0.5, 0.057, 0.029, 0.88, "E2652F")
            box(s * 0.5, (i - 4) * 0.108, 0.5, 0.029, 0.057, 0.88, "E2652F")
        for t in (-1, 1):
            box(s * 0.46, t * 0.46, 0.5, 0.085, 0.085, 1.01, STEEL)
        for z in (0.031, 0.969):
            box(0, s * 0.5, z, 1, 0.036, 0.062, COAL)
            box(s * 0.5, 0, z, 0.036, 1, 0.062, COAL)
    finish()
    begin("Caldera column")
    box(0, 0, 0.51, 1, 1, 1.02, "424159", 0.1)
    for s in (-1, 1):
        box(0, s * 0.5, 0.65, 0.063, 0.02, 0.66, GLOW)
        box(s * 0.5, 0, 0.65, 0.02, 0.063, 0.66, GLOW)
    box(0, 0, 0.96, 1.036, 1.036, 0.057, "AB8556", 0.11)
    finish()


def wild():
    begin("Wind acacia")
    tube((0, 0, -0.35), (0.15, 0, 2.5), 0.27, "683D32", 0.12, 7)
    for i in range(6):
        a = tau * i / 6
        x, y, z = cos(a) * 1.35, sin(a) * 1.35, 2.5 + rng.random() * 0.8
        tube((0.12, 0, 1.43), (x, y, z), 0.131, "6E4331", 0.062, 5)
        for dx, dy, dz, r, c in [
            (0, 0, 0, 1.1, "32623A"),
            (0.08, 0, 0.29, 1.0, "559438"),
            (-0.17, 0.1, 0.51, 0.69, "91BB35"),
        ]:
            tube(
                (x + dx, y + dy, z + dz),
                (x + dx - 0.09, y + dy, z + dz + 0.36),
                r,
                c,
                r * 0.68,
                6,
            )
    tube((0, 0, 3.15), (0, 0, 3.88), 1.55, "78A934", 0.86, 7)
    finish()
    begin("Cleft aloe")
    for i in range(14):
        a = 2.4 * i
        w = 0.044 + rng.random() * 0.054
        v = V((cos(a), sin(a), 0))
        u = V((-v.y, v.x, 0))
        end = v * (0.46 - i * 0.02) + V((0, 0, 0.21 + i * 0.027))
        p = end * 0.51 + V((0, 0, 0.095))
        neck = end * 0.82 + V((0, 0, 0.074))
        color = rng.choice(["528848", "86AE37", "367648", "AACD5C"])
        solid(
            [
                (0, 0, -0.068),
                p - u * w,
                p + u * w,
                p + V((0, 0, 0.043)),
                neck - u * w * 0.61,
                neck + u * w * 0.61,
                neck + V((0, 0, 0.028)),
                end,
            ],
            [(0, 1, 3), (0, 3, 2), (1, 4, 6, 3), (3, 6, 5, 2), (4, 7, 6), (6, 7, 5)],
            ["1E513B", "355E37", color, "729641", "D6D964", "A1B82C"],
        )
    for i in range(3):
        v = V((cos(i * 2.4), sin(i * 2.4), 0))
        top = v * 0.087 + V((0, 0, 0.612 - i * 0.082))
        tube((0, 0, -0.045), top, 0.014, "628038", 0.008, 3)
        for j in range(4):
            h = top - V((0, 0, 0.136 - 0.034 * j))
            tube(
                h,
                h + v * (0.051 - 0.008 * j) + V((0, 0, 0.061)),
                0.041 - 0.004 * j,
                ("B23236", "F55B34", "F79425", "FFDC68")[j],
                0.011,
                n=4,
            )
    finish()
    begin("Talus")
    for i in range(4):
        x, y = rng.uniform(-0.6, 0.6), rng.uniform(-0.48, 0.48)
        r = rng.uniform(0.27, 0.53)
        tube(
            (x, y, -0.11),
            (x + 0.09, y, r * 0.72),
            r,
            rng.choice(["C57348", "EEA069", "AA543A", "F5BD7E"]),
            r * 0.67,
            5,
        )
    finish()
    begin("Hoodoo")
    ring = [
        (
            cos(i * tau / 9) * rng.uniform(0.82, 1),
            sin(i * tau / 9) * rng.uniform(0.83, 1),
        )
        for i in range(9)
    ]
    for i, (low, high, a, b, c) in enumerate(
        [
            (0, 0.36, 1, 0.79, "995046"),
            (0.36, 0.43, 0.8, 0.79, "D66F46"),
            (0.43, 0.77, 0.78, 0.54, "D47A4B"),
            (0.77, 0.92, 0.56, 0.52, "E39359"),
            (0.92, 1, 0.55, 0.49, "F4A864"),
        ]
    ):
        loft(
            [
                [(x * s + h * 0.22, y * s, h) for x, y in ring]
                for s, h in [(a, low), (b, high)]
            ],
            c,
        )
    finish()
    begin("Skyline arch")
    for k in range(11):
        t = tau * k / 22
        a = (cos(t), 0, sin(t))
        b = (cos(t + tau / 22), 0, sin(t + tau / 22))
        tube(
            a,
            b,
            0.138 + rng.random() * 0.064,
            rng.choice(["B75D3B", "CA6A40", "DF8051"]),
            n=7,
        )
    finish()
    begin("Lattice crane")
    for s in (-1, 1):
        for t in (-1, 1):
            tube((s, t, -1), (s, t, 21), 0.147, SUN, n=5)
        for i in range(10):
            a = 1 if i % 2 else -1
            tube((s, a, 2 * i), (s, -a, 2 * i + 2), 0.095, HONEY, n=4)
            tube((a, s, 2 * i), (-a, s, 2 * i + 2), 0.095, SUN, n=4)
    box(0, 0, 20, 4, 3.4, 1.4, COAL, 0.19)
    box(1.03, -0.56, 21.5, 2.5, 2.6, 2.2, SUN, 0.17)
    box(1.03, -0.6, 21.7, 2.59, 2.65, 1.16, BLUE, 0.17)
    box(0, 0, 23.0, 1.6, 1.6, 7.0, SUN)
    box(-6, 0, 20.17, 3, 2.3, 2.3, STEEL)
    for y in (-0.69, 0.69):
        for z in (22, 23.25):
            tube((-7, y, z), (18, y, z), 0.13, SUN, n=5)
        for i in range(20):
            tube(
                (-7 + 1.25 * i, y, 22 + (i % 2) * 1.25),
                (-5.75 + 1.25 * i, y, 23.25 - (i % 2) * 1.25),
                0.081,
                SUN,
                n=4,
            )
        for x in (-7, 16):
            tube((0, 0, 26.54), (x, y, 23.25), 0.057, INK, n=4)
        tube((14, y, 22), (14, 0, 13), 0.057, COAL, n=4)
    box(14, 0, 13, 1.4, 1.4, 0.74, SUN, 0.16)
    finish()
    begin("Coil stack")
    tube((0, 0, 0), (0, 0, 22), 2.3, "A34E38", 1.54, 12)
    for z in (14, 17, 20):
        tube((0, 0, z), (0, 0, z + 1), 2.43 - z * 0.037, WHITE, n=12)
    for z in (2, 11, 21.8):
        tube((0, 0, z), (0, 0, z + 0.42), 2.6 - z * 0.038, COAL, n=12)
    finish()
    begin("Outpost")
    box(0, 0, 0, 8, 6, 0.5, COAL)
    box(0, 0, 1.4, 7.4, 5.7, 2.7, WHITE, 0.15)
    box(0, 0, 1.6, 7.55, 5.77, 1.27, "236282", 0.16)
    for i in range(6):
        box(i * 1.35 - 3.375, -2.91, 1.6, 0.13, 0.17, 1.36, INK)
    box(0, 0, 2.62, 8, 6, 0.56, "EE541F", 0.19)
    box(0, 0, 3, 8.3, 6.4, 0.25, COAL)
    for i in range(3):
        x, y = 2 - i * 0.72, 1.6
        tube((x, y, 3), (x, y, 6 + i), 0.078, STEEL)
        wheel(x, y, 5.9 + i, 0.141, 0.24, EYE)
    finish()
    begin("Veil")
    solid([(-0.5, 0, 0), (0.5, 0, 0), (0.5, 0, 1), (-0.5, 0, 1)], [(0, 1, 2, 3)], GLOW)
    finish()
    begin("Rail")
    box(0, 0, 0, 1, 1, 1, WHITE)
    finish()


def equipment():
    # Abstract energy coils share the palm pose of the original hand rig.
    for kind, color in enumerate(["4ADFE9", "F15035", "B980FA"]):
        begin(["Arc comet", "Solar flare", "Void prism"][kind])
        if kind == 0:
            for s in (-1, 1):
                box(3.81 * s, 7, 1, 1.64, 28, 4.6, COAL, 0.45)
                box(3.88 * s, 7, 1.4, 1.67, 25, 2.6, color, 0.39)
                for i in range(6):
                    box(4.8 * s, i * 2 + 6, 1.5, 0.28, 1.0, 3.1, WHITE)
            arc(0, 18, 0, 5.1, 0.72, GLOW)
        elif kind == 1:
            for s in (-1, 1):
                wheel(s * 4.0, 7, 0, 3.36, 17, COAL)
                for i in range(4):
                    wheel(s * 4.0, 2 + i * 3.8, 0, 3.61, 1.7, color)
                wheel(s * 4.0, 16, 0, 3.4, 1.3, HONEY)
            box(0, 8, 4.0, 6, 15, 1.15, STEEL, 0.45)
        else:
            for i in range(5):
                arc(0, i * 3.7, 0, 5.32 - i * 0.15, 0.6, color if i % 2 else STEEL, 8)
            box(0, 6, 4.9, 2.8, 17, 2.0, INK, 0.48)
            box(0, 6, 5.95, 1.35, 13, 0.22, "DA99FF")
        finish()


def launch_sign():
    """Roadside springboard directions, drawn left to right as seen from the lane."""
    global joint
    begin("OVERSLOP switchboard")

    def face(outline, front, paint, back=None):
        area = sum(
            a * d - b * c for (a, b), (c, d) in zip(outline, outline[1:] + outline[:1])
        )
        if area > 0:
            outline = outline[::-1]
        if back is None:
            solid(
                [(front, y, z) for y, z in outline],
                [tuple(range(len(outline)))],
                paint,
            )
        else:
            loft([[(x, y, z) for y, z in outline] for x in [back, front]], paint)

    def rim(w, h, bevel, x, paint, back):
        face(
            [
                (w - bevel, h),
                (w, h - bevel),
                (w, bevel - h),
                (w - bevel, -h),
                (bevel - w, -h),
                (-w, bevel - h),
                (-w, h - bevel),
                (bevel - w, h),
            ],
            x,
            paint,
            back,
        )

    rim(3.25, 1.085, 0.15, -0.085, INK, 0.075)
    rim(3.19, 1.025, 0.13, -0.096, STEEL, -0.08)
    joint = 24  # district enamel
    rim(3.09, 0.925, 0.13, -0.128, "F49A35", -0.094)
    joint = 0
    for s in [-1, 1]:
        for t in [-1, 1]:
            bracket = [
                (2.69, 1.07),
                (3.07, 1.07),
                (3.235, 0.92),
                (3.235, 0.56),
                (3.05, 0.56),
                (2.96, 0.79),
                (2.69, 0.86),
            ]
            face([(s * y, t * z) for y, z in bracket], -0.166, ALLOY, -0.074)
            for x, r, paint in [(-0.18, 0.111, INK), (-0.205, 0.077, STEEL)]:
                tube(
                    (x, s * 3.042, t * 0.897),
                    (-0.16, s * 3.042, t * 0.897),
                    r,
                    paint,
                    n=6,
                )
    rim(1.529, 0.788, 0.09, -0.151, ALLOY, -0.126)
    rim(1.482, 0.742, 0.076, -0.167, "101B2D", -0.15)

    # Electrical segments A through G, in groups from units to hundreds.
    # The shader lights the ones needed for this specific crossing.
    for digit in range(3):
        y = 0.32 - 0.678 * digit
        for i, (u, v) in enumerate(
            [(0, 2), (1, 1), (1, -1), (0, -2), (-1, -1), (-1, 1), (0, 0)]
        ):
            joint = 1 + digit * 7 + i
            width = 0.209 if not u else 0.241
            segment = [
                (-width, 0),
                (0.069 - width, 0.074),
                (width - 0.069, 0.074),
                (width, 0),
                (width - 0.069, -0.074),
                (0.069 - width, -0.074),
            ]
            face(
                [
                    (y + 0.231 * u + (b if u else a), 0.268 * v + (a if u else b))
                    for a, b in segment
                ],
                -0.182,
                WHITE,
            )

    joint = 23
    for s in [-1, 1]:
        face(
            [
                (1.009 + s * a, b)
                for a, b in [
                    (0, -0.018),
                    (0.12, 0.189),
                    (0.12, -0.51),
                    (0.252, -0.51),
                    (0.252, 0.395),
                    (0.114, 0.395),
                    (0, 0.173),
                ]
            ],
            -0.182,
            WHITE,
        )
    # Raised launch chevrons above a sprung yellow deck.
    for z in [0.202, 0.676]:
        for x, h, paint in [(-0.172, -0.055, INK), (-0.203, 0, "C7FA38")]:
            face(
                [
                    (-2.255 + y, z + d + h)
                    for y, d in [
                        (-0.574, -0.428),
                        (0, 0.044),
                        (0.574, -0.428),
                        (0.432, -0.554),
                        (0, -0.206),
                        (-0.432, -0.554),
                    ]
                ],
                x,
                paint,
                x + 0.047,
            )
    box(-0.157, -2.255, -0.635, 0.06, 1.185, 0.245, INK)
    box(-0.191, -2.255, -0.617, 0.042, 1.091, 0.157, SUN)

    joint = 22  # turn the two arrows together, keeping type upright
    for center in (1.945, 2.525):
        for x, k, paint in [(-0.17, 1.104, INK), (-0.201, 1, WHITE)]:
            face(
                [
                    (center + y * k, z * k)
                    for y, z in [
                        (-0.361, 0.608),
                        (-0.039, 0.608),
                        (0.354, 0),
                        (-0.039, -0.608),
                        (-0.361, -0.608),
                        (0.02, 0),
                    ]
                ],
                x,
                paint,
                x + 0.046,
            )
    # Seen from the west lane, the positive Y axis reads right to left.
    points[:] = [(x, -y, z) for x, y, z in points]
    faces[:] = [tuple(reversed(face)) for face in faces]
    finish()


def landmarks():
    global joint
    begin("Spire cable bridge")
    for s in (-1, 1):
        for i in range(24):

            def cross(j, s=s):
                return (j - 12, s * 0.86, 1.3 + 1.65 * ((j / 12.0 - 1.0) ** 2 - 1))

            a, b = cross(i), cross(i + 1)
            tube(a, b, 0.042, INK, n=4)
            tube((a[0], a[1], a[2] - 1.29), (b[0], b[1], b[2] - 1.29), 0.075, COAL, n=4)
            if i % 2 == 0:
                tube(a, (a[0], a[1], a[2] - 1.26), 0.041, STEEL, n=4)
            if s > 0:
                box(
                    i - 11.5,
                    0,
                    (a[2] + b[2]) * 0.5 - 1.3,
                    0.96,
                    1.93,
                    0.112,
                    RUST if i % 3 else SUN,
                )
            elif i % 2:
                solid(
                    [a, b, (a[0] + 0.43, a[1] - 0.025, a[2] - 0.59)],
                    [(0, 1, 2)],
                    RED if i % 4 == 1 else HONEY,
                )
    finish()

    launch_sign()

    begin("Wind harvest tower")
    tube((0, 0, -0.21), (0, 0, 13), 0.49, WHITE, 0.22)
    for z in (1.0, 5.0, 11.4):
        tube((0, 0, z), (0, 0, z + 0.34), 0.53 - z * 0.021, "E25C26")
    box(0, 0, 13, 1.2, 2.34, 1.3, COAL, 0.22)
    wheel(0, -1.25, 13, 0.62, 0.52, SUN)
    joint = 3
    for i in range(3):
        a = i * tau / 3

        def tip(r, d, a=a):
            return (cos(a) * r - sin(a) * d, -1.43, 13 + sin(a) * r + cos(a) * d)

        solid(
            [
                tip(0.18, -0.11),
                tip(1.33, -0.63),
                tip(6.8, 0.12),
                tip(7.11, 0.41),
                tip(1.4, 0.32),
            ],
            [(0, 1, 2, 3, 4)],
            WHITE,
        )
        solid(
            [tip(5.1, -0.14), tip(5.4, -0.09), tip(5.4, 0.39), tip(5.1, 0.39)],
            [(0, 1, 2, 3)],
            RED,
        )
    joint = 0
    finish()

    begin("Liana")
    # Each stem starts inside the turf, sweeps across the lip and then
    # turns down. +Y is stretched to cover the bevel of each host cliff.
    ivy = random.Random(207)
    for k, length in enumerate([1.08, 1.83, 0.71, 1.27, 2.32, 1.45, 0.91]):
        x = k * 0.23
        bend = ivy.uniform(-0.12, 0.12)
        path = [
            V((x, 0.60, -0.068)),
            V((x + bend, ivy.uniform(0.30, 0.45), ivy.uniform(0.009, 0.043))),
            V((x + 0.4 * bend, 0.085, ivy.uniform(0.025, 0.081))),
            V((x, -0.024, -0.114)),
            V((x - bend, -0.046, -length * 0.53)),
            V((x + bend, -0.089, -length)),
        ]
        rings = []
        for i, pt in enumerate(path):
            axis = (path[min(5, i + 1)] - path[max(0, i - 1)]).normalized()
            side = axis.cross(V((1, 0, 0))).normalized()
            width = side.cross(axis)
            radius = [0.043, 0.035, 0.031, 0.023, 0.018, 0.008][i]
            rings.append(
                [
                    pt + radius * (width * cos(tau * j / 3) + side * sin(tau * j / 3))
                    for j in range(3)
                ]
            )
        loft(rings, "635038" if k % 3 else "473E32")

        # Break up the top of the mat with wind-swept blades of turf.
        for s in [-1, 1]:
            base = path[1] - V((0, 0, 0.05))
            height = ivy.uniform(0.13, 0.25)
            flank = base + V((0.093 * s, -0.04, height * 0.64))
            solid(
                [
                    base - V((0.08, 0, 0)),
                    base + V((0.08, 0, 0)),
                    flank,
                    base + V((0.21 * s, -0.145, height)),
                ],
                [(0, 1, 2), (2, 1, 3) if s < 0 else (2, 3, 0)],
                ivy.choice(["94B636", "B2C537", "6E9A2A"]),
            )

        # A pale fan at the rim and smaller, folded leaves at irregular
        # intervals down the exposed stem. Keep the tip of each root bare.
        for j in range(7):
            direction = (-1) ** (k + j)
            if j < 2:
                start = path[j + 1]
                tip = V((direction * 0.18, -0.25, 0.13 if j == 0 else -0.15))
                wing = V((0.14, 0.045 * direction, 0.049))
                ridge = V((0, -0.02, 0.067))
                color = ivy.choice(["D0D953", "92B83F", "ABCF45"])
            else:
                t = (j - 2 + ivy.random() * 0.46) * 0.36
                i = 3 + int(t)
                start = path[i].lerp(path[i + 1], t % 1)
                span = (1.2 - 0.13 * j) * ivy.uniform(0.81, 1.16)
                tip = V((direction * 0.21, -0.086, -0.35)) * span
                wing = V((0.155, 0, 0.064 * direction)) * span
                ridge = V((0, -0.063, 0)) * span
                color = ivy.choice(["497831", "86A92E", "5D8B29", "8EB63A"])
            middle = start + tip * 0.41
            solid(
                [start, middle + wing, start + tip, middle - wing, middle + ridge],
                [(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4)],
                color,
            )
    finish()

    begin("Oasis pump")
    wheel(0, 0, 0, 1.47, 0.9, COAL, 16)
    wheel(0, -0.49, 0, 1.27, 0.12, STEEL, 16)
    wheel(0, -0.58, 0, 1.16, 0.14, INK, 16)
    arc(0, -0.64, 0, 1.06, 0.082, GLOW)
    for i in range(8):
        t = tau * i / 8
        tube(
            (0, -0.66, 0),
            (0.91 * cos(t), -0.66, 0.91 * sin(t)),
            0.115,
            STEEL,
            0.041,
            n=5,
        )
    wheel(0, -0.76, 0, 0.43, 0.34, SUN)
    wheel(0, -0.99, 0, 0.21, 0.22, HONEY)
    for s in (-1, 1):
        tube((s * 1.03, 0, 0), (s * 2.41, 0, 0), 0.38, RUST)
        tube((s * 2.39, 0, 0.32), (s * 2.39, 0, -5.87), 0.38, STEEL)
        for i in range(4):
            tube(
                (s * 2.39, 0, -0.87 - i * 1.3),
                (s * 2.39, 0, -1.12 - i * 1.3),
                0.44,
                SUN,
            )
        box(s * 1.56, -0.22, 1.44, 0.66, 0.61, 0.24, COAL, 0.08)
        box(s * 1.56, -0.39, 1.44, 0.52, 0.41, 0.18, GLOW)
    finish()

    begin("Amber wall guides")
    for s in (-1, 1):
        x = s * 0.36
        for j in range(7):
            box(x + j * 0.0305 * s, -0.512, 0.78, 0.018, 0.013, 0.11, INK, tilt=0.017)
        for z in (0.1, 0.9):
            box(0, -0.505, z, 1, 0.015, 0.024, SUN)
    finish()

    begin("Field transponder")
    box(0, 0, 0.28, 0.49, 0.49, 0.45, INK, 0.069)
    for s in (-1, 1):
        for t in (-1, 1):
            tube(
                (s * 0.1, t * 0.1, 0.36),
                (s * 0.47, t * 0.46, 0),
                0.069,
                STEEL,
                0.042,
                5,
            )
            box(s * 0.46, t * 0.46, 0.038, 0.17, 0.16, 0.09, SUN)
    tube((0, 0, 0.42), (0, 0, 1.16), 0.157, BLUE, 0.083)
    for j in range(4):
        tube((0, 0, 0.57 + j * 0.14), (0, 0, 0.64 + j * 0.14), 0.196, GLOW, 0.184)
    tube((0, 0, 1.12), (0, 0, 1.33), 0.17, COAL, 0.08)
    finish()


def library():
    """Save a clean, editable contact sheet with mesh data in original units."""
    scene = bpy.data.scenes.new("OVERSLOP | Basin")
    scene.display.shading.color_type = "MATERIAL"
    groups = {}
    for index, (name, obj) in enumerate(objects):
        group = next(
            label
            for end, label in [
                (14, "01 • Encounters"),
                (32, "02 • Infrastructure"),
                (35, "03 • Gear"),
                (42, "04 • Landmarks"),
                (48, "05 • Flora"),
                (60, "06 • Basin"),
                (61, "01 • Encounters"),
                (len(objects), "07 • The Hollow"),
            ]
            if index < end
        )
        if group not in groups:
            groups[group] = bpy.data.collections.new(group)
            scene.collection.children.link(groups[group])
        sample = obj.copy()
        sample.name = f"{index:02d} | {name}"
        groups[group].objects.link(sample)
        corners = [V(p) for p in obj.bound_box]
        lo = V([min(p[i] for p in corners) for i in range(3)])
        hi = V([max(p[i] for p in corners) for i in range(3)])
        scale = 1.76 / max(hi - lo)
        sample.scale = (scale,) * 3
        center = (hi + lo) * 0.5
        center.z = lo.z
        sample.location = (
            V(((index % 10 - 4.5) * 2.35, (index // 10 - 2.5) * 2.8, 0))
            - center * scale
        )
    scene.view_layers[0].update()
    bpy.data.libraries.write(str(OUT / "Frontier.blend"), {scene}, compress=True)


if __name__ == "__main__":
    # Only replace the collection this script owns.
    for obj in list(bpy.context.scene.objects):
        if obj.get("overslop_kit") or obj.get("overdrive_kit"):
            bpy.data.objects.remove(obj, do_unlink=True)
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import actors

    cast = actors.bake()
    for k in range(14):
        body, source = cast[k]
        models.append(body)
        objects.append(source)
    props()
    wild()
    equipment()
    landmarks()
    runpy.run_path(str(Path(__file__).with_name("biome.py")))["biome"](
        begin, solid, loft, tube, box, finish
    )
    hollow_king()
    runpy.run_path(str(Path(__file__).with_name("arena.py")))["arena"](
        begin, solid, loft, tube, box, finish
    )
    (OUT / "frontier.bin").write_bytes(b"".join(models))
    library()
