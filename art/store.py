"""Overdrive shop miniatures. Run with Blender 5.2 in a clean background session.

The Blender library keeps the original polygonal enamel, inset lights, orbit
paths and effect geometry. Only the six orthographic prints ship to the GPU.
"""

import itertools
from math import cos, pi, sin, tau
from pathlib import Path
from runpy import run_path

import bpy
import numpy as np
from mathutils import Matrix
from mathutils import Vector as V

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets"
kit = run_path(str(ROOT / "art" / "frontier.py"))
begin, finish, box, fin, tube, loft = [kit[k] for k in ("begin", "finish", "box", "fin", "tube", "loft")]
INK, DARK, SLATE, EDGE, WHITE = "101128", "222842", "475372", "A2B4D4", "FFF9DE"
TEAL, CYAN, ICE = "126392", "22E2FF", "A2FFFF"
RED, EMBER, GOLD = "BB233B", "FF5A1D", "FFD23E"
PURPLE, LILAC, PINK = "6738AE", "B778FF", "FFACFF"
LIGHTS = {CYAN, ICE, EMBER, GOLD, LILAC, PINK, WHITE}


def path(points, r, color, taper=False):
    for i, (a, b) in enumerate(itertools.pairwise(points)):
        k = i / (len(points) - 1)
        tube(a, b, r * (1 - 0.85 * k) if taper else r, color, n=6)


def orbit(at, u, v, r, c, start=0, stop=1, steps=32, taper=False):
    pts = [V(at) + V(u) * cos(t) + V(v) * sin(t) for t in np.linspace(tau * start, tau * stop, steps + 1)]
    path(pts, r, c, taper)


def jewel(at, scale, color, n=12, rows=7):
    x, y, z = at
    a, b, h = scale
    loft(
        [
            [
                (x + a * cos(t) * cos(i * tau / n), y + b * cos(t) * sin(i * tau / n), z + h * sin(t))
                for i in range(n)
            ]
            for t in np.linspace(-1.54, 1.54, rows)
        ],
        color,
    )


def spark(at, r, color):
    x, y, z = at
    fin(
        [
            (
                x + r * cos(i * pi / 4) * (0.27 if i % 2 else 1),
                z + r * sin(i * pi / 4) * (0.27 if i % 2 else 1.35),
            )
            for i in range(8)
        ],
        y,
        0.045,
        color,
    )


def band(x, radius, w, paint, sides=12):
    tube((x - w / 2, 0, 0), (x + w / 2, 0, 0), radius, paint, n=sides)


def devices(k):
    dark, mid, light = [(TEAL, CYAN, ICE), (RED, EMBER, GOLD), (PURPLE, LILAC, PINK)][k]
    begin(["Arc Comet", "Solar Flare", "Void Prism"][k])
    # The sloped rear silhouette and broken chevron belong to all three.
    fin(
        [
            (-3.6, 0.41),
            (-3.2, 0.82),
            (-0.91, 0.82),
            (-0.46, 0.49),
            (-0.7, -0.75),
            (-1.55, -0.75),
            (-2.22, -2.07),
            (-3.08, -1.86),
            (-2.65, -0.6),
            (-3.61, -0.44),
        ],
        0,
        1.28,
        INK,
    )
    fin(
        [(-3.72, 0.32), (-3.19, 0.86), (-0.87, 0.84), (-0.54, 0.25), (-1.21, -0.33), (-3.66, -0.23)],
        0,
        1.39,
        dark,
    )
    for side in [-1, 1]:
        y = side * 0.71
        fin(
            [
                (-3.52, 0.26),
                (-3.13, 0.74),
                (-1.13, 0.72),
                (-0.93, 0.45),
                (-1.32, 0.18),
                (-2.24, 0.18),
                (-2.47, -0.13),
                (-3.43, -0.13),
            ],
            y,
            0.08,
            mid,
        )
        fin([(-3.04, -1.78), (-2.60, -0.41), (-1.92, -0.5), (-2.32, -1.91)], side * 0.56, 0.23, DARK)
        for i in range(4):
            box(-2.65 + 0.097 * i, side * 0.69, -1.54 + 0.247 * i, 0.59, 0.064, 0.1, SLATE, 0.025)
        for i in range(3):
            box(-2.84 + 0.21 * i, side * 0.77, 0.36, 0.113, 0.068, 0.54, INK, 0.018, 0.12)
        box(-1.78, y * 1.09, 0.53, 0.69, 0.07, 0.12, WHITE, 0.018)
        for x in [-3.28, -1.28]:
            tube((x, y, 0.19), (x, y * 1.17, 0.19), 0.082, INK, n=6)
        fin([(-2.04, -0.60), (-1.07, -0.61), (-0.85, -1.08), (-1.38, -1.26)], side * 0.23, 0.3, SLATE)
    box(-2.61, 0, -1.95, 1.07, 1.22, 0.24, mid, 0.12)
    box(-2.38, 0, 0.93, 1.96, 0.95, 0.19, SLATE, 0.12)
    box(-2.5, 0, 1.078, 1.35, 0.44, 0.135, light, 0.06)
    for x, r, w, c in [(-0.84, 0.96, 0.35, INK), (-0.62, 0.95, 0.12, EDGE), (-0.45, 0.9, 0.29, dark)]:
        band(x, r, w, c, 8)
    if k == 0:
        for side in [-1, 1]:
            y = side * 0.64
            fin(
                [
                    (-0.64, -0.56),
                    (-0.64, 0.65),
                    (2.51, 0.62),
                    (3.67, -0.13),
                    (3.14, -0.48),
                    (0.29, -0.73),
                ],
                y,
                0.71,
                DARK,
            )
            fin([(-0.65, 0.54), (2.45, 0.54), (3.02, 0.18), (-0.34, 0.13)], y * 1.49, 0.14, mid)
            box(1.1, y * 1.58, -0.09, 2.86, 0.12, 0.15, light)
            for i in range(5):
                box(0.02 + i * 0.38, y * 1.64, -0.47, 0.18, 0.13, 0.49, EDGE, 0.03, 0.09)
            box(1.42, y, 0.73, 2.77, 0.39, 0.26, mid, 0.07)
        orbit((2.75, 0, 0), (0, 1.22, 0), (0, 0, 1.22), 0.148, TEAL, steps=16)
        orbit((2.89, 0, 0), (0, 1.21, 0), (0, 0, 1.21), 0.081, ICE, steps=16)
        jewel((3.33, 0, 0), (0.51, 0.5, 0.5), CYAN)
        path(
            [
                (2.6, -0.4, 0.8),
                (3.41, -0.67, 0.38),
                (3.13, -0.72, 0.13),
                (4.43, -0.54, -0.15),
                (4.03, -0.47, 0.07),
                (4.77, -0.12, 0.14),
            ],
            0.091,
            ICE,
            True,
        )
        spark((3.6, -0.46, 0.09), 0.31, WHITE)
    if k == 1:
        band(1.12, 0.95, 3.19, INK)
        for i in range(4):
            x = -0.26 + 0.72 * i
            band(x, 1.1, 0.43, RED)
            band(x + 0.17, 1.13, 0.21, EMBER)
            band(x + 0.32, 1.0, 0.09, GOLD)
        for side in [-1, 1]:
            fin(
                [(-0.43, -0.25), (1.83, -0.2), (2.51, 0.28), (1.81, 0.37), (-0.6, 0.47)],
                side * 1.09,
                0.25,
                DARK,
            )
            box(0.74, side * 1.24, 0.125, 1.98, 0.12, 0.174, GOLD)
        for x, r, w, c in [
            (2.39, 1.23, 0.32, DARK),
            (2.6, 1.18, 0.2, GOLD),
            (2.77, 0.98, 0.21, RED),
            (2.91, 0.84, 0.23, INK),
            (3.03, 0.65, 0.13, EMBER),
            (3.1, 0.48, 0.1, WHITE),
        ]:
            band(x, r, w, c)
        for i in range(8):
            t = i * tau / 8
            tube(
                (2.38, 1.1 * cos(t), 1.1 * sin(t)), (3.15, 1.28 * cos(t), 1.28 * sin(t)), 0.21, RED, 0.085
            )
        for side in [-1, 1]:
            fin(
                [(3.11, -0.35), (4.61, 0.27), (3.93, 0.18), (4.32, 0.73), (3.14, 0.31)],
                side * 0.21,
                0.15,
                EMBER,
            )
        fin([(3.26, -0.21), (4.33, 0.2), (3.27, 0.24)], -0.34, 0.1, GOLD)
    if k == 2:
        band(1.0, 0.49, 3.0, DARK, 6)
        for i in range(4):
            x = -0.25 + i * 0.73
            r = 1.18 - 0.103 * i
            orbit((x, 0, 0), (0, r, 0), (0, 0, r), 0.204, SLATE if i % 2 else PURPLE, steps=8)
            orbit((x + 0.15, 0, 0), (0, r, 0), (0, 0, r), 0.086, PINK if i == 2 else LILAC, steps=8)
        for side in [-1, 1]:
            fin(
                [(-0.79, 0.9), (-0.32, 1.44), (1.69, 1.14), (2.81, 0.68), (0.55, 0.68)],
                side * 0.33,
                0.57,
                DARK,
            )
            fin([(-0.65, 1.03), (-0.29, 1.32), (1.75, 1.04), (1.97, 0.91)], side * 0.63, 0.09, LILAC)
        band(2.4, 0.88, 0.28, INK, 8)
        band(2.61, 0.78, 0.17, LILAC, 8)
        tube((2.67, 0, 0), (3.34, 0, 0), 0.2, PURPLE, 0.76, n=5)
        tube((3.34, 0, 0), (4.48, 0, 0), 0.76, LILAC, 0.02, n=5)
        for i in range(5):
            t = i * tau / 5
            tube(
                (2.38, 0.93 * cos(t), 0.93 * sin(t)),
                (3.79, 1.3 * cos(t), 1.3 * sin(t)),
                0.171,
                PINK,
                0.015,
                n=4,
            )
        spark((4.43, -0.15, 0.04), 0.23, WHITE)
    finish()


def gravity():
    begin("Gravity Bomb")
    jewel((0, 0, 0), (1.42, 1.42, 1.42), PURPLE, 16, 10)
    jewel((0.06, -0.17, 0.07), (1.37, 1.37, 1.37), LILAC, 16, 10)
    jewel((0.17, -0.39, 0.14), (1.29, 1.29, 1.29), INK, 16, 10)
    # A tilted accretion disk crossing the event horizon.
    for radius, z, width, color, start, stop in [
        (2.69, -0.12, 0.17, PURPLE, 0, 1),
        (2.73, 0, 0.128, LILAC, 0, 1),
        (2.45, 0.09, 0.073, WHITE, 0.39, 1.14),
        (2.15, 0.1, 0.088, PINK, 0.66, 1.33),
        (3.22, 0, 0.057, LILAC, 0.96, 1.63),
        (3.04, -0.13, 0.044, PINK, 0.56, 0.91),
        (3.64, -0.06, 0.038, PINK, 0.33, 0.57),
    ]:
        orbit(
            (0, 0, z),
            (radius, 0, 0.34 * radius),
            (0, radius, 0.06 * radius),
            width,
            color,
            start,
            stop,
            40,
            stop - start < 1,
        )
    orbit((0.42, -0.8, 0.27), (1.14, 0.5, 0), (-0.12, 0.24, 1.19), 0.054, PINK, 0.05, 0.48)
    spark((-0.64, -1.41, 1.01), 0.28, WHITE)
    for i, (x, y, z, r) in enumerate(
        [
            (-2.81, 0.02, 0.49, 0.23),
            (-2.45, -0.7, 0.94, 0.09),
            (2.56, -0.48, -0.43, 0.26),
            (2.03, -0.97, -0.78, 0.15),
            (-3.13, -0.43, -1.54, 0.13),
            (1.91, 0.25, 1.31, 0.14),
            (3.48, -0.36, 0.32, 0.1),
            (-1.84, -0.92, -1.17, 0.12),
        ]
    ):
        jewel((x, y, z), (r, r, r * 1.25), SLATE if i % 2 == 0 else LILAC, 5, 4)
        if i % 2 == 0:
            spark((x - r - 0.25, y, z + 0.24), r * 0.65, PINK)
    finish()


def fire():
    begin("Fire Bomb")
    # Broken solar shell, split to let the molten core show through.
    jewel((0, 0, -0.41), (1.25, 1.25, 1.25), RED)
    jewel((0.13, -0.24, -0.36), (1.13, 1.13, 1.13), EMBER)
    jewel((0.33, -0.59, -0.28), (0.87, 0.87, 0.91), GOLD)
    for i in range(8):
        a = tau * i / 8 + 0.12

        def shell(t, r, z, a=a):
            return (r * cos(a + t), r * sin(a + t), z)

        for lo, hi, r, s, c in [
            (-1.71, -1.08, 0.51, 1.23, DARK),
            (-1.13, -0.83, 1.18, 1.33, RED),
            (-0.86, -0.75, 1.33, 1.39, GOLD),
            (-0.73, -0.12, 1.34, 1.39, INK),
        ]:
            loft(
                [
                    [
                        shell(t, rad + off, z + (0.3 if z == hi and hi > -0.4 and t > 0 else 0))
                        for t, off in [(-0.29, -0.24), (-0.29, 0), (0.29, 0), (0.29, -0.24)]
                    ]
                    for rad, z in [(r, lo), (s, hi)]
                ],
                c,
            )

    # Curl a separate crest and several wind-swept tongues around the orb.
    def flame(x, y, z, w, h, lean, paint):
        shape = [
            (-0.46, 0),
            (-0.67, 0.45),
            (-0.34, 0.34),
            (-0.17, 0.69),
            (0.38, 1),
            (0.19, 0.65),
            (0.46, 0.38),
            (0.62, 0.61),
            (0.55, 0.21),
            (0.19, -0.13),
        ]
        fin([(x + u * w + v * lean, z + v * h) for u, v in shape], y, 0.22, paint)

    for x, y, z, w, h, lean in [
        (-0.36, 0.24, 0.13, 2.11, 2.53, 0.81),
        (1.02, 0.04, -0.23, 1.26, 2.13, 1.36),
        (-1.18, 0.14, -0.48, 1.31, 2.25, -0.4),
        (-2.27, 0.42, -0.85, 0.62, 1.48, -0.88),
    ]:
        for s, col, d in [(1, RED, 0), (0.87, EMBER, 0.19), (0.57, GOLD, 0.35)]:
            flame(x, y - d, z, w * s, h * s, lean * s, col)
    flame(0.44, -1.18, -0.31, 0.92, 1.63, 0.38, EMBER)
    flame(0.47, -1.37, -0.28, 0.61, 1.34, 0.29, GOLD)
    flame(0.51, -1.52, -0.29, 0.43, 0.79, 0.12, WHITE)
    for side in [-1, 1]:
        for i in range(7):
            x = side * (1.67 + 0.32 * i)
            z = 1.41 * sin(i * 2.64 + 0.8 * side) + 0.2
            fin(
                [(x - 0.13, z - 0.09), (x, z + 0.13), (x + 0.42 * side, z + 0.43), (x + 0.09, z - 0.15)],
                0.1,
                0.14,
                GOLD if i % 2 else EMBER,
            )
        spark((side * 2.38, -0.7, 0.17), 0.29, WHITE)
    finish()


def storm():
    begin("Storm Grenade")
    jewel((0, 0, 0), (1.31, 1.31, 1.31), TEAL)
    jewel((0.14, -0.21, 0.09), (1.21, 1.21, 1.21), CYAN)
    jewel((0.29, -0.77, 0.23), (0.88, 0.91, 0.89), ICE)
    for s in [-1, 1]:
        for z, r, h, c in [
            (0.59, 1.32, 0.23, DARK),
            (0.75, 1.27, 0.14, CYAN),
            (0.91, 1.22, 0.22, INK),
            (1.09, 0.98, 0.22, SLATE),
            (1.24, 0.75, 0.12, TEAL),
            (1.38, 0.45, 0.22, WHITE),
        ]:
            tube((0, 0, s * (z - h / 2)), (0, 0, s * (z + h / 2)), r, c, n=10)
        for i in range(5):
            a = i * tau / 5 - 0.37
            box(1.14 * cos(a), 1.14 * sin(a), s * 0.94, 0.54, 0.52, 0.57, SLATE, 0.12, turn=a)
            box(1.4 * cos(a), 1.4 * sin(a), s * 0.94, 0.08, 0.34, 0.14, CYAN, 0.024, turn=a)
        for z in [-0.5, 0.7]:
            pts = [
                (s * 0.7, -0.73, z),
                (s * 2.0, -0.54, z + 0.58),
                (s * 1.81, -0.43, z + 0.11),
                (s * 3.0, -0.48, z + 0.32),
                (s * 2.59, -0.39, z - 0.19),
                (s * 3.79, 0, z + 0.08),
            ]
            path(pts, 0.141, TEAL, True)
            path([(x, y - 0.077, k + 0.024) for x, y, k in pts], 0.09, ICE, True)
            path(
                [pts[3], (s * 3.33, -0.14, z + 0.59), (s * 3.11, 0, z + 0.61), (s * 3.61, 0.1, z + 0.92)],
                0.063,
                CYAN,
                True,
            )
        spark((s * 2.68, -0.47, -0.92), 0.25, WHITE)
    fin(
        [
            (0.92, 0.93),
            (-0.36, -0.03),
            (0.29, -0.04),
            (-0.29, -1.07),
            (1.35, 0.21),
            (0.63, 0.19),
            (1.36, 0.93),
        ],
        -1.76,
        0.2,
        TEAL,
    )
    fin(
        [
            (1.01, 0.86),
            (-0.13, 0.06),
            (0.5, 0.05),
            (0.02, -0.76),
            (1.19, 0.14),
            (0.46, 0.13),
            (1.14, 0.86),
        ],
        -1.9,
        0.12,
        WHITE,
    )
    finish()


def print_icon(mesh, gear):
    # Orthographic ink pass, done on the CPU so the bake also works headless.
    scale = 3
    w, h = 384 * scale, 192 * scale
    eye = V((0.48 if gear else 0.3, -1, 0.34 if gear else 0.24)).normalized()
    right = V((0, 0, 1)).cross(eye).normalized()
    view = Matrix([right, eye.cross(right), eye])
    view = Matrix.Rotation(0.23 if gear else 0.015, 3, "Z") @ view
    p = np.array([view @ v.co for v in mesh.vertices])
    p[:, 1] *= -1
    p -= (p.min(0) + p.max(0)) / 2
    p *= min(0.89 * w / np.ptp(p[:, 0]), 0.84 * h / np.ptp(p[:, 1]))
    p[:, :2] += [w / 2, h / 2]
    depth = np.full((h, w), -1e6)
    colors = np.zeros((h, w, 3), dtype=np.float32)
    light = V((-0.5, -0.55, 1)).normalized()
    for face in mesh.loop_triangles:
        a, b, c = p[list(face.vertices)]
        x0, y0 = np.floor(np.minimum(np.minimum(a, b), c)[:2]).astype(int)
        x1, y1 = np.ceil(np.maximum(np.maximum(a, b), c)[:2]).astype(int)
        u, v = b - a, c - a
        det = u[0] * v[1] - u[1] * v[0]
        if abs(det) < 0.0001:
            continue
        y, x = np.ogrid[y0:y1, x0:x1]
        x, y = x - a[0] + 0.5, y - a[1] + 0.5
        s, t = (x * v[1] - y * v[0]) / det, (y * u[0] - x * u[1]) / det
        z = a[2] + u[2] * s + v[2] * t
        zz = depth[y0:y1, x0:x1]
        mask = (s >= 0) & (t >= 0) & (s + t <= 1) & (z > zz)
        zz[mask] = z[mask]
        n = face.normal
        d = light.dot(n) * (1 if eye.dot(n) > 0 else -1)
        name = mesh.materials[face.material_index].name[5:11]
        rgb = np.array(list(bytes.fromhex(name)))
        gain = 1.12 if d > 0.72 else 1 if d > 0.17 else 0.67 if d > -0.39 else 0.46
        if name in LIGHTS:
            gain = max(0.84, gain)
        colors[y0:y1, x0:x1][mask] = np.clip(rgb * gain + (20 if d > 0.91 else 0), 0, 255)
    inside = depth > -1e5
    edge = np.zeros_like(inside)
    for axis in [0, 1]:
        for shift in [-scale, scale]:
            edge |= np.roll(depth, shift, axis) - depth > 5 * scale
    colors[edge & inside] *= 0.31

    def spread(mask, pixels):
        for _ in range(pixels):
            for axis in [0, 1]:
                mask = mask | np.roll(mask, 1, axis) | np.roll(mask, -1, axis)
        return mask

    line = spread(inside, 6)
    alpha = spread(line, 4)
    colors[line & ~inside] = [12, 11, 36]
    colors[alpha & ~line] = [255, 251, 212]

    # Average covered samples only so antialiasing preserves the bright contour.
    def down(a):
        return a.reshape(h // scale, scale, w // scale, scale, -1).mean((1, 3))

    opacity = down(alpha)
    return np.dstack((down(colors) / np.maximum(opacity, 1e-6), opacity * 255)).round().astype("uint8")


def library():
    scene = bpy.data.scenes.new("Overdrive • Black Market")
    scene.display.shading.color_type = "MATERIAL"
    tiles = []
    for row, title in enumerate(["Arsenal", "Powers"]):
        group = bpy.data.collections.new(title)
        scene.collection.children.link(group)
        for col, (name, obj) in enumerate(kit["objects"][3 * row : 3 * row + 3]):
            group.objects.link(obj)
            obj.location = ((col - 1) * 10, 0, 3 - 6 * row)
            tiles.append(print_icon(obj.data, row == 0))
    cam = bpy.data.cameras.new("Proof")
    cam.type = "ORTHO"
    cam.ortho_scale = 30
    scene.camera = bpy.data.objects.new(cam.name, cam)
    scene.collection.objects.link(scene.camera)
    scene.camera.location = (0, -40, 8)
    scene.camera.rotation_euler = (-scene.camera.location).to_track_quat("-Z", "Y").to_euler()
    scene.render.resolution_x, scene.render.resolution_y = 1800, 720
    for layer in scene.view_layers:
        layer.update()
    bpy.data.libraries.write(str(OUT / "Store.blend"), {scene}, compress=True)
    atlas = np.vstack([np.hstack(tiles[:3]), np.hstack(tiles[3:])])
    assert atlas.shape == (384, 1152, 4)
    (OUT / "store.rgba").write_bytes(atlas.tobytes())


if __name__ == "__main__":
    for k in range(3):
        devices(k)
    gravity()
    fire()
    storm()
    library()
