"""Render the route guide and a harbor view in a dedicated Blender session."""

import bpy
import math
import sys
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


def plates():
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


def crane(frames=range(1, 151), preview=False):
    """A five second, 30 Hz crane shot over the opening of the match."""
    folder = root / ("proof" if preview else "crane")
    folder.mkdir(exist_ok=True)
    cam = scene.camera = bpy.data.objects["Clock"]
    cam.data.lens = 27
    scene.render.use_persistent_data = True
    scene.render.threads_mode = "FIXED"
    scene.render.threads = 8
    scene.render.resolution_x = 1600
    scene.render.resolution_y = 900
    scene.render.resolution_percentage = 40 if preview else 100
    scene.cycles.samples = 4 if preview else 12
    scene.cycles.use_animated_seed = False
    for frame in frames:
        path = folder / f"{frame:04}.png"
        t = (frame - 1) / 149
        t = 0.48 * t + 0.52 * t * t * (3 - 2 * t)
        scene.frame_set(frame + 12)
        distance = 41 - 28 * t
        angle = -0.76 + 1.03 * t
        cam.location = (
            distance * math.sin(angle),
            -distance * math.cos(angle),
            21 - 14 * t,
        )
        focus = Vector((0, 2 * (1 - t), 5.2 + t * 3.65))
        cam.rotation_euler = (focus - cam.location).to_track_quat("-Z", "Y").to_euler()
        scene.render.filepath = str(path)
        bpy.ops.render.render(write_still=True)


if __name__ == "__main__":
    if "--crane" in sys.argv:
        crane()
    else:
        plates()
