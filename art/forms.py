"""Small mesh vocabulary shared by the first-person rig and target art."""

import functools
import itertools
import operator
from math import cos, radians, sin, tau

import bmesh
import bpy
from mathutils import Euler
from mathutils import Vector as V

INK = "17202B"
BLACK = "282F3A"
GRAPHITE = "414756"
SILVER = "83929D"
CHROME = "BCC6C9"
SHELL = "FFC12C"
LIGHT = "FFE171"
AMBER = "D5881D"
CREAM = "FFF3D7"
CYAN = "64FFFC"
LEATHER = "4C4544"
SKIN = "EF986B"
NAIL = "FFD1AE"
SEAM = "984936"
paints = {}


def paint(code):
    if code not in paints:
        mat = bpy.data.materials.new("Ink / " + code)

        def lin(n):
            c = n / 255
            return ((c + 0.055) / 1.055) ** 2.4 if c > 0.04045 else c / 12.92

        mat.diffuse_color = (*map(lin, bytes.fromhex(code)), 1)
        mat["color"] = int(code, 16)
        mat.node_tree.nodes.get("Principled BSDF").inputs[
            "Base Color"
        ].default_value = mat.diffuse_color
        paints[code] = mat
    return paints[code]


def rot(x=0, y=0, z=0):
    return Euler(tuple(map(radians, (x, y, z)))).to_quaternion()


def attach(name, parent, data=None, pos=(0, 0, 0), q=None):
    ob = bpy.data.objects.new(name, data)
    bpy.context.collection.objects.link(ob)
    ob.parent = parent
    ob.location = pos
    ob.rotation_mode = "QUATERNION"
    if q is not None:
        ob.rotation_quaternion = q
    if not data:
        ob.empty_display_size = 1.5
    return ob


def finish(obj, col, bevel, ink, smooth=False):
    mesh = obj.data
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    if bevel:
        bmesh.ops.bevel(
            bm,
            geom=list(bm.edges),
            offset=bevel,
            segments=2,
            affect="EDGES",
            clamp_overlap=True,
            profile=0.5,
        )
    bm.to_mesh(mesh)
    bm.free()
    mesh.update()
    if smooth:
        mesh.polygons.foreach_set("use_smooth", [True] * len(mesh.polygons))
    mesh.materials.append(paint(col))
    obj["line"] = ink
    return obj


def shape(p, name, pts, faces, col, bevel=0, ink=0.075, smooth=False, pos=(0, 0, 0), q=None):
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(pts, [], faces)
    return finish(attach(name, p, mesh, pos, q), col, bevel, ink, smooth)


def box(p, xyz, size, col, b=0, ink=0.065, q=None, name="Panel"):
    pts = [
        (a * size[0] * 0.5, b * size[1] * 0.5, c * size[2] * 0.5)
        for a in [-1, 1]
        for b in [-1, 1]
        for c in [-1, 1]
    ]
    faces = [(0, 1, 3, 2), (4, 5, 7, 6), (0, 4, 5, 1), (2, 3, 7, 6), (1, 5, 7, 3), (0, 2, 6, 4)]
    return shape(p, name, pts, faces, col, b, ink, pos=xyz, q=q)


def loft(p, name, rings, col, ink=0.075, smooth=True):
    n = len(rings[0])
    faces = [
        (i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j)
        for i in range(len(rings) - 1)
        for j in range(n)
    ]
    k = (len(rings) - 1) * n
    return shape(
        p,
        name,
        functools.reduce(operator.iadd, rings, []),
        faces + [tuple(range(n)), tuple(range(k, k + n))],
        col,
        0,
        ink,
        smooth,
    )


def pipe(p, a, b, radius, col, n=12, bevel=0, ink=0.045, name="Pin"):
    a, b = V(a), V(b)
    r, s = (radius, radius) if isinstance(radius, (int, float)) else radius
    axis = b - a
    h = axis.length / 2
    pts = [
        (rad * cos(tau * i / n), rad * sin(tau * i / n), z)
        for rad, z in [(r, -h), (s, h)]
        for i in range(n)
    ]
    faces = [(j, (j + 1) % n, (j + 1) % n + n, j + n) for j in range(n)]
    faces += [tuple(range(n)), tuple(range(n, 2 * n))]
    return shape(p, name, pts, faces, col, bevel, ink, False, (a + b) / 2, axis.to_track_quat("Z", "Y"))


def orb(p, pos, r, col, ink=0.05, q=None, name="Pad", n=12):
    rings = []
    for angle in (-85, -63, -42, -21, 0, 21, 42, 63, 85):
        a = radians(angle)
        rings.append(
            [
                (r[0] * cos(a) * cos(i * tau / n), r[1] * cos(a) * sin(i * tau / n), r[2] * sin(a))
                for i in range(n)
            ]
        )
    obj = loft(p, name, rings, col, ink)
    obj.location = pos
    if q:
        obj.rotation_quaternion = q
    return obj


def stroke(p, path, width, col, ink=0):
    for a, b in itertools.pairwise(path):
        pipe(p, a, b, width, col, 6, 0, ink, "Piping")


def decal(p, pts, col):
    return shape(p, "Screen print", pts, [tuple(range(len(pts)))], col, ink=0)


def label(p, text, xyz, height, q, color, aspect=1):
    font = bpy.data.curves.new(text, "FONT")
    font.body = text
    font.align_x = "CENTER"
    font.align_y = "CENTER"
    font.size = height
    font.offset = height * 0.016
    font.space_character = 1.11
    obj = attach(text, p, font, xyz, q)
    obj.scale.x = aspect
    mesh = bpy.data.meshes.new_from_object(obj.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    bpy.data.objects.remove(obj, do_unlink=True)
    ob = attach(text, p, mesh, xyz, q)
    ob.scale.x = aspect
    ob["line"] = 0
    mesh.materials.append(paint(color))
    return ob
