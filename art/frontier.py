"""Overdrive's field kit. Run in an empty Blender scene, including via Blender MCP.

Each model has one mesh with indexed enamel colours. The face attribute "joint"
separates running gear and rotors for animation on the GPU. +Y is forward.
"""

import random
import runpy
import struct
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
    if color not in palette:
        palette.append(color)
    for face in polys:
        faces.append(tuple(off + i for i in face))
        surfaces.append(palette.index(color))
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


def finish(height=None):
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
    assert not mesh.validate(), title
    obj = bpy.data.objects.new(title, mesh)
    objects.append((title, obj))
    obj["overdrive_kit"] = True
    bpy.context.collection.objects.link(obj)
    obj.location = (len(models) % 6 * 5, len(models) // 6 * 6, 0)
    mesh.calc_loop_triangles()
    # Vertex identifiers are local to each model. Face normals are recovered by the importer.
    data = bytearray(struct.pack("<II", len(mesh.vertices), len(mesh.loop_triangles)))
    for v in mesh.vertices:
        data.extend(struct.pack("<3f3bx", *v.co, *(round(q * 127) for q in v.normal)))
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


def lens(x, y, z, r):
    for dy, k, c in [
        (0, 1.23, INK),
        (0.035, 1, STEEL),
        (0.058, 0.84, EYE),
        (0.076, 0.57, "FFBC28"),
        (0.085, 0.31, "FFFED8"),
    ]:
        wheel(x, y + dy, z, r * k, 0.055, c, 12)


def robot(kind):
    global joint
    begin(
        [
            "Scout",
            "Seeker",
            "Trooper",
            "Enforcer",
            "Scrap Roller",
            "Crawler",
            "Hunter Stalker",
            "Aero Guardian",
            "Striker",
            "Barrage",
            "Disruptor",
            "Sentinel",
            "Goliath",
            "World Breaker",
        ][kind]
    )
    paint = [
        SUN,
        WHITE,
        "EB7132",
        SUN,
        SUN,
        "F99229",
        SUN,
        HONEY,
        SUN,
        RUST,
        BLUE,
        "A59265",
        SUN,
        SUN,
    ][kind]
    heavy = kind in (3, 12, 13)
    boss = kind >= 12
    if kind == 4:
        for sign in (-1, 1):
            a = sign * 0.23
            tube((0, 0, 0), (a, 0, 0), 0.43, INK, n=16)
            tube((a, 0, 0), (a * 1.26, 0, 0), 0.39, paint, n=12)
            tube((a * 1.26, 0, 0), (a * 1.32, 0, 0), 0.24, STEEL)
            tube((a * 1.32, 0, 0), (a * 1.35, 0, 0), 0.14, EYE)
        for i in range(14):
            t = tau * i / 14
            tube(
                (-0.19, 0.43 * cos(t), 0.43 * sin(t)),
                (0.19, 0.43 * cos(t), 0.43 * sin(t)),
                0.055,
                COAL,
                n=5,
            )
        lens(0, 0.44, 0, 0.115)
    elif kind in (0, 1, 7):
        box(0, 0, 0, 0.66, 0.88, 0.43, INK, 0.15)
        box(0, 0, 0.15, 0.72, 0.8, 0.24, paint, 0.16)
        box(0, 0, 0.28, 0.11, 0.72, 0.06, WHITE)
        lens(0, 0.44, 0, 0.17)
        for s in (-1, 1):
            if kind == 0:
                for t in (-1, 1):
                    x, y = s * 0.67, t * 0.56
                    tube((0, 0, 0), (x, y, 0.08), 0.08, STEEL)
                    arc(x, y, 0.13, 0.36, 0.061, COAL, 10, True)
                    joint = 3
                    box(x, y, 0.13, 0.66, 0.068, 0.036, ALLOY)
                    box(x, y, 0.13, 0.068, 0.66, 0.036, ALLOY)
                    joint = 0
                    tube((x, y, 0.06), (x, y, 0.2), 0.081, SUN)
            else:
                box(s * 0.51, 0, 0.02, 0.6, 0.4, 0.15, STEEL)
                tube((s * 0.78, -0.65, 0), (s * 0.78, 0.5, 0), 0.245, INK)
                tube((s * 0.78, -0.36, 0), (s * 0.78, 0.45, 0), 0.255, paint, 0.19)
                wheel(s * 0.78, 0.5, 0, 0.136, 0.08, EYE)
                if kind == 7:
                    box(
                        s * 0.6,
                        0.48,
                        -0.04,
                        0.63,
                        0.22,
                        1.14,
                        COAL,
                        0.07,
                        tilt=s * 0.09,
                    )
                    box(s * 0.6, 0.6, -0.04, 0.54, 0.05, 1.0, BLUE, 0.02, tilt=s * 0.09)
                    box(s * 0.6, 0.64, -0.04, 0.09, 0.04, 0.86, GLOW, tilt=s * 0.09)
                else:
                    box(s * 0.97, -0.39, 0.25, 0.08, 0.46, 0.5, SUN, tilt=s * 0.13)
                    box(s * 0.48, 0, -0.29, 0.26, 0.57, 0.37, COAL, 0.05)
                    lens(s * 0.48, 0.3, -0.3, 0.08)
    elif kind in (5, 6, 9, 10, 11):
        box(0, 0, 0.5, 0.79, 1.16, 0.37, COAL, 0.18)
        box(0, -0.1, 0.71, 0.76, 0.96, 0.23, paint, 0.17)
        box(0, -0.15, 0.84, 0.2, 0.83, 0.05, INK)
        lens(0, 0.58, 0.54, 0.16)
        for s in (-1, 1):
            if kind == 9:
                box(s * 0.58, 0, 0.26, 0.45, 1.53, 0.5, INK, 0.1)
                for i in range(4):
                    tube(
                        (s * 0.7, 0.49 - i * 0.33, 0.24),
                        (s * 0.832, 0.49 - i * 0.33, 0.24),
                        0.15,
                        STEEL,
                    )
                box(s * 0.58, 0, 0.54, 0.46, 1.44, 0.14, SUN)
            else:
                for t in (-1, 1):
                    joint = 1 if s * t > 0 else 2
                    high = 1.28 if kind in (10, 11) else 0.74
                    knee = (s * 0.74, t * 0.61, high)
                    foot = (s * 0.93, t * 0.82, 0)
                    tube((0, t * 0.31, 0.48), knee, 0.116, STEEL)
                    tube(knee, foot, 0.124, COAL, 0.039)
                    tube(knee, (s * 0.82, t * 0.69, high * 0.5), 0.15, paint, 0.09)
                    box(*knee, 0.23, 0.26, 0.2, INK, 0.04)
                    box(*foot, 0.15, 0.28, 0.08, ALLOY)
                    joint = 0
            if kind in (6, 9, 11):
                tube((s * 0.23, -0.4, 0.92), (s * 0.23, 1.21, 0.92), 0.115, COAL)
                wheel(s * 0.23, 1.18, 0.92, 0.15, 0.31, STEEL)
                wheel(s * 0.23, 1.35, 0.92, 0.08, 0.04, EYE)
        if kind == 10:
            arc(0, -0.12, 1.0, 0.36, 0.065, GLOW)
        if kind == 6:
            tube((0, -0.5, 0.57), (0, -1.3, 0.91), 0.085, COAL, 0.043)
    else:
        wide = 1.3 if heavy else 0.86
        box(0, 0, 0.95, 0.46 * wide, 0.42, 0.32, INK, 0.08)
        for i in range(3):
            box(0, 0, 1.02 + i * 0.09, 0.55 * wide, 0.46, 0.055, STEEL, 0.08)
        box(0, 0, 1.39, 0.78 * wide, 0.57, 0.43, COAL, 0.12)
        box(0, -0.21, 1.56, 0.76 * wide, 0.29, 0.46, INK, 0.08)
        box(0, 0.05, 1.78, 0.42, 0.48, 0.4, STEEL, 0.09)
        box(0, 0.05, 1.88, 0.47, 0.52, 0.22, paint, 0.09)
        box(0, 0.297, 1.77, 0.37, 0.09, 0.19, INK, 0.03)
        lens(0, 0.34, 1.77, 0.095)
        lens(0, 0.305, 1.39, 0.155 if heavy else 0.094)
        for s in (-1, 1):
            x = 0.237 * s * wide
            box(x, 0.245, 1.48, 0.305 * wide, 0.17, 0.225, paint, 0.05, tilt=-s * 0.045)
            for i in range(3):
                box(
                    x + s * (i - 1) * 0.06,
                    0.335,
                    1.49,
                    0.033,
                    0.018,
                    0.14,
                    INK,
                    tilt=-0.029,
                )
            joint = 1 if s > 0 else 2
            knee = (x * 1.24, 0.079, 0.51)
            tube((x * 0.78, 0, 0.97), knee, 0.145, STEEL, 0.12)
            tube(knee, (x * 1.42, -0.05, 0.16), 0.138, INK, 0.111)
            box(x * 1.33, -0.04, 0.3, 0.247, 0.27, 0.26, STEEL, 0.045)
            box(x * 1.25, 0.135, 0.5, 0.263, 0.23, 0.239, paint, 0.046)
            box(x * 1.42, 0.082, 0.101, 0.31, 0.54, 0.206, COAL, 0.055)
            box(x * 1.42, 0.218, 0.123, 0.317, 0.267, 0.13, ALLOY, 0.038)
            joint = 2 if s > 0 else 1
            a = s * wide * 0.54
            tube((a, 0, 1.52), (a * 1.24, -0.035, 1.04), 0.115, STEEL)
            box(a, 0, 1.56, 0.37 * wide, 0.55, 0.37, paint, 0.074, tilt=-s * 0.056)
            box(a, 0.273, 1.55, 0.28, 0.04, 0.21, INK)
            for i in range(3):
                box(
                    a + 0.082 * (i - 1),
                    0.303,
                    1.55,
                    0.046,
                    0.026,
                    0.18,
                    HONEY,
                    tilt=-0.04,
                )
            wheel(a * 1.24, 0.015, 1.06, 0.161, 0.35, INK)
            tube((a * 1.24, 0, 1.07), (a * 1.21, 0.52, 0.91), 0.179, COAL, 0.149)
            wheel(a * 1.21, 0.4, 0.96, 0.18, 0.22, paint)
            wheel(a * 1.21, 0.53, 0.91, 0.149, 0.11, STEEL)
            if kind == 13:
                for i in range(6):
                    wheel(
                        a * 1.21,
                        0.62 + i * 0.092,
                        0.91,
                        0.208 - 0.031 * i,
                        0.122,
                        ALLOY if i % 2 else RUST,
                    )
            else:
                wheel(a * 1.21, 0.61, 0.91, 0.105, 0.087, INK)
                wheel(a * 1.21, 0.658, 0.91, 0.057, 0.014, EYE)
            joint = 0
            if boss:
                box(s * 0.42, -0.38, 1.7, 0.28, 0.3, 0.61, STEEL, 0.046)
                for i in range(3):
                    tube(
                        (s * (0.38 + i * 0.095), -0.41, 1.67),
                        (s * (0.42 + i * 0.11), -0.44, 2.08 - i * 0.041),
                        0.054,
                        COAL,
                    )
                for i in range(4):
                    wheel(
                        s * (0.578 + i % 2 * 0.12),
                        0.281,
                        1.46 + i // 2 * 0.13,
                        0.043,
                        0.08,
                        EYE,
                    )
            if kind == 8:
                box(s * 0.43, -0.35, 1.62, 0.13, 0.27, 0.87, SUN, tilt=s * 0.17)
            if kind == 13:
                box(s * 0.77, -0.35, 1.8, 0.4, 0.69, 0.39, INK, 0.054)
                for i in range(4):
                    wheel(
                        s * (0.69 + i % 2 * 0.15),
                        0.014,
                        1.71 + i // 2 * 0.16,
                        0.062,
                        0.13,
                        EYE,
                    )
                    box(
                        s * (0.51 + i * 0.12),
                        -0.28,
                        0.31,
                        0.114,
                        0.4,
                        0.56,
                        STEEL,
                        0.03,
                        tilt=-s * 0.18,
                    )
    finish(1)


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
    begin("Aloe")
    for i in range(14):
        a = 2.4 * i
        w = 0.056 + rng.random() * 0.063
        v = V((cos(a), sin(a), 0))
        u = V((-v.y, v.x, 0))
        end = v * (0.46 - i * 0.02) + V((0, 0, 0.21 + i * 0.027))
        p = end * 0.55 + V((0, 0, 0.084))
        solid(
            [(0, 0, 0), p - u * w, p + u * w, p + V((0, 0, 0.036)), end],
            [(0, 1, 3), (0, 3, 2), (1, 4, 3), (3, 4, 2)],
            rng.choice(["59953D", "93BE38", "3B813F", "B9D347"]),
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

    begin("Overdrive switchboard")
    # West-facing wall, oriented toward the starting lane.
    box(0, 0, 0, 0.15, 6.5, 2.17, INK, 0.02)
    box(-0.083, 0, 0, 0.04, 6.31, 1.98, "E56929")
    box(-0.112, 0.05, 0.05, 0.04, 6.15, 1.65, "EB812D")
    for j in (-1, 0, 1):
        y = 1.03 + j * 1.16
        for s in (-1, 1):
            for shift, paint in [(0, COAL), (0.026, HONEY)]:
                solid(
                    [
                        (-0.139 - shift, y - 0.46, 0.72 * s),
                        (-0.139 - shift, y + 0.14, 0.72 * s),
                        (-0.139 - shift, y + 0.68, 0),
                        (-0.139 - shift, y + 0.08, 0),
                    ],
                    [(0, 1, 2, 3)],
                    paint,
                )
    box(-0.14, -1.77, 0, 0.035, 2.48, 1.95, INK)
    for y in (-2.64, -1.96):
        box(-0.18, y, 0, 0.041, 0.235, 1.44, WHITE)
    for z in (-0.63, 0.63):
        box(-0.18, -2.3, z, 0.041, 0.91, 0.21, WHITE)
    box(-0.18, -1.2, 0.63, 0.041, 0.91, 0.21, WHITE)
    tube((-0.18, -0.89, 0.64), (-0.18, -1.46, -0.729), 0.124, WHITE, n=5)
    for y in (-3.08, 3.08):
        for z in (-0.91, 0.91):
            tube((-0.2, y, z), (0, y, z), 0.055, STEEL, n=6)
    # Seen from the west lane, the positive Y axis reads right to left.
    points[:] = [(x, -y, z) for x, y, z in points]
    faces[:] = [tuple(reversed(face)) for face in faces]
    finish()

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
    for k in range(7):
        x = k * 0.23
        length = rng.uniform(0.84, 2.62)
        tube((x, 0, 0.065), (x, -0.058, -length), 0.032, "3A712B", 0.013, 5)
        for j in range(9):
            h = j * length * 0.113
            extent = (1.0 - j * 0.085) * rng.uniform(0.3, 0.6)
            dx = (-1) ** j * extent * 0.61
            solid(
                [
                    (x, 0, -h),
                    (x + dx, -0.13, -h - 0.16),
                    (x + dx * 0.8, -0.095, -h - extent),
                    (x, -0.047, -h - 0.36),
                ],
                [(0, 1, 2), (0, 2, 3)],
                rng.choice(["47752C", "839F2A", "577E20", "97B52A"]),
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
    scene = bpy.data.scenes.new("Overdrive | Basin")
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
        if obj.get("overdrive_kit"):
            bpy.data.objects.remove(obj, do_unlink=True)
    for k in range(14):
        robot(k)
    props()
    wild()
    equipment()
    landmarks()
    runpy.run_path(str(Path(__file__).with_name("biome.py")))["biome"](
        begin, solid, loft, tube, box, finish
    )
    (OUT / "frontier.bin").write_bytes(b"".join(models))
    library()
