"""Reopen the exported Blender cast and check it against the runtime rig."""

import struct
import sys
from pathlib import Path

import bpy
from mathutils import Vector

root = Path(__file__).resolve().parent

sys.path.insert(0, str(root))
from actors.rig import COUNT, HEIGHTS, STRIDE

assets = root.parent / "assets"
source = assets / "Cast.blend"
data = (assets / "joints.bin").read_bytes()
record = COUNT * STRIDE + 4
assert len(data) == record * len(HEIGHTS)
with bpy.data.libraries.load(str(source)) as (library, destination):
    destination.objects = [
        ob for ob in library.objects if ob.startswith(("Rig /", "Shell /"))
    ]
scene = bpy.data.scenes.new("Cast integrity")
for ob in destination.objects:
    scene.collection.objects.link(ob)
actors = [ob for ob in destination.objects if ob.type == "ARMATURE"]
assert len(actors) == sum(data[i * record] > 0 for i in range(len(HEIGHTS)))
for actor in actors:
    i = actor["overslop_actor"]
    assert len(actor.children) == 1
    mesh = actor.children[0]
    assert mesh.modifiers[0].object == actor and actor.animation_data.action
    assert len(actor.pose.bones) == data[i * record]
    assert abs(actor.scale.z - HEIGHTS[i]) < 0.0001
    for b in actor.pose.bones:
        idx = b["overslop_link"]
        offset = i * record + 4 + idx * STRIDE
        xyz = Vector(struct.unpack_from("<3f", data, offset + 4))
        assert (b.bone.head_local - xyz).length < 1e-5, (
            actor.name,
            b.name,
            xyz,
            b.bone.head_local,
        )
        parent = data[offset + 1]
        assert parent == (b.parent["overslop_link"] if b.parent else 255)
        assert mesh.vertex_groups[b.name].index == idx
    assert all(
        len(v.groups) == 1 and v.groups[0].weight == 1 for v in mesh.data.vertices
    )
before = {}
for frame in (1, 48, 115, 160, 174, 207):
    scene.frame_set(frame)
    dg = scene.view_layers[0].depsgraph
    for actor in actors:
        ob = actor.children[0].evaluated_get(dg)
        sample = [p.co.copy() for p in list(ob.data.vertices)[::17]]
        if frame == 1:
            before[actor.name] = sample
        else:
            assert (
                max(
                    (p - q).length
                    for p, q in zip(sample, before[actor.name], strict=True)
                )
                > 0.0001
            ), (actor.name, frame)
print(
    "validated",
    len(actors),
    "active skinned actors",
    sum(len(b.pose.bones) for b in actors),
    "named bone transforms",
)
