"""The basin's plants, crystal beds and distant landforms. Baked by basin.py in Blender.

The first two groups carry trunk and crown silhouettes. Near leaves,
fruit and surface roots follow independently in groups 2 to 4.
"""

from math import cos, sin, tau
from random import Random

import bpy
import frontier as kit
from mathutils import Vector as V

UP = V((0, 0, 1))


def direction(a):
    return V((cos(a), sin(a), 0))


def panels(points, faces, colors):
    """Keep the normals shared across pigment changes."""
    assert len(faces) == len(colors)
    kit.solid(points, faces, colors[0])
    for i, color in enumerate(colors, -len(faces)):
        if color not in kit.palette:
            kit.palette.append(color)
        kit.surfaces[i] = kit.palette.index(color)


def rings(rows, colors, cap=False):
    n = len(rows[0])
    assert len(colors) == len(rows) - 1 and all(len(row) == n for row in rows)
    faces, paints = [], []
    for j, row in enumerate(colors):
        for i in range(n):
            a, b = j * n + i, j * n + (i + 1) % n
            faces.append((a, b, b + n, a + n))
            paints.append(row[i % len(row)])
    if cap:
        faces.append(tuple(range((len(rows) - 1) * n, len(rows) * n)))
        paints.append(colors[-1][0])
    panels([p for row in rows for p in row], faces, paints)


def wood(path, radii, colors, count=4):
    # Carry the bark stripes around each bend, even as the limb turns horizontal.
    u = V((1, 0, 0))
    rings_at = []
    for i, (center, radius) in enumerate(zip(path, radii, strict=True)):
        axis = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized()
        v = axis.cross(u).normalized()
        u = v.cross(axis)
        rings_at.append(
            [
                center + (u * cos(a * tau / count) + v * sin(a * tau / count)) * radius
                for a in range(count)
            ]
        )
    rings(rings_at, [colors] * (len(path) - 1), count == 7)


# Vertical sections split into two paint groups. The trunk, strong branches
# and coloured crown (0, 1) form the rope and shadow silhouette. Groups
# 2–4 carry leaf fans, pendants and raised bark for the near pass.
BLOOM, DUSK, RIDGE, FIG = range(4)
HUES = [
    ("772E4F", "AC4361", "DD5C79", "FB828F", "FFA69C", "FFCEB1"),
    ("3C2760", "6B3891", "9752AE", "BB65C9", "E98BD3", "FFD4D1"),
    ("3B3A23", "62582C", "93902D", "ABB438", "D7BE4B", "FFDB75"),
    ("253F31", "366136", "51832F", "77A634", "ACC542", "E3E272"),
]
GRAIN = [
    ("492336", "72403D", "914F42", "C37859", "AC624D"),
    ("342346", "4D2957", "6A3961", "95607D", "7C476E"),
    ("452531", "6A3A2C", "904E27", "C57836", "B76945"),
    ("38262B", "5A382C", "7B4C38", "B9794B", "986139"),
]


def trunk(rng, species):
    # Carry a pair of raised ridges over the lean into the primary fork.
    # The six surface roots split and dive below grade at both ends.
    k = (0.93, 1.04, 0.84, 1.24)[species]
    grain = GRAIN[species]
    sign = 1 if species in [BLOOM, FIG] else -1
    lean = (0.76, -0.43, 0.23, -0.24)[species]
    centers = [
        V((0, 0, -0.51)),
        V((-0.04 * sign, 0, 0.16)),
        V((0.17 * sign, -0.064, 0.65)),
        V((0.25 * sign, 0.01, 1.13)),
        V((-0.16 * sign, 0.15, 1.89)),
        V((-0.22 * sign + 0.33 * lean, 0.26, 2.52)),
        V((lean, 0.08, 3.11)),
        V((lean + 0.21, 0.02, 3.78)),
    ]
    width = [0.59, 0.486, 0.331, 0.246, 0.206, 0.175, 0.117, 0.063]
    angles = [j * tau / 11 for j in range(11)]
    stripes = [1, 3, 2, 0, 2, 4, 1, 2, 3, 0, 2]
    rows = [
        [
            p
            + direction(t - 0.17 * j) * width[j] * k * (1.096 if i % 2 == 0 else 0.931)
            for i, t in enumerate(angles)
        ]
        for j, p in enumerate(centers)
    ]
    rings(rows, [[grain[n] for n in stripes]] * (len(rows) - 1), True)
    for j in range(6):
        a = j * tau / 6 + 0.12
        d = direction(a)
        tangent = d.cross(UP)
        outer = rng.uniform(0.81, 1.1) * k
        knot = centers[2] + d * 0.23 * k
        bend = d * 0.58 * k + UP * rng.uniform(0.16, 0.26) - tangent * 0.12
        wood(
            [knot, bend, d * outer + UP * 0.047, d * (outer + 0.14) - UP * 0.44],
            [0.146 * k, 0.155 * k, 0.085, 0.028],
            grain,
            5,
        )
        kit.joint = 4
        wood(
            [
                knot,
                bend + UP * 0.025,
                d * outer + tangent * 0.29 - UP * 0.04,
                d * outer + tangent * 0.48 - UP * 0.37,
            ],
            [0.089, 0.082, 0.075, 0.026],
            grain,
        )
        if j % 2 == 0:
            strip = [
                rows[i][j] + direction(angles[j] - 0.17 * i) * 0.002
                for i in range(1, 6)
            ]
            wood(
                strip,
                [0.054, 0.083, 0.055, 0.034, 0.008],
                (grain[1], grain[2], grain[3], grain[4]),
            )
        kit.joint = 0
    return centers


def rosette(uvs, center, side, up, color):
    # Fold across both diagonals to follow the bubble of the crown.
    kit.joint = 5
    start = len(kit.points)
    petals = [
        center + side * i + up * j for i, j in [(-1, -1), (1, -1), (1, 1), (-1, 1)]
    ]
    petals.append(center + side.cross(up).normalized() * 0.245 * side.length)
    kit.solid(petals, [(i, (i + 1) % 4, 4) for i in range(4)], color)
    for i, pair in enumerate([(0, 1), (1, 1), (1, 0), (0, 0), (0.5, 0.5)]):
        uvs[start + i] = pair


def preview_brush(mesh):
    """Keep alpha and tint on the folded leaves when opened in Blender."""
    name = "Overslop • rosette"
    image = bpy.data.images.get(name)
    if image is None:
        image = bpy.data.images.new(name, width=256, height=256, alpha=True)
        buf = (kit.OUT / "leaves.rgba").read_bytes()
        image.colorspace_settings.name = "Non-Color"
        image.pixels.foreach_set(
            [
                buf[(row * 256 + x) * 4 + c] / 255
                for row in range(255, -1, -1)
                for x in range(256)
                for c in (0, 0, 0, 3)
            ]
        )
        image.pack()
    layers = {}
    for face in mesh.polygons:
        if mesh.attributes["joint"].data[face.index].value != 5:
            continue
        slot = face.material_index
        if slot not in layers:
            base = mesh.materials[slot]
            label = base.name + " • rosette"
            material = bpy.data.materials.get(label)
            if material is None:
                material = base.copy()
                material.name = label
                material.use_nodes = True
                tree = material.node_tree
                brush = tree.nodes.new("ShaderNodeTexImage")
                brush.image = image
                brush.location = (-720, 60)
                mix = tree.nodes.new("ShaderNodeMixRGB")
                mix.blend_type = "MULTIPLY"
                mix.location = (-365, 210)
                mix.inputs[0].default_value = 0.76
                mix.inputs[1].default_value = base.diffuse_color
                surface = tree.nodes.get("Principled BSDF")
                tree.links.new(brush.outputs["Color"], mix.inputs[2])
                tree.links.new(mix.outputs[0], surface.inputs["Base Color"])
                tree.links.new(brush.outputs["Alpha"], surface.inputs["Alpha"])
            layers[slot] = len(mesh.materials)
            mesh.materials.append(material)
        face.material_index = layers[slot]


def crown(rng, p, radius, depth, hues, phase, uvs, fringe=True):
    # Alternating notches and overlapping fans make a scalloped outline.
    # Two stepped bands define shadow and reflected light on the underside.
    kit.joint = 1
    n = 10
    rows = []
    for dz, scale, shift in [
        (-0.56, 0.42, -0.22),
        (-0.17, 0.94, 0),
        (0.43, 0.81, 0.17),
        (0.8, 0.48, 0.24),
    ]:
        row = []
        for j in range(n):
            d = direction(phase + j * tau / n + shift)
            d.y *= 0.843
            r = scale * radius * rng.uniform(0.91, 1.08) * (0.826 if j % 2 else 1.15)
            row.append(p + d * r + UP * depth * (dz + rng.uniform(-0.123, 0.134)))
        rows.append(row)
    bands = [[hues[base + rng.randrange(2)] for _ in range(n)] for base in [0, 1, 3]]
    rings(rows, bands)
    for lower, pole, band in [
        (True, p - UP * depth * 0.59, 0),
        (False, p + UP * depth, 4),
    ]:
        edge = rows[0 if lower else -1]
        face = [(j, (j + 1) % n, n) for j in range(n)]
        panels(
            edge + [pole],
            [t[::-1] for t in face] if lower else face,
            [hues[band] for _ in edge],
        )
    # The understory sees these fans from below. Tilt successive rows
    # outward and keep a small overlap around the shoulders of each lobe.
    for k, (count, spread, z, slope) in enumerate(
        [(8, 0.774, -0.13, -0.4), (7, 0.666, 0.46, 0.54), (4, 0.296, 0.76, 1.17)]
    ):
        if not fringe and k > 0:
            break
        for i in range(count):
            a = phase + 0.41 * k + i * tau / count
            d = direction(a)
            side = UP.cross(d)
            here = (
                p
                + V((d.x, d.y * 0.844, 0)) * (radius * spread)
                + UP * depth * (z + 0.074 * sin(a * 3.0))
            )
            size = radius * (0.51 + 0.069 * cos(i * 5.0 + phase))
            rise = UP * cos(slope) - d * sin(slope)
            rosette(
                uvs,
                here,
                side * size,
                rise * (size * 0.835),
                hues[1 + k + ((i + 1) % 2)],
            )
    if not fringe:
        return
    kit.joint = 2
    for j in range(5):
        a = phase + j * 2.39996
        normal = direction(a)
        node = (
            p
            + normal * radius * (0.53 if j % 3 else 0.33)
            + UP * depth * (0.47 if j % 3 else 0.78)
        )
        size = radius * rng.uniform(0.32, 0.56)
        for l in range(6):
            d = direction(a + l * 1.0472)
            fold = 0.14 + 0.081 * rng.random()
            head = node + d * size * 0.56 + UP * fold
            tip = node + d * size + UP * (fold - rng.uniform(0.12, 0.29))
            top = 4 if j % 3 == 0 else rng.choice([2, 3, 4])
            blade(
                node,
                head,
                tip,
                size * 0.213,
                [hues[top - 1], hues[top], hues[top + 1], hues[top]],
            )


def lanterns(rng, root):
    # The player can pass right under the lowest fork. Hang each fig on
    # a separate spur so the red skin, sepal and leaf read in silhouette.
    kit.joint = 3
    twig = ("3C4930", "617437", "819348", "75862A")
    axis = direction(root.y * 2.7)
    elbow = root - UP * 0.095 + axis * 0.046
    tail = root - UP * 0.29 - axis * 0.033
    wood([root, elbow, tail], [0.029, 0.022, 0.012], twig)
    for j in range(4):
        angle = j * 2.4 + root.x
        d = direction(angle)
        r = rng.uniform(0.088, 0.107)
        h = rng.uniform(1.03, 1.34) * r
        a = elbow.lerp(tail, j / 3)
        b = a + d * 0.119 + UP * 0.005
        bud = b + d * 0.068 - UP * (0.052 + 0.017 * j)
        wood([a, b, bud - UP * 0.017], [0.015, 0.012, 0.009], twig)
        across = direction(angle + (0.92 if j % 2 else -0.92))
        blade(
            b,
            b + across * 0.12 + UP * 0.033,
            b + across * 0.222 - UP * 0.046,
            0.067,
            ["396632", "C2DC4E", "91B832", "5F942F"],
        )
        # A heavy, ribbed body narrows at the stalk. Colour bands turn
        # from saffron into carmine and pick up a darker blossom scar.
        c = bud - UP * h
        dirs = [direction(angle + tau * i / 8) for i in range(8)]
        rows = [
            [
                c + UP * (z * h) + v * (r * width * (1.07 if i % 2 else 1.0))
                for i, v in enumerate(dirs)
            ]
            for z, width in [(-0.91, 0.43), (-0.52, 0.91), (0.09, 1), (0.79, 0.53)]
        ]
        rings(
            rows,
            [
                ["B32E39", "DB3930", "BF322B", "DA4023"],
                ["EF6329", "FF882C", "F37729", "FC8D30"],
                ["FFAD42", "FFD464", "FFB442", "FFCB52"],
            ],
        )
        panels(
            rows[0] + [c - UP * h] + rows[-1] + [bud],
            [(i, 8, (i + 1) % 8) for i in range(8)]
            + [(i + 9, (i + 1) % 8 + 9, 17) for i in range(8)],
            ["76283A", "9D2731"] * 4 + ["B2C23A", "839727"] * 4,
        )


def garland(rng, p, width, size, hues):
    kit.joint = 3
    end = p - UP * size + direction(p.x) * 0.126
    for i in range(6):
        t = i * 0.145
        q = p.lerp(end, t)
        d = direction(2.4 * i)
        a = q + d * width * (1.0 - 0.83 * t)
        b = q - d * width * (1.0 - 0.83 * t)
        tip = p.lerp(end, t + 0.225)
        v = q + d.cross(UP) * width * 0.45
        pal = rng.randrange(1, 4)
        panels(
            [q + UP * size * 0.07, a, v, b, tip],
            [(0, 2, 1), (0, 3, 2), (1, 2, 4), (4, 2, 3)],
            [hues[pal + 1], hues[pal + 2], hues[pal], hues[pal + 1]],
        )


def canopy(rng, species):
    name = [
        "Cloud Reach • silk cherry",
        "Titan Gate • aurora wisteria",
        "Rust Ridge • umbrella thorn",
        "Oasis • lantern fig",
    ][species]
    kit.begin(name)
    uvs = {}
    wood_color = GRAIN[species]
    path = trunk(rng, species)
    height = [0.67, 0.73, 0.428, 0.782][species]
    bright = HUES[species]
    for j in range(10):
        a = j * 2.39996 + species * 0.605
        d = direction(a)
        side = d.cross(UP)
        k = j / 9.0
        reach = 1.68 - 0.78 * k + rng.uniform(-0.21, 0.17)
        z = 2.64 + 1.466 * k + rng.uniform(-0.096, 0.112)
        if species == RIDGE:
            z = 3.36 + 0.89 * k
            reach += 0.212
        if species == DUSK:
            z += 0.313 * (1.0 - k)
        if j == 9:
            reach = 0.39
        root = path[3 + int(k * 3.4)]
        tip = d * reach + UP * z
        if species == BLOOM:
            tip.x += 0.69 * k
        if j == 9:
            tip = path[-1] + UP * 0.282
        tip += side * (-0.21 if j % 2 else 0.21)
        knee = (
            root.lerp(tip, 0.42)
            + side * 0.144
            - UP * (0.176 if species != RIDGE else -0.11)
        )
        elbow = root.lerp(tip, 0.77) - UP * 0.26 - side * 0.13
        kit.joint = 0
        wood(
            [root, knee, elbow, tip],
            [0.168 - 0.062 * k, 0.126 - 0.05 * k, 0.083 - 0.013 * k, 0.039],
            wood_color,
            5,
        )
        fork = elbow + side * (0.52 - 0.1 * k) + UP * 0.217
        wood(
            [knee, knee.lerp(fork, 0.65) - UP * 0.075, fork],
            [0.087, 0.052, 0.025],
            wood_color,
        )
        r = rng.uniform(0.81, 1.121)
        crown(rng, tip, r, height, bright, a, uvs)
        if j < 7:
            crown(
                rng,
                fork,
                r * 0.615,
                height * 0.61,
                bright[:4] + bright[3:5],
                a + 1.62,
                uvs,
                False,
            )
        if species == FIG and j % 2 == 0:
            lanterns(rng, elbow.lerp(tip, 0.29) + side * 0.018)
        if species in (DUSK, BLOOM):
            for h in range(4 if species == DUSK else 2):
                l = (
                    rng.uniform(0.48, 1.06)
                    if species == BLOOM
                    else rng.uniform(0.84, 1.86)
                )
                garland(
                    rng,
                    tip + direction(a + 1.18 * h - 0.71) * r * 0.686,
                    0.113 if species == BLOOM else 0.146,
                    l,
                    bright,
                )
        if species == RIDGE:
            kit.joint = 2
            for h in range(6):
                n = tip + direction(a + h) * 0.59
                petals(
                    n + UP * 0.139, h, 0.107, ["AC441E", "E87A28", "FFDF78", "E77926"]
                )
    kit.finish(uvs=uvs)
    preview_brush(kit.objects[-1][1].data)


def blade(root, mid, tip, width, colors):
    side = (tip - root).cross(UP).normalized() * width
    rib = mid + UP * width * 0.48
    panels(
        [root, mid - side, tip, mid + side, rib],
        [(0, 4, 1), (1, 4, 2), (2, 4, 3), (3, 4, 0)],
        colors,
    )


def petals(origin, angle, size, color):
    for j in range(5):
        d = direction(angle + j * tau / 5)
        blade(
            origin,
            origin + (d * 0.52 + UP * 0.58) * size,
            origin + (d + UP * 0.78) * size,
            size * 0.34,
            color,
        )


def agave():
    kit.begin("Rust Ridge • torch pear")

    # Scarlet prickly pear grafts. Each pad grows out of the previous one
    # along its own axis. A flattened section carries groups of ivory spines.
    def pear(root, end, radius, tilt):
        axis = (end - root).normalized()
        tangent = axis.cross(direction(tilt)).normalized()
        side = tangent.cross(axis).normalized()

        def section(t, scale):
            p = root.lerp(end, t)
            return [
                p
                + (side * cos(i * tau / 8) + tangent * 0.57 * sin(i * tau / 8))
                * radius
                * scale
                for i in range(8)
            ]

        kit.joint = 0
        rows = [
            section(t, r)
            for t, r in [
                (0, 0.234),
                (0.49, 0.94),
                (0.738, 1.0),
                (0.927, 0.67),
                (1, 0.253),
            ]
        ]
        rings(
            rows,
            [
                ["752C43", "A0323D", "B93447"],
                ["AB3339", "DA4543", "BE3742"],
                ["D2443E", "F77D58", "F06149"],
                ["EF7753", "FF9961"],
            ],
            True,
        )
        for j in range(2):
            for i in range(j, 8, 2):
                p = rows[j + 1][i]
                k = (p - root.lerp(end, 0.62)).normalized()
                n = axis.cross(k).normalized() * 0.016
                panels(
                    [p - n, p + n, p + k * 0.035 + axis * 0.046, p + axis * 0.026],
                    [(0, 1, 2), (1, 2, 3)],
                    ["FFC56D", "FCE79D"],
                )

    a = V((-0.04, 0.09, -0.065))
    b = V((-0.08, 0.13, 0.491))
    c = V((0.078, 0.241, 1.04))
    d = V((-0.42, 0.018, 0.824))
    e = V((0.427, 0.047, 0.735))
    for p, q, r, t in [
        (a, b, 0.184, 0),
        (b - UP * 0.077, c, 0.174, 0.28),
        (b - UP * 0.125, d, 0.137, 1.361),
        (b - UP * 0.165, e, 0.142, 1.96),
        (c - UP * 0.181, c + V((0.218, 0.017, 0.301)), 0.103, 1.17),
    ]:
        pear(p, q, r, t)
    kit.joint = 1
    for i, p in enumerate([c, d, e]):
        petals(p, i, 0.142, ["E39839", "FFCE68", "FFF7B7", "FFD986"])
        petals(p + UP * 0.05, i + 0.61, 0.083, ["FFB023", "FFD561", "FFF7B4", "F79823"])
    for j in range(19):
        u = direction(j * 2.4)
        origin = V((0.057, -0.23, -0.067))
        blade(
            origin,
            origin + u * 0.163 + UP * 0.165,
            origin + u * (0.48 - 0.012 * j) + UP * (0.16 + 0.021 * j),
            0.069,
            ["27454D", "48727A", "C4CB88", "607E70"],
        )
    kit.finish()


def lily():
    kit.begin("Titan Gate • singing gills")
    # The violet hoods shade a pleated inner collar. An emissive band
    # under the cap is visible from the ground and between the stems.
    for j, (x, y, h, r) in enumerate(
        [
            (-0.079, 0.09, 0.693, 0.277),
            (0.257, -0.016, 0.392, 0.161),
            (-0.284, -0.207, 0.23, 0.106),
        ]
    ):
        base = V((x, y, 0))
        d = direction(j * 2.4)
        kit.joint = 0
        rows = []
        for t, w, s in [
            (-0.26, 0.423, 0),
            (0.14, 0.335, 0.24),
            (0.45, 0.211, 0.056),
            (0.619, 0.236, -0.219),
            (0.68, 0.608, -0.084),
            (0.713, 0.938, 0.096),
            (0.764, 1.0, 0.112),
            (0.897, 0.727, 0.172),
            (1.0, 0.31, 0.184),
        ]:
            rows.append(
                [
                    base
                    + UP * (h * t + 0.028 * r * sin(i * 3.0))
                    + r * (d * s + direction(tau * i / 12) * w)
                    for i in range(12)
                ]
            )
        bands = [
            ["393468", "6B4282"],
            ["7865A1", "805EA6"],
            ["CAA9BB", "A080BF"],
            ["4C88A7", "75D9E6"],
            ["B9FFFF", "3DA6D1", "68EEF3"],
            ["4D68BB", "4BBED1"],
            ["753D87", "905B99", "803887"],
            ["B56E9E", "C6889C", "AB557C"],
        ]
        rings(rows, bands, True)
        for i in range(6):
            u = direction(i * tau / 6)
            center = base + UP * h * 0.95 + u * r * 0.463 + d * r * 0.183
            tip = center + u * 0.058 * r + UP * 0.079 * r
            kit.tube(center, tip, r * 0.125, "F4C795", r * 0.087, n=4)
    kit.joint = 1
    for j in range(13):
        d = direction(j * 2.4)
        blade(
            -UP * 0.072,
            d * (0.26 - 0.012 * j) + UP * (0.195 + j * 0.011),
            d * (0.482 - j * 0.012) + UP * (0.061 + j * 0.019),
            0.079,
            ["212956", "553677", "834ABC", "574193"],
        )
    for j in range(3):
        root = direction(2.4 * j) * 0.234
        p = root * 1.38 + UP * (0.683 - 0.069 * j)
        kit.tube(root - UP * 0.068, p, 0.018, "538597", 0.011, 4)
        petals(p, 0.21 * j, 0.079, ["7474CB", "A6F9FF", "F3F8FF", "81D9FF"])
    kit.finish()


def reeds(rng):
    kit.begin("Oasis • copper rushes")
    kit.joint = 1
    for j, h in enumerate([1.45, 1.19, 1.33, 0.97, 0.86]):
        d = direction(j * 2.4)
        a = d * (0.05 + j * 0.051) - UP * 0.1
        b = a + UP * (h + 0.1) + d * 0.105
        kit.tube(a, b, 0.018, "7E9129", 0.009, 3)
        kit.tube(b - UP * 0.344, b - UP * 0.069, 0.049, "A45121", 0.04, 5)
        kit.tube(b - UP * 0.08, b, 0.041, "F8A43B", 0.009, 4)
    for j in range(27):
        d = direction(j * 2.4)
        root = d * rng.uniform(0.01, 0.25) - UP * 0.1
        out = d * rng.uniform(0.18, 0.48)
        h = rng.uniform(0.36, 1.19)
        blade(
            root,
            root + out * 0.31 + UP * h * 0.62,
            root + out + UP * h,
            0.056,
            ["407538", "829D1E", "C8D943", "6A9429"],
        )
    kit.finish()


def pads():
    kit.begin("Oasis • floating sunburst")
    for j, (x, y, r) in enumerate(
        [
            (-0.03, -0.01, 0.296),
            (0.35, 0.22, 0.227),
            (-0.393, 0.21, 0.23),
            (0.17, -0.397, 0.162),
            (-0.369, -0.255, 0.173),
            (0.511, -0.15, 0.157),
        ]
    ):
        base = V((x, y, 0.014 + j * 0.002))
        edge = [
            base + direction(j * 2.4 + i * 0.6) * r + UP * (0.008 + 0.008 * (i % 2))
            for i in range(10)
        ]
        panels(
            edge + [base],
            [(10, i, i + 1) for i in range(9)],
            ["55862D", "A0C63D", "90BF2E"] * 3,
        )
    kit.joint = 1
    petals(UP * 0.013, 0.3, 0.18, ["DF4C59", "FF9881", "FFE7C8", "F17C70"])
    petals(UP * 0.06, 0.9, 0.113, ["F78865", "FFD999", "FFF0BA", "FF9774"])
    kit.tube(UP * 0.068, UP * 0.182, 0.058, "FFB514", 0.03, 6)
    kit.finish()


def column(pos, radius, drift, height, colors, tip, n=6):
    foot = [direction(i * tau / n + height) * radius for i in range(n)]
    shoulder = pos + drift * 0.84 + UP * height * 0.84
    top = [shoulder + v * 0.87 + UP * v.x * 0.21 for v in foot]
    rings([[pos + v for v in foot], top], [colors])
    panels(
        top + [pos + drift + UP * height],
        [(i, (i + 1) % n, n) for i in range(n)],
        [tip[i % len(tip)] for i in range(n)],
    )


def basalt(rng):
    kit.begin("Titan Gate • fault of crowns")
    for x, y, h, dx, width in [
        (-1.56, 0.43, 3.93, -0.74, 0.53),
        (-0.92, 0.31, 5.8, -1.36, 0.6),
        (-0.35, 0.55, 7.0, -1.6, 0.74),
        (-0.08, -0.22, 4.44, -1.22, 0.67),
        (0.66, 0.48, 4.6, 0.46, 0.56),
        (1.4, 0.12, 3.82, 1.0, 0.49),
        (1.94, 0.75, 2.81, 0.65, 0.43),
        (0.66, -0.53, 2.51, 0.65, 0.56),
    ]:
        column(
            V((x, y, 0)),
            width,
            V((dx, 0.35, 0)),
            h,
            ["474461", "363346", "282A42", "59607A", "747693", "454363"],
            ["646881", "A297BC", "919AAF"],
        )
    for i in range(17):
        v = direction(tau * i / 17)
        column(
            V((2.22 * v.x, v.y * 1.56, 0)),
            rng.uniform(0.29, 0.58),
            v * 0.38,
            rng.uniform(0.45, 1.47),
            ["565378", "272943", "454365"],
            ["8889AB", "777599"],
            5,
        )
    # Broken spurs below each vein support the outcrops above the talus.
    for x, y, h in [
        (0.02, -0.92, 1.04),
        (-1.54, -0.53, 0.92),
        (1.93, -0.19, 1.2),
        (0.21, 0.2, 3.63),
        (-0.97, 1.0, 1.65),
    ]:
        column(
            V((x, y, 0)),
            0.58,
            V((0, 0.05, 0)),
            h,
            ["4D476A", "35334B", "464566"],
            ["74709A", "82779B"],
            6,
        )
    for j, pos in enumerate(
        [
            (0.06, -0.98, 0.36),
            (-1.57, -0.49, 0.4),
            (1.96, -0.19, 0.5),
            (0.21, 0.23, 2.89),
            (-0.97, 1.0, 0.93),
        ]
    ):
        for i in range(5):
            axis = direction(i * tau / 5)
            column(
                V(pos) + axis * 0.27,
                0.21,
                axis * 0.47,
                1.75 - i * 0.19,
                ["7436C6", "EF87FF", "B146F2", "9858FA", "6F30B8"]
                if j % 2 == 0
                else ["2D82DF", "73FFFF", "41D9ED", "2289CF"],
                ["FFDAFF", "D5A0F8", "FFFFFF"] if j % 2 == 0 else ["ACEAFF", "EDFFFF"],
                5,
            )
    kit.finish()


def mesa(rng):
    kit.begin("Red river escarpment")
    strata = [
        (0.12, 0.78, ("D7793D", "D2804B", "EDAA65")),
        (0.22, 0.72, ("DB7640", "BC5334", "E8884D")),
        (0.25, 0.54, ("D19453", "F5AD67")),
        (0.60, 0.428, ("D46B39", "C15D36", "DE743D")),
        (0.615, 0.426, ("864234", "993C36")),
        (0.65, 0.46, ("FAC179", "F99B53")),
        (0.84, 0.419, ("C56337", "D97543", "B85035")),
        (0.92, 0.443, ("F79C53", "CA6E3B")),
        (0.994, 0.405, ("EEA05F", "F79B52")),
    ]
    for x, y, radius, h, n in [
        (0.0, 0.0, 0.79, 1.0, 10),
        (0.379, 0.12, 0.39, 0.7, 6),
        (-0.254, -0.29, 0.37, 0.452, 5),
    ]:
        edge = []
        for i in range(n):
            a = i * tau / n
            p = V((cos(a), sin(a), 0))
            p *= radius * rng.uniform(0.77, 1.035) / max(abs(p.x), abs(p.y))
            edge.append(p)
        profile = [[V((x, y, 0)) + v for v in edge]]
        bands = []
        for z, scale, colors in strata:
            origin = V((x + z * 0.07, y - 0.08 * z, z * h))
            profile.append(
                [origin + v * scale + UP * (0.062 * v.x + 0.034 * v.y) for v in edge]
            )
            bands.append([rng.choice(colors) for _ in edge])
        rings(profile, bands, True)
    kit.finish(1.0)


def peaks(rng):
    kit.begin("Cloud-Reach • granite teeth")
    for i in range(13):
        d = direction(i * 2.4)
        s = 0.007 + i * 0.042
        h = (1.0 - i * 0.055) * rng.uniform(0.78, 1.11)
        column(
            d * s,
            rng.uniform(0.13, 0.23),
            V((-0.29 * h + 0.23 * d.x, 0.17 * h + 0.19 * d.y, 0)),
            h,
            ["443B5E", "56466B", "685880", "827398", "413A5A"],
            ["BFA8B7", "ECDABC", "947FA1"],
            5,
        )
    kit.finish(1.0)


def build():
    rng = Random(28037)
    for species in (BLOOM, DUSK, RIDGE, FIG):
        canopy(Random(1674 + species), species)
    agave()
    lily()
    reeds(rng)
    pads()
    basalt(rng)
    mesa(rng)
    peaks(rng)
