"""Build the Aftershock product set in Blender 5. Run from the repository root.

The displays are emissive geometry. The camera can move through the glass
without a composite or a cut to an imitation of the mobile controls.
"""

from math import cos, pi, radians, sin
from pathlib import Path
from random import Random

import bpy
from mathutils import Euler, Quaternion, Vector

BASE = Path.cwd() / "target/relay"
random = Random(183)
bpy.ops.wm.read_homefile(use_empty=True, use_factory_startup=True)
scene = bpy.context.scene
scene.name = "Aftershock"
scene.render.engine = "CYCLES"
scene.render.resolution_x = 1920
scene.render.resolution_y = 1080
scene.render.resolution_percentage = 100
scene.render.fps = 60
scene.render.image_settings.file_format = "PNG"
scene.render.image_settings.color_mode = "RGB"
scene.render.image_settings.compression = 12
scene.render.use_persistent_data = True
scene.cycles.samples = 16
scene.cycles.use_denoising = True
scene.cycles.max_bounces = 3
scene.cycles.diffuse_bounces = 1
scene.cycles.glossy_bounces = 2
scene.cycles.sample_clamp_indirect = 3
scene.cycles.use_adaptive_sampling = True
scene.cycles.adaptive_threshold = 0.06
scene.cycles.adaptive_min_samples = 3
scene.view_settings.view_transform = "Standard"
scene.frame_end = 1890
scene.world = bpy.data.worlds.new("Low blue")
scene.world.color = (0.028, 0.034, 0.066)
scene.render.filepath = str(BASE / "shoot") + "/"


def collection(name):
    global lot
    lot = bpy.data.collections.new(name)
    scene.collection.children.link(lot)


def node(name, data=None, parent=None, loc=(0, 0, 0)):
    o = bpy.data.objects.new(name, data)
    lot.objects.link(o)
    o.parent = parent
    o.location = loc
    if not data:
        o.empty_display_type = "PLAIN_AXES"
        o.empty_display_size = 0.3
    return o


def finish(name, color, metal=0.0, rough=0.3, emission=0.0, coat=0.0):
    mat = bpy.data.materials.new(name)
    mat.diffuse_color = (*color, 1.0)
    if bpy.app.version < (5, 0, 0):
        mat.use_nodes = True
    p = mat.node_tree.nodes.get("Principled BSDF")
    for field, value in [
        ("Base Color", (*color, 1)),
        ("Metallic", metal),
        ("Roughness", rough),
        ("Coat Weight", coat),
        ("Emission Color", (*color, 1)),
        ("Emission Strength", emission),
    ]:
        p.inputs[field].default_value = value
    if emission:
        mat.cycles.emission_sampling = "NONE"
    return mat


def display(name):
    mat = finish(name + " • OLED", (0.001, 0.001, 0.002), 0.18, 0.13)
    n = mat.node_tree.nodes
    p = n.get("Principled BSDF")
    p.inputs["Specular IOR Level"].default_value = 0.062
    p.inputs["Emission Strength"].default_value = 1
    tex = n.new("ShaderNodeTexImage")
    tex.name = "Capture"
    tex.location = (-560, -240)
    tex.image = bpy.data.images.load(str(BASE / "plates" / name / "0001.png"))
    tex.image.source = "SEQUENCE"
    tex.image_user.frame_duration = 1890
    tex.image_user.frame_start = 1
    tex.image_user.use_auto_refresh = True
    tex.extension = "EXTEND"
    mat.node_tree.links.new(tex.outputs[0], p.inputs["Emission Color"])
    mat.cycles.emission_sampling = "NONE"
    return mat


black = finish("Graphite", (0.012, 0.014, 0.023), 0.73, 0.29)
rubber = finish("Foam", (0.003, 0.004, 0.009), 0.03, 0.5)
ink = finish("Black ceramic", (0.0028, 0.0034, 0.005), 0.29, 0.19, coat=0.41)
pearl = finish("Brushed titanium", (0.58, 0.565, 0.555), 0.93, 0.22)
alum = finish("Smoke grey", (0.148, 0.167, 0.217), 0.91, 0.235)
copper = finish("Amber alloy", (0.73, 0.214, 0.026), 0.91, 0.255)
gold = finish("Champagne", (0.81, 0.555, 0.189), 0.82, 0.245)
deep = finish("Indigo", (0.021, 0.023, 0.079), 0.62, 0.35)
blue = finish("Cobalt", (0.019, 0.172, 0.42), 0.78, 0.27)
keys = finish("PBT", (0.061, 0.069, 0.105), 0.04, 0.34)
white = finish("Ivory", (0.74, 0.695, 0.56), 0.11, 0.3)
lens = finish("Optical coating", (0.003, 0.023, 0.057), 0.53, 0.12, coat=0.81)
amber = finish("Sun", (1.0, 0.296, 0.032), 0.15, 0.31, 2.75)
tungsten = finish("Straw", (1.0, 0.627, 0.163), 0.12, 0.27, 3.7)
lilac = finish("Ultraviolet", (0.43, 0.083, 1.0), 0.12, 0.29, 2.4)
cyan = finish("Ion", (0.008, 0.61, 1.0), 0.14, 0.31, 2.7)
plum = finish("Magenta", (0.84, 0.04, 0.247), 0.12, 0.32, 2.1)
dull = finish("Heat trace", (0.35, 0.036, 0.024), 0.42, 0.4, 0.44)


def mesh(name, parent, loc, verts, faces, mat, bevel=0):
    data = bpy.data.meshes.new(name)
    data.from_pydata(verts, [], faces)
    data.materials.append(mat)
    data.update()
    o = node(name, data, parent, loc)
    if bevel > 0:
        b = o.modifiers.new("Catchlight", "BEVEL")
        b.width = bevel
        b.segments = 3
        b.harden_normals = True
        o.modifiers.new("Normals", "WEIGHTED_NORMAL")
    return o


def outline(w, h, r, n=10):
    if r <= 0:
        return [(-w / 2, -h / 2), (w / 2, -h / 2), (w / 2, h / 2), (-w / 2, h / 2)]
    r = min(r, h * 0.49995, w * 0.49995)
    points = []
    for q, (x, z) in enumerate(((1, 1), (-1, 1), (-1, -1), (1, -1))):
        for i in range(n + 1):
            a = (q + i / n) * pi / 2
            points.append((x * (w / 2 - r) + r * cos(a), z * (h / 2 - r) + r * sin(a)))
    return points


def plate(name, parent, loc, shape, d, mat, b=0):
    n = len(shape)
    verts = [(x, y, z) for y in (-d / 2, d / 2) for x, z in shape]
    faces = [list(range(n)), list(reversed(range(n, 2 * n)))]
    faces += [(i, n + i, n + (i + 1) % n, (i + 1) % n) for i in range(n)]
    return mesh(name, parent, loc, verts, faces, mat, b)


def box(name, parent, loc, size, mat, b=0, radius=0):
    w, d, h = size
    return plate(name, parent, loc, outline(w, h, radius), d, mat, b)


def screen(name, parent, w, h, r):
    verts = [(0, 0, 0)] + [(x, 0, z) for x, z in outline(w, h, r, 18)]
    n = len(verts) - 1
    faces = [(0, i + 1, (i + 1) % n + 1) for i in range(n)]
    o = mesh(name + " • glass", parent, (0, 0, 0), verts, faces, display(name))
    uv = o.data.uv_layers.new()
    for tri in o.data.polygons:
        for i in tri.loop_indices:
            x, _, z = verts[o.data.loops[i].vertex_index]
            uv.data[i].uv = (0.5 + x / w, 0.5 + z / h)
    return o


def screw(parent, loc, radius, mat):
    return plate(
        "Turned",
        parent,
        loc,
        [(radius * cos(i * pi / 20), radius * sin(i * pi / 20)) for i in range(40)],
        radius * 0.35,
        mat,
        radius * 0.038,
    )


def phone(name, w, aspect, mat, pad=False, capsule=False):
    h = w / aspect
    bezel = 0.231 if pad else 0.099
    r = 0.22 if pad else (0.371 if capsule else 0.262)
    depth = 0.225 if pad else 0.276
    W, H = w + bezel * 2, h + bezel * 2
    root = node(name.upper())
    # Slightly proud glass, polished chamfers and a matte mid-frame.
    for title, inset, front, back, color, bevel in [
        ("Unibody", 0.023, 0.023, depth, mat, 0.037),
        ("Mirror chamfer", 0.016, 0.021, 0.054, pearl, 0.009),
        ("Seal", 0.046, 0.013, 0.03, rubber, 0.006),
        ("Cover glass", 0.056, 0.004, 0.027, ink, 0.009),
        ("Back ceramic", 0.081, depth - 0.02, depth + 0.007, deep, 0.01),
    ]:
        box(
            title,
            root,
            (0, (front + back) / 2, 0),
            (W - inset, back - front, H - inset),
            color,
            bevel,
            r + bezel - inset / 2,
        )
    screen(name, root, w, h, r)
    if pad:
        lens_x, lens_z = 0.0, h / 2 + 0.112
    else:
        lens_x, lens_z = -w / 2 + 0.145, -0.246 if capsule else 0.0
        if capsule:
            box("Sensor island", root, (lens_x, -0.006, 0), (0.19, 0.012, 0.749), ink, 0, 0.094)
        else:
            screw(root, (lens_x, -0.002, 0), 0.079, ink)
    screw(root, (lens_x, -0.014, lens_z), 0.055, black)
    screw(root, (lens_x, -0.022, lens_z), 0.037, lens)
    screw(root, (lens_x + 0.012, -0.029, lens_z + 0.009), 0.008, alum)
    for side in (-1, 1):
        for x in (-0.337, 0.33):
            box(
                "Antenna break",
                root,
                (x * w, depth * 0.56, side * (H / 2 - 0.01)),
                (0.037, depth * 0.69, 0.028),
                rubber,
                0.006,
            )
    for x, direction, length in [
        (-0.26, -1, 0.59),
        (-0.29, 1, 0.277),
        (-0.211, 1, 0.277),
        (-0.385, 1, 0.14),
    ]:
        box(
            "Side button",
            root,
            (x * w, depth * 0.55, direction * H / 2),
            (length, depth * 0.43, 0.048),
            mat,
            0.019,
        )
    box("Port", root, (W / 2 - 0.01, depth * 0.57, 0), (0.027, 0.101, 0.366), rubber, 0.012)
    for j in range(2, 8):
        for sign in (-1, 1):
            box(
                "Speaker",
                root,
                (W / 2 - 0.007, depth * 0.57, sign * (0.29 + j * 0.095)),
                (0.017, 0.062, 0.054),
                rubber,
                0.008,
            )
    for j in range(3 if capsule else 2):
        x = -W / 2 + 0.52 + (0.46 if j == 1 and capsule else 0)
        z = H / 2 - 0.51 - j * 0.395
        screw(root, (x, depth + 0.039, z), 0.219, mat)
        screw(root, (x, depth + 0.059, z), 0.184, ink)
        screw(root, (x, depth + 0.081, z), 0.109, lens)
    return root


collection("01 • The relay")
apple = phone("apple", 5.6, 1560 / 720, pearl, capsule=True)
droid = phone("droid", 6.92, 1600 / 720, copper)
pad = phone("pad", 5.12, 1296 / 900, alum, pad=True)

collection("02 • Workstation")
desk = node("MONITOR")
screen("monitor", desk, 8.0, 4.5, 0.022)
box("Alloy frame", desk, (0, 0.183, -0.066), (8.243, 0.302, 4.878), alum, 0.041, 0.105)
box("Lower grille", desk, (0, 0.054, -2.378), (8.15, 0.103, 0.202), black, 0.016)
box("Glass border", desk, (0, 0.032, 0), (8.194, 0.056, 4.677), ink, 0.017, 0.075)
box("Soft light", desk, (0, 0.156, -2.501), (7.4, 0.095, 0.018), lilac, 0.005)
for i in (-1, 1):
    for j in range(3):
        box(
            "Basin stripes",
            desk,
            (i * (3.405 + j * 0.132), -0.004, -2.408),
            (0.069, 0.021, 0.093),
            amber if i == -1 else alum,
        ).rotation_euler.y = 0.386
    x = i * 0.065
    box("Crest", desk, (x, -0.006, -2.398), (0.066, 0.01, 0.119), gold).rotation_euler.y = -i * 0.6
box("Power", desk, (3.808, -0.004, -2.4), (0.071, 0.01, 0.018), cyan)
box("Heat sink", desk, (0, 0.42, -0.18), (5.68, 0.303, 3.245), black, 0.11, 0.31)
for side in (-1, 1):
    for n in range(19):
        box("Vents", desk, (side * (2.5 + n * 0.073), 0.03, 2.354), (0.032, 0.18, 0.018), rubber)
# A bifurcated stand and a strip of light along the split.
floor_z = -3.754
base = node("Yoke", parent=desk)
box("Spine", base, (0, 0.52, -2.26), (0.73, 0.46, 2.884), alum, 0.042)
box("Channel", base, (0, 0.25, -2.976), (0.375, 0.117, 1.124), black, 0.024)
box("Status", base, (0, 0.181, -2.931), (0.04, 0.028, 0.8), cyan, 0.007)
for i in (-1, 1):
    o = box("Strut", base, (0.996 * i, -0.125, floor_z + 0.103), (2.71, 0.305, 0.206), alum, 0.033)
    o.rotation_euler.z = -i * 0.556
    o = box("Tracer", base, (0.954 * i, -0.212, floor_z + 0.206), (2.63, 0.044, 0.016), lilac)
    o.rotation_euler.z = -i * 0.556
    box("Cable", base, (i * 0.27, 0.66, -3.18), (0.065, 0.07, 1.052), rubber, 0.021)
    box("Boot", base, (i * 0.421, 0.939, floor_z + 0.082), (0.44, 1.194, 0.164), black, 0.042)
peripherals = node("Deck", parent=desk)
kb = node("Mechanical", parent=peripherals, loc=(-0.416, -2.166, floor_z))
kb.rotation_euler.z = -0.067
box("Chassis", kb, (0, 0, 0.083), (3.863, 1.318, 0.166), black, 0.063)
box("Edge", kb, (0, 0, 0.076), (3.875, 1.33, 0.026), lilac, 0.011)
box("Backlight", kb, (0, 0, 0.166), (3.765, 1.23, 0.015), deep, 0.006)
pitch = 0.246
rows = [
    [1.235] * 3 + [5.89] + [1.35, 1.35] + [0.899] * 3,
    [2.25] + [1] * 10 + [1.75, 1],
    [1.75] + [1] * 11 + [2.25],
    [1.5] + [1] * 12 + [1.5],
    [1] * 13 + [2],
]
for row, widths in enumerate(rows):
    start = -sum(widths) * pitch / 2
    for i, length in enumerate(widths):
        x = start + pitch * length * 0.5
        start += pitch * length
        color = copper if ((row, i) in ((4, 0), (2, 12), (0, 3))) else keys
        if (row, i) in ((3, 2), (2, 1), (2, 2), (2, 3)):
            color = white
        y = pitch * (row - 2.0)
        box(
            "Switch",
            kb,
            (x, y, 0.194),
            (length * pitch - 0.006, 0.238, 0.046),
            cyan if x < -0.94 else lilac if x < 0.823 else plum,
            0.011,
        )
        box("Key", kb, (x, y, 0.244), (length * pitch - 0.025, 0.219, 0.119), color, 0.029)
        box(
            "Legend",
            kb,
            (x - 0.034, y + 0.036, 0.304),
            (0.044 if length < 1.2 else 0.075, 0.015, 0.002),
            black if color == white else white,
        )
mouse = node("Mouse", parent=peripherals, loc=(2.33, -2.216, floor_z + 0.057))
mouse.rotation_euler.z = -0.242
for k, (height, width, length, mat) in enumerate(
    [
        (0, 0.673, 1.07, rubber),
        (0.047, 0.702, 1.123, cyan),
        (0.083, 0.719, 1.134, black),
        (0.21, 0.677, 1.053, alum),
    ]
):
    body = box(
        "Shell",
        mouse,
        (0, 0, height),
        (width, 0.112 if k != 3 else 0.224, length),
        mat,
        0.018 if k != 3 else 0.062,
        0.279,
    )
    body.rotation_euler.x = pi / 2
box("Part", mouse, (0, 0.266, 0.321), (0.015, 0.43, 0.017), ink)
box("Scroll", mouse, (0, 0.213, 0.347), (0.067, 0.203, 0.116), black, 0.028)
for i in (-1, 1):
    box("Tick", mouse, (i * 0.042, 0.207, 0.348), (0.012, 0.164, 0.087), cyan, 0.005)

collection("03 • Eclipse drive")
set_root = node("Set")
stage_floor = finish("Obsidian", (0.019, 0.011, 0.035), 0.81, 0.195)
box("Polished floor", set_root, (0, 3.1, floor_z - 0.103), (121.0, 78.0, 0.204), stage_floor)
wall = finish("Dusk", (0.006, 0.003, 0.018), 0.16, 0.56)
box("Cyclorama", set_root, (0.0, 13.1, 0), (79.0, 0.49, 37.0), wall)
for i in range(-10, 11):
    x = i * 1.6
    box("Joint", set_root, (x, 1.0, floor_z - 0.002), (0.025, 29, 0.008), rubber)
    if abs(i) >= 3:
        box(
            "Floor inlay",
            set_root,
            (x + 0.07, 1.0, floor_z - 0.001),
            (0.012, 24, 0.008),
            plum if i > 0 else cyan,
        )
for i in range(6):
    box("Groove", set_root, (0, i * 2.28 - 3.52, floor_z - 0.002), (45, 0.033, 0.009), rubber)

for i in (-1, 1):
    for n in range(8):
        x = i * (5.55 + n * 0.959)
        column = node("Buttress", parent=set_root, loc=(x, 4.7 + sin(n * 0.75) * 0.54, 0.17))
        column.rotation_euler.y = i * 0.41
        box("Spire", column, (0.0, 0.0, 0.0), (0.71, 0.89, 18), deep, 0.052)
        strip = cyan if i == -1 else amber
        box(
            "Runner",
            column,
            (-0.271 * i, -0.452, 0.0),
            (0.044, 0.039, 16),
            strip if n in (0, 3, 7) else alum,
            0.008,
        )
        for z in range(-3, 9):
            box(
                "Port",
                column,
                (0.218 * i, -0.453, z),
                (0.232, 0.036, 0.112),
                gold if z % 3 else plum,
                0.007,
            )


def arc(name, root, radius, width, y, depth, start, end, mat, bevel=0.004):
    count = max(2, int((end - start) * 39))
    angles = [start + (end - start) * i / count for i in range(count + 1)]
    path = [
        (r * cos(a), r * sin(a))
        for r, aa in ((radius + width / 2, angles), (radius - width / 2, reversed(angles)))
        for a in aa
    ]
    return plate(name, root, (0.0, y, 0.0), path, depth, mat, bevel)


halo = node("Orrery", parent=set_root, loc=(0.0, 5.7, 0.015))
rim = node("Corona", parent=halo)
orb = node("Epicycle", parent=halo)
sprocket = node("Lugs", parent=halo)
for k in range(12):
    a = k * pi / 6
    arc("Wheel", rim, 5.86, 0.415, 0, 0.68, a + 0.005, a + 0.508, alum, 0.031)
    arc(
        "Light pipe", rim, 5.759, 0.083, -0.358, 0.045, a + 0.04, a + 0.49, lilac if k % 3 else amber, 0.008
    )
    arc("Knife edge", rim, 6.063, 0.043, -0.353, 0.027, a + 0.045, a + 0.47, copper, 0.007)
    arc("Brake", orb, 4.46, 0.21, -0.466, 0.172, a + 0.022, a + 0.50, copper, 0.015)
    arc("Hot glass", orb, 4.437, 0.1, -0.557, 0.029, a + 0.033, a + 0.48, tungsten if k % 4 else plum)
    arc("Hairline", orb, 4.156, 0.018, -0.16, 0.021, a + 0.026, a + 0.497, lilac, 0)
    lug = node("Sun tooth", parent=sprocket)
    lug.rotation_euler.y = -a

    def radial(name, shape, y, depth, material, bevel=0.012, lug=lug):
        return plate(name, lug, (0.0, y, 0.0), shape, depth, material, bevel)

    radial("Blade", [(5.8, -0.32), (7.42, 0), (5.8, 0.32), (5.4, 0)], -0.47, 0.168, copper, 0.018)
    radial("Facet", [(5.8, -0.32), (7.391, 0), (5.401, 0)], -0.574, 0.058, gold)
    radial("Diamond", [(5.7, 0), (5.89, -0.137), (6.2, 0), (5.89, 0.137)], -0.612, 0.05, black)
    radial("Jewel", [(5.756, 0), (5.89, -0.09), (6.048, 0), (5.89, 0.09)], -0.651, 0.03, tungsten)
    radial("Crown", [(4.73, 0), (5.09, -0.24), (5.635, 0), (5.09, 0.24)], -0.449, 0.156, deep)
    radial("Inlay", [(4.823, 0), (5.09, -0.156), (5.467, 0), (5.09, 0.156)], -0.538, 0.038, lilac)
    for j in range(5):
        angle = a + pi / 30 * (j + 0.5)
        box(
            "Index",
            orb,
            (4.742 * cos(angle), -0.318, 4.742 * sin(angle)),
            (0.15 if j == 2 else 0.098, 0.116, 0.041),
            gold if j % 2 else amber,
            0.009,
        ).rotation_euler.y = -angle
for i in range(4):
    arc("Core", halo, 3.92 - i * 0.61, 0.038, 1.9, 0.077, 0.001, 2 * pi - 0.001, lilac if i == 0 else dull)

# Floating flecks live behind the displays, including their approach paths.
dust = node("Flare field", parent=set_root, loc=(0.0, 3.2, 0.0))
for i in range(235):
    ang = random.uniform(0.0, pi * 2)
    rad = random.uniform(2.48, 13.8)
    size = random.uniform(0.013, 0.135)
    color = random.choice([copper, gold, amber, lilac, tungsten, cyan, plum])
    verts = [
        (-size * 0.44, 0, 0),
        (0, -0.48 * size, 0),
        (0.44 * size, 0, 0),
        (0, 0.48 * size, 0),
        (0, 0, -size * 1.61),
        (0, 0, 0.65 * size),
    ]
    faces = [(j, (j + 1) % 4, 5) for j in range(4)] + [((j + 1) % 4, j, 4) for j in range(4)]
    o = mesh(
        "Cinder", dust, (rad * cos(ang), random.uniform(-1.1, 2.0), rad * sin(ang)), verts, faces, color
    )
    o.rotation_euler = (random.random(), 1.13 - ang + random.uniform(-0.76, 0.76), random.random())

collection("04 • Lighting")


def light(name, loc, target, color, power, size, width=None):
    data = bpy.data.lights.new(name, "AREA")
    data.color = color
    data.energy = power
    data.shape = "RECTANGLE"
    data.size = size
    data.size_y = width or size
    o = node(name, data, loc=loc)
    o.rotation_euler = (Vector(target) - o.location).to_track_quat("-Z", "Y").to_euler()
    return o


light("Softbox", (2.75, -4.3, 6), (0, 0, 0), (1.0, 0.697, 0.49), 835, 8, 1.1)
light("Strip L", (-6.38, -2.5, 2.4), (0, -1, 0), (0.12, 0.59, 1), 816, 6.65, 1.8)
light("Strip R", (6.8, -1.53, 1.3), (0, -1, 0), (1, 0.24, 0.071), 753, 5.88, 0.86)
light("Royal", (0, 3.6, 3.2), (0, 0, 0), (0.328, 0.09, 1), 1480, 6.8, 0.75)
light("Rim", (-0.668, -2.46, -2.5), (0, 0.5, 0.43), (0.349, 0.2, 1), 225, 4, 0.38)
light("Backdrop", (0, 6.9, -0.31), (0, 12.7, 0), (0.41, 0.07, 1), 3410, 4.21)
light("Magenta", (6, 1.71, -0.29), (3.93, 4, 0), (1.0, 0.039, 0.158), 505, 4.37)
light("Fill", (-1.71, -10.7, 2.73), (0.5, 0.2, 0), (0.67, 0.78, 1), 273, 4, 2)

collection("05 • Camera")
data = bpy.data.cameras.new("42 mm")
data.lens = 42
data.sensor_width = 36.0
camera = node("Relay", data)
camera.rotation_mode = "QUATERNION"
scene.camera = camera


def pose(o, f, xyz, angles=(0.0, 0.0, 0.0), scale=1.0):
    o.location = Vector(xyz)
    o.rotation_mode = "QUATERNION"
    q = angles if isinstance(angles, Quaternion) else Euler([radians(a) for a in angles]).to_quaternion()
    q.make_compatible(o.rotation_quaternion)
    o.rotation_quaternion = q
    o.scale = (scale,) * 3
    for field in ("location", "rotation_quaternion", "scale"):
        o.keyframe_insert(field, frame=f + 1)


def smooth(x):
    x = min(1.0, max(0.0, x))
    return x * x * (3 - 2 * x)


def beat(f, a, b):
    return smooth((f - a) / (b - a))


def aim(f, location, target, roll):
    direction = Vector(target) - Vector(location)
    q = direction.to_track_quat("-Z", "Y") @ Quaternion((0.0, 0.0, 1.0), radians(roll))
    pose(camera, f, location, q)


def device(o, f, width, fraction, x, y, angles, distance):
    # Place the device in the camera's local frame. Depth and yaw are physical,
    # so the leading edge gets larger as it passes the lens.
    window = distance * data.sensor_width / data.lens
    vector = Vector((x * window, y * window * 9 / 16, -distance))
    center = camera.location + camera.rotation_quaternion @ vector
    orientation = camera.rotation_quaternion @ Quaternion((1.0, 0.0, 0.0), -pi / 2)
    pose(
        o,
        f,
        center,
        orientation @ Euler([radians(a) for a in angles]).to_quaternion(),
        fraction * window / width,
    )


def absent(o, f):
    pose(o, f, (0, 38.0, -36.0), scale=0.001)


data.dof.use_dof = True
data.dof.aperture_blades = 7


def focus(f, distance, aperture):
    data.dof.focus_distance = distance
    data.dof.aperture_fstop = aperture
    data.dof.keyframe_insert("focus_distance", frame=f + 1)
    data.dof.keyframe_insert("aperture_fstop", frame=f + 1)


def setup(f):
    if f < 270:
        # The monitor starts a hair larger than frame. Follow one gust
        # back over the desk, then chase the phone down the other side.
        pull = beat(f, 76, 148)
        bank = beat(f, 105, 202)
        lead = beat(f, 151, 214)
        c = (5.51 * pull - 9.4 * bank, -9.33 - 7.54 * pull, 3.49 * pull - 1.65 * bank)
        aim(f, c, (0.03 * pull + 0.049 * bank, 0, -0.64 * pull - 0.12 * bank), -5.66 * pull + 9.51 * bank)
        pose(desk, f, (0, 0, 0))
        focus(f, Vector(c).length, 0.64)
        if f < 145:
            absent(apple, f)
        else:
            fly = beat(f, 145, 201)
            exit = beat(f, 206, 274)
            glide = (f - 146) / 126.0
            fraction = 0.618 + 0.168 * glide + 0.449 * exit**3
            rack = beat(f, 168, 192)
            focus(
                f,
                Vector(c).length * (1 - rack) + (8.64 - 1.55 * fly - 2.63 * exit) * rack,
                0.52 - 0.21 * rack,
            )
            device(
                apple,
                f,
                5.6,
                fraction,
                -0.951 + 0.911 * fly + 0.044 * exit,
                -1.329 + 1.345 * fly - 0.016 * exit,
                (28 * (1 - fly) - 8 * fly + 8 * exit, 37 - 43 * fly + 6 * exit, 89 - 115 * fly + 26 * exit),
                8.64 - 1.55 * fly - 2.63 * exit,
            )
        absent(droid, f)
        absent(pad, f)
        pose(halo, f, (0.3 * lead, 5.7, 0.13), (0, 0, 0))
    elif f < 480:
        t = (f - 360) / 120
        orbit = beat(f, 351, 473)
        recoil = beat(f, 351, 398)
        push = beat(f, 424, 483)
        aim(f, (-3.34 + 5.82 * orbit, -13.18, -0.41 + 1.34 * orbit), (0, 0, 0), 5 - 10 * orbit)
        absent(apple, f)
        absent(desk, f)
        absent(pad, f)
        focus(f, 7.2 + 1.8 * recoil - 3.21 * push, 0.4)
        device(
            droid,
            f,
            6.92,
            0.79 + 0.53 * (1 - recoil) + 0.539 * push**2.62,
            0.215 * (1 - recoil) - 0.024 * sin(pi * t),
            0.046 - 0.071 * orbit + 0.025 * push,
            (-12 + 22 * recoil - 10 * push, -16 + 22 * recoil - 6 * push, -54 + 83 * orbit - 29 * push),
            7.2 + 1.8 * recoil - 3.21 * push,
        )
        pose(halo, f, (0, 5.42, 0.1), (0, 0, 13.0 - 25 * orbit))
    elif f < 900:
        t = (f - 765) / 135
        tilt = beat(f, 774, 889)
        out = beat(f, 778, 822)
        bend = beat(f, 869, 918)
        aim(f, (2.4 - 5.2 * t, -14.2, 1.9 * t), (0, 0, -0.17), -4 + 11 * tilt)
        absent(apple, f)
        absent(desk, f)
        absent(droid, f)
        focus(f, 7.43 + 2.63 * out - 1.55 * bend, 0.4)
        device(
            pad,
            f,
            5.12,
            0.76 - 0.178 * out + 0.099 * bend,
            0.323 * (1 - out) - 0.047 * sin(2 * pi * t),
            -0.168 * (1 - out) + 0.018 * bend,
            (
                19 - 27 * out + 6 * bend,
                24 - 27 * out - 3 * tilt + 9 * bend,
                54 - 31 * out - 46 * tilt + 19 * bend,
            ),
            7.43 + 2.63 * out - 1.55 * bend,
        )
        pose(halo, f, (0, 5.42, 0.1), (0, 0, -12 + 25 * t))
    else:
        t = (f - 1710) / 180.0
        move = beat(f, 1701, 1752)
        aim(
            f,
            (-2.43 + 3.14 * t, -20.45 - 1.67 * move, 2.16 - 1.04 * t),
            (-4.1, 0, -0.24),
            -3.17 + 3.79 * move,
        )
        focus(f, 17.0, 1.1)
        pose(desk, f, (0.047, 0.23, 0.0), (0, 0, -11 + 9 * t))
        device(
            apple,
            f,
            5.6,
            0.235,
            0.329 + 0.24 * (1 - move),
            -0.241 - 0.475 * (1 - move),
            (5 - 7 * t, 4 - 5 * t, -14 + 7 * t),
            11.91,
        )
        device(
            droid,
            f,
            6.92,
            0.222,
            0.103 - 0.068 * (1 - move),
            -0.221 - 0.59 * (1 - move),
            (-4 + 3 * t, -4 + 4 * t, 13 - 8 * t),
            12.88,
        )
        absent(pad, f)
        pose(halo, f, (1.5, 5.31, 0.0), (0, 0, -13 * t), 1.11)


for x, title in [
    (72, "Airships"),
    (171, "Into the glass"),
    (360, "The second hook"),
    (765, "Firestorm"),
    (1710, "Aftershock"),
]:
    scene.timeline_markers.new(title, frame=x + 1)
for a, b in [(72, 269), (360, 479), (765, 899), (1710, 1889)]:
    for f in sorted({*range(a, b + 1, 3), b, 144, 145} if a == 72 else {*range(a, b + 1, 3), b}):
        setup(f)
    for o, speed in [(rim, 0.00283), (orb, -0.00612), (sprocket, 0.00283), (dust, -0.00368)]:
        for f in (a, b):
            o.rotation_euler.y = f * speed
            o.keyframe_insert("rotation_euler", frame=f + 1)
scene.frame_set(143)
bpy.ops.wm.save_as_mainfile(filepath=str(BASE / "Relay.blend"), compress=True, relative_remap=True)
print(f"Stage saved, {len(scene.objects)} parts")
