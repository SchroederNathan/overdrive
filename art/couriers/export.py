"""Export a standalone mesh, skeleton and one complete sprint loop per courier."""
import math
from pathlib import Path
import bpy
from mathutils import Matrix

root = Path(__file__).resolve().parents[2]
source=Path(bpy.data.filepath).resolve()
racers=source==(root / 'assets/Racers.blend').resolve()
if not racers and source != (root / 'assets/Couriers.blend').resolve():
    raise RuntimeError('missing rig scene; fix: open assets/Couriers.blend or assets/Racers.blend before running the exporter')

out = root / ('target/crosswind/players' if racers else 'target/squad/results')
out.mkdir(parents=True, exist_ok=True)
scene = bpy.context.scene
# The last key repeats the first. Keep it so the glTF loop lasts one second.
scene.frame_end = 25
for name in (('Mint','Dune','Iris','Rook') if racers else ('Sol', 'Tide', 'Gale', 'Ember')):
    arm = bpy.data.objects[name + ' | Runner']
    mesh = bpy.data.objects[name + ' | Mesh']
    action = bpy.data.actions[name + ' | Sprint']
    bpy.ops.object.select_all(action='DESELECT')
    bpy.context.view_layer.objects.active = arm
    arm.select_set(True)
    mesh.select_set(True)
    arm.animation_data.action = action
    arm.animation_data.action_slot = action.slots[0]
    arm.location.x = 0
    # Bake the forward axis into both rest data blocks. An animated pelvis
    # takes the armature's place at the root of the exported skeleton.
    arm.rotation_euler.z = 0
    turn = Matrix.Rotation(math.pi, 4, 'Z')
    mesh.data.transform(turn)
    arm.data.transform(turn)
    scene.frame_set(1)
    result = bpy.ops.export_scene.gltf(
        filepath=str(out / (name + '.glb')),
        export_format='GLB', use_selection=True, export_animation_mode='ACTIVE_ACTIONS',
        export_rest_position_armature=True, export_frame_range=True,
        export_force_sampling=True, export_yup=True, export_anim_slide_to_zero=True,
        export_armature_object_remove=True,
        export_nla_strips_merged_animation_name='Sprint',
    )
    assert 'FINISHED' in result, 'export failed; fix: enable Blender’s glTF exporter'
