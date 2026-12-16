"""Render the route guide and a harbor view in a dedicated Blender session."""

import bpy
import math
from pathlib import Path
from mathutils import Vector

root = Path(__file__).resolve().parents[2] / "target" / "crosswind"
bpy.ops.wm.open_mainfile(
    filepath=str(root / "Crosswind.blend"), load_ui=False, use_scripts=False
)
scene = bpy.context.scene
scene.render.engine = "CYCLES"
scene.cycles.samples = 10
scene.cycles.use_denoising = True
scene.cycles.max_bounces = 3
scene.view_settings.view_transform = "AgX"
scene.view_settings.look = "AgX - Medium High Contrast"
scene.world.use_nodes = True
sky = scene.world.node_tree.nodes.get("Background")
sky.inputs[0].default_value = (0.51, 0.73, 1.0, 1.0)
sky.inputs[1].default_value = 0.87
bpy.data.lights["Late afternoon"].energy = 4.0
scene.render.image_settings.file_format = "PNG"
scene.render.resolution_x = 1458
scene.render.resolution_y = 972
scene.render.resolution_percentage = 100
scene.frame_set(55)
cam = scene.camera = bpy.data.objects["Plan"]
cam.rotation_euler = (0, 0, math.pi / 2)
cam.data.type = "ORTHO"
cam.data.ortho_scale = 84
scene.render.filepath = str(root / "plan.png")
bpy.ops.render.render(write_still=True)
cam.data.type = "PERSP"
cam.data.lens = 27
cam.location = (-27, -31, 21)
cam.rotation_euler = (
    (Vector((0, 2, 5.7)) - cam.location).to_track_quat("-Z", "Y").to_euler()
)
scene.render.resolution_x = 1600
scene.render.resolution_y = 900
scene.frame_set(39)
scene.render.filepath = str(root / "harbor.png")
bpy.ops.render.render(write_still=True)
