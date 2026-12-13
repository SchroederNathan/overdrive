"""Assemble the encounter cast and save the live armatures alongside the mesh library."""

import bpy
import frontier as kit

from . import air, carrier, crew, king, swarm, titans
from .rig import COUNT, STRIDE


def bake():
    scene = bpy.data.scenes.new("OVERSLOP • The reclamation crew")
    scene.display.shading.color_type = "MATERIAL"
    scene.render.fps = 60
    scene.frame_start = 1
    scene.frame_end = 401
    for n, label in [
        (1, "Idle"),
        (31, "Pursue"),
        (111, "Tell"),
        (169, "Strike"),
        (201, "Recover"),
        (220, "Titans • second tell"),
        (278, "Titans • second release"),
        (321, "Titans • arrival"),
    ]:
        scene.timeline_markers.new(label, frame=n)
    actors = {}
    actions = [bytes(4 + COUNT * STRIDE)] * 15
    for construct in (
        air.bee,
        air.swallow,
        air.manta,
        air.roller,
        swarm.hermit,
        swarm.hunter,
        swarm.coil,
        swarm.heron,
        crew.welder,
        crew.warden,
        crew.hare,
        carrier.kiln,
        titans.goliath,
        titans.breaker,
        king.eclipse,
    ):
        rig = construct()
        actors[rig.kind], actions[rig.kind] = rig.export(scene)
    scene.frame_set(1)
    scene.view_layers[0].update()
    bpy.data.libraries.write(str(kit.OUT / "Cast.blend"), {scene}, compress=True)
    (kit.OUT / "joints.bin").write_bytes(b"".join(actions))
    return actors
