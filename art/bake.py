"""Bake local meshes and affine palettes for the custom Exact3 producer."""

import struct
import sys
from itertools import pairwise
from math import degrees
from pathlib import Path

import bpy
from mathutils import Vector

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import exchange
import rig
import rig_data
import yard
from forms import (
    BLACK,
    CREAM,
    CYAN,
    GRAPHITE,
    INK,
    SHELL,
    attach,
    box,
    pipe,
    rot,
)

OUT = HERE.parent / "assets"
SCENE = bpy.context.scene


def target():
    # A ceramic floating bullseye, with bracket fins and a luminous thrust ring.
    base = attach("Hover mark", None)
    base["slot"] = -1
    for y, r, c in [
        (0, 0.705, INK),
        (-0.076, 0.662, "E84F32"),
        (-0.14, 0.539, CREAM),
        (-0.18, 0.441, "EF4933"),
        (-0.22, 0.275, CREAM),
        (-0.25, 0.189, "EB382D"),
    ]:
        pipe(base, (0, y, 0), (0, y + 0.134, 0), r, c, 36, 0.016, 0.009)
    for s in (-1, 1):
        box(base, (s * 0.729, 0.03, 0), (0.17, 0.34, 0.49), INK, 0.055, 0.015)
        box(base, (s * 0.751, -0.13, 0), (0.106, 0.073, 0.31), SHELL, 0.03, 0.005)
        box(base, (s * 0.894, 0.054, 0.1), (0.195, 0.26, 0.55), GRAPHITE, 0.04, 0.011, rot(y=s * 17))
        box(base, (s * 0.924, -0.078, 0.16), (0.107, 0.018, 0.27), CYAN, 0, 0, rot(y=s * 17))
    pipe(base, (0, 0, -0.74), (0, 0, -0.58), 0.3, BLACK, 12, 0.035, 0.01)
    pipe(base, (0, 0, -0.782), (0, 0, -0.74), 0.225, CYAN, 16, 0, 0)
    return base


def geometry(name, objects):
    # A vertex retains both a shading normal and a continuous normal for the ink silhouette.
    table = {}
    vertices = bytearray()
    indices = bytearray()
    vertex = struct.Struct("<12f")
    for obj in objects:
        if obj.type != "MESH":
            continue
        mesh = obj.data
        mesh.calc_loop_triangles()
        xform = obj.matrix_basis.copy()
        parent = obj.parent
        while parent and "slot" not in parent:
            xform = parent.matrix_basis @ xform
            parent = parent.parent
        slot = parent["slot"] if parent else 0
        norm = xform.to_3x3().inverted().transposed()
        flip = xform.determinant() < 0
        pts = [xform @ v.co for v in mesh.vertices]
        normals = [(norm @ v.normal).normalized() for v in mesh.vertices]
        colors = [m["color"] for m in mesh.materials]
        for tri in mesh.loop_triangles:
            face = (norm @ tri.normal).normalized()
            if face.length < 0.01:
                continue
            for i in reversed(tri.vertices) if flip else tri.vertices:
                smooth = normals[i]
                n = smooth if tri.use_smooth else face
                row = vertex.pack(*pts[i], slot, *n, colors[tri.material_index], *smooth, obj["line"])
                if row not in table:
                    table[row] = len(table)
                    vertices.extend(row)
                indices.extend(struct.pack("<I", table[row]))
    with (OUT / name).open("wb") as f:
        if name == "arms.bin":
            f.write(rig_data.pack(vertices, indices))
        else:
            f.write(struct.pack("<I", len(vertices)))
            f.write(vertices)
            f.write(indices)
    print(name, len(vertices) // 48, "vertices", len(indices) // 12, "triangles")


def turn_degrees(a, b):
    angle = degrees(a.to_quaternion().rotation_difference(b.to_quaternion()).angle)
    return min(angle, 360 - angle)


def check_hands(actor, pose, previous, frame):
    # Check the world transforms consumed by the renderer, including the
    # off-camera parts of each arc. Angles and travel are per 60 Hz sample.
    for hand, sleeve, digits in ((actor.left, actor.la, actor.L), (actor.right, actor.ra, actor.R)):
        palm = pose[hand]
        arm = pose[sleeve]
        where = f"{frame} / {hand.name}"
        if degrees(palm.col[1].xyz.angle(-arm.col[2].xyz)) > 42:
            raise ValueError(f"{where}: excessive wrist bend; fix: check the elbow target")
        if previous:
            travel = (arm.translation - previous[sleeve].translation).length
            if travel > 6 or turn_degrees(previous[hand], palm) > 13:
                raise ValueError(f"{where}: wrist jump; fix: blend through the passing pose")

        # The nail should follow the plane of the knuckle. Only the base
        # rolls into opposition, even when both hands turn in camera space.
        fingers, base, knuckle, tip = digits
        if degrees(pose[knuckle].col[2].xyz.angle(pose[tip].col[2].xyz)) > 1:
            raise ValueError(f"{where}: thumb twist; fix: keep the tip on its hinge axis")
        for parent, joint in pairwise((hand, base, knuckle, tip)):
            if joint != base and degrees(pose[parent].col[1].xyz.angle(pose[joint].col[1].xyz)) > 60:
                raise ValueError(f"{where}: thumb bend; fix: distribute the curl over both joints")
            if previous:
                before = previous[parent].inverted() @ previous[joint]
                after = pose[parent].inverted() @ pose[joint]
                if turn_degrees(before, after) > 13:
                    raise ValueError(f"{where}: thumb jump; fix: ease the change in thumb pose")

        # Test both phalanges against the index in palm space so the
        # clearance is independent of character scale.
        local = palm.inverted()
        thumb = local @ pose[tip]
        index = [local @ pose[link].translation for link in fingers[0]]
        index.append(local @ (pose[fingers[0][-1]] @ Vector((0, 1.8, 0))))
        joint_pos = local @ pose[knuckle].translation
        pads = [joint_pos, joint_pos.lerp(thumb.translation, 0.5)]
        pads.extend(thumb @ Vector((0, distance, 0)) for distance in (0, 1.3, 2.6))
        for pad in pads:
            for start, end in pairwise(index):
                axis = end - start
                t = max(0, min(1, (pad - start).dot(axis) / axis.length_squared))
                if (pad - start.lerp(end, t)).length < 1.75:
                    raise ValueError(f"{where}: thumb inside index; fix: adjust the thumb fold")


def clips(actor, save):
    data = bytearray()
    scene = SCENE
    scene.timeline_markers.clear()
    scene.render.fps = 60
    n = 0
    prev = {}
    for name, start, length in [
        ("Ready", 0, 1),
        ("Fire", 0, 8),
        ("Reload", 1, 104),
        ("Inspect", 1, 144),
        ("Gloves", 1, 156),
    ]:
        scene.timeline_markers.new(name, frame=n + 1)
        previous = None
        for t in range(start, start + length):
            actor.act(name, t)
            n += 1
            palette = actor.palette()
            check_hands(actor, palette, previous, f"{name} {t}")
            previous = palette
            for ob, m in palette.items():
                data.extend(struct.pack("<12f", *(v for row in list(m)[:3] for v in row)))
                if save:
                    # Preserve quaternion hemisphere at the 180 degree crossing.
                    if ob in prev and ob.rotation_quaternion.dot(prev[ob]) < 0:
                        ob.rotation_quaternion.negate()
                    prev[ob] = ob.rotation_quaternion.copy()
                    for prop in ("location", "rotation_quaternion", "scale"):
                        ob.keyframe_insert(data_path=prop, frame=n)
    scene.frame_start = 1
    scene.frame_end = n
    scene.frame_set(1)
    actor.act("Ready", 0)
    (OUT / "poses.bin").write_bytes(data)
    print(n, "frames", len(actor.joints), "joints")


def clear_browser_paths():
    # Blender stores the whole directory buffer, including bytes left after
    # replacing an absolute home directory with a shorter relative path.
    for screen in bpy.data.screens:
        for area in screen.areas:
            for space in area.spaces:
                if space.type == "FILE_BROWSER" and space.params:
                    params = space.params
                    params.directory = b"/" * (params.bl_rna.properties["directory"].length_max - 1)
                    params.directory = b"//"


def run(save=False, level=True):
    # Only the disposable factory-startup scene passed to this script is used.
    scene = SCENE
    if bpy.data.filepath or set(scene.objects.keys()) - {"Camera", "Light", "Cube"}:
        raise RuntimeError("Use a fresh Blender process with --factory-startup for the asset bake.")
    OUT.mkdir(exist_ok=True)
    bpy.data.batch_remove(ids=list(scene.objects))
    bpy.data.orphans_purge(do_recursive=True)
    actor = rig.Rig()
    clips(actor, save)
    geometry("arms.bin", list(scene.objects))
    if level:
        base = target()
        geometry("target.bin", base.children_recursive)
        bpy.data.batch_remove(ids=[*base.children_recursive, base])
        yard.build()
        geometry("yard.bin", [obj for obj in scene.objects if not obj.parent])
    if save:
        # Keep the first-person file self-contained and easy to edit.
        bpy.data.batch_remove(ids=[ob for ob in scene.objects if ob.type == "MESH" and not ob.parent])
        bpy.data.orphans_purge(do_recursive=True)
        camera = bpy.data.cameras.new("Viewmodel")
        camera.lens = 20
        camera.clip_start = 0.1
        scene.camera = attach("FPS", None, camera, (0, 0, 0), rot(90))
        scene.render.engine = "BLENDER_WORKBENCH"
        scene.render.resolution_x, scene.render.resolution_y = 1920, 1080
        scene.render.resolution_percentage = 100
        scene.view_settings.view_transform = "Standard"
        for area in bpy.context.screen.areas if bpy.context.screen else ():
            if area.type == "VIEW_3D":
                space = area.spaces.active
                space.region_3d.view_perspective = "CAMERA"
                space.overlay.show_overlays = False
                space.shading.color_type = "MATERIAL"
                space.shading.light = "STUDIO"
        scene.display.shading.color_type = "MATERIAL"
        scene.display.shading.show_object_outline = True
        scene.display.shading.show_cavity = True
        clear_browser_paths()
        bpy.ops.wm.save_as_mainfile(filepath=str(OUT / "Yellowjacket.blend"), compress=True)
        exchange.export(OUT / "Yellowjacket.glb")


if __name__ == "__main__":
    run(save=True)
