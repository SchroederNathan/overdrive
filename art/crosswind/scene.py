"""Build the editable source and GLB in a dedicated Blender background session."""

from pathlib import Path
import math
import sys
import bpy
from mathutils import Vector

folder = Path(__file__).resolve().parent
sys.path.insert(0, str(folder))
for module in ("form", "garden", "harbor", "festival", "monument", "bake"):
    sys.modules.pop(module, None)
from bake import build, root

dest = root / "target/crosswind"
dest.mkdir(exist_ok=True, parents=True)
bpy.ops.wm.read_homefile(use_empty=True, use_factory_startup=True)
scene = bpy.context.scene
scene.name = "CROSSWIND   /   Sun festival"
surface = bpy.data.materials.new("Harbor glaze")
surface.use_nodes = True
tree = surface.node_tree
color = tree.nodes.new("ShaderNodeVertexColor")
color.layer_name = "Pigment"
color.location = (-500, 250)
tree.links.new(
    color.outputs["Color"], tree.nodes.get("Principled BSDF").inputs["Base Color"]
)
surface.use_backface_culling = False
parts = build()
groups = {}
for part in parts:
    mesh = bpy.data.meshes.new(part.name)
    pts = [(x / 128, y / 128, z / 128) for x, y, z, _, _ in part.vertices]
    faces = [part.index[i : i + 3] for i in range(0, len(part.index), 3)]
    mesh.from_pydata(pts, [], faces)
    mesh.update()
    mesh.materials.append(surface)
    paint = mesh.color_attributes.new(name="Pigment", type="BYTE_COLOR", domain="POINT")
    for row, (_, _, _, _, c) in zip(paint.data, part.vertices):
        row.color_srgb = [(c >> k & 255) / 255 for k in (16, 8, 0)] + [1.0]
    attr = mesh.attributes.new("Finish", "INT", "POINT")
    attr.data.foreach_set("value", [v[3] for v in part.vertices])
    mesh.color_attributes.active_color = paint
    label = part.name.split(" • ")[0]
    if label.startswith("Quay "):
        label = "Collision landmarks"
    if label not in groups:
        collection = bpy.data.collections.new(label)
        groups[label] = collection
        scene.collection.children.link(collection)
    for i, (x, y, z, yaw, scale) in enumerate(part.copies):
        ob = bpy.data.objects.new(part.name, mesh)
        ob.location = (x, y, z)
        ob.rotation_euler.z = yaw
        ob.scale = (scale, scale, scale)
        groups[label].objects.link(ob)
        if label == "Heliostat" and "petals" in part.name:
            for f in (1, 121, 241):
                ob.rotation_euler.y = (f - 1) * math.tau / 240
                ob.keyframe_insert(data_path="rotation_euler", index=1, frame=f)
        if label == "Harbor line":
            for f in (1, 121, 241):
                ob.location.y = 32 * math.sin((f - 1) * math.pi / 240)
                ob.keyframe_insert(data_path="location", index=1, frame=f)

scene.frame_end = 240
scene.render.fps = 30
scene.frame_set(1)
sun = bpy.data.lights.new("Late afternoon", "SUN")
sun.energy = 2.35
sun.angle = 0.081
light = bpy.data.objects.new("Late afternoon", sun)
light.rotation_euler = Vector((0.78, 0.54, -1.0)).to_track_quat("-Z", "Y").to_euler()
scene.collection.objects.link(light)
scene.world = bpy.data.worlds.new("Harbor sky")
scene.world.color = (0.46, 0.57, 0.78)
for name, eye, look, lens in [
    ("Clock", (-1, -16, 2.8), (0, 0, 5.75), 19),
    ("Market", (17, -10, 2.4), (20, 1, 2.6), 18),
    ("Quayside", (-21, 13, 5.6), (-10, 0, 4.9), 19),
    ("Plan", (0, 0, 89), (0, 0, 0), 25),
]:
    cam = bpy.data.cameras.new(name)
    ob = bpy.data.objects.new(name, cam)
    cam.lens = lens
    cam.clip_end = 360
    ob.location = eye
    ob.rotation_euler = (Vector(look) - Vector(eye)).to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(ob)
    if name == "Clock":
        scene.camera = ob
scene.render.resolution_x = 1600
scene.render.resolution_y = 900
bpy.ops.wm.save_as_mainfile(filepath=str(dest / "Crosswind.blend"), compress=True)
bpy.ops.export_scene.gltf(
    filepath=str(dest / "Crosswind.glb"),
    export_format="GLB",
    export_vertex_color="ACTIVE",
    export_animations=True,
    export_yup=True,
)
report = {
    "models": len(parts),
    "instances": sum(len(m.copies) for m in parts),
    "triangles": sum(len(m.index) * len(m.copies) // 3 for m in parts),
}
