"""Bake either set of four couriers in an empty Blender process.

    blender --background --factory-startup --python art/couriers/bake.py
    blender --background --factory-startup --python art/couriers/bake.py -- --racers

The same script runs in the Blender MCP background session via runpy.run_path.
The asset uses rigid joint weights, identical in Blender and in the GPU palette.
"""
from pathlib import Path
import math
import struct
import sys
import bpy
from mathutils import Matrix, Vector

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
ASSETS=ROOT/'assets'
sys.path.insert(0,str(HERE))
import design

def make(name,data,collection=None):
    obj=bpy.data.objects.new(name,data)
    (collection or bpy.context.scene.collection).objects.link(obj)
    return obj

def material(name,color,emission=0):
    mat=bpy.data.materials.new(name)
    def linear(x):
        x=x/255.
        return x/12.92 if x<=.04045 else ((x+.055)/1.055)**2.4
    rgba=(*map(linear,bytes.fromhex(color)),1.)
    mat.diffuse_color=rgba
    if not mat.use_nodes:
        mat.use_nodes=True
    bsdf=mat.node_tree.nodes.get('Principled BSDF')
    bsdf.inputs['Base Color'].default_value=rgba
    bsdf.inputs['Roughness'].default_value=.48
    if emission:
        bsdf.inputs['Emission Color'].default_value=rgba
        bsdf.inputs['Emission Strength'].default_value=emission
    return mat

def rig(name,surface,x):
    group=bpy.data.collections.new(name)
    bpy.context.scene.collection.children.link(group)
    mesh=bpy.data.meshes.new(name+' | Flight suit')
    mesh.from_pydata(surface.points,[],surface.faces)
    mesh.update()
    assert not mesh.validate(verbose=True), 'invalid geometry; fix: inspect Blender mesh validation'
    for paint,color in surface.palette.items():
        mesh.materials.append(material(name+' | '+paint,color,{'gleam':.8,'light':2.}.get(paint,0)))
    mesh.polygons.foreach_set("material_index",surface.pigments)
    # Save a mostly smooth body with faceted trim.
    for p in mesh.polygons:
        p.use_smooth=len(p.vertices)==4
    model=make(name+' | Mesh',mesh,group)
    bones=bpy.data.armatures.new(name+' | Joints')
    arm=make(name+' | Runner',bones,group)
    arm.location=(x,0,0)
    bones.display_type='STICK'
    bpy.context.view_layer.objects.active=arm
    arm.select_set(True)
    bpy.ops.object.mode_set(mode='EDIT')
    joints=[]
    for label,parent,base,end in design.skeleton():
        bone=bones.edit_bones.new(label)
        bone.head, bone.tail=base,end
        if parent>=0:
            bone.parent=joints[parent]
        joints.append(bone)
    bpy.ops.object.mode_set(mode='OBJECT')
    for j,(label,*_) in enumerate(design.skeleton()):
        ids=[i for i,b in enumerate(surface.groups) if j==b]
        assert ids, 'empty joint; fix: attach the corresponding suit part'
        model.vertex_groups.new(name=label).add(ids,1.,'REPLACE')
    model.parent=arm
    deform=model.modifiers.new('Exact | Joint palette','ARMATURE')
    deform.object=arm
    arm.select_set(False)
    return arm,surface.bake(mesh)

def run_loop(arm):
    """Key both legs from ankle targets, preserving the rig's segment lengths."""
    bones = arm.pose.bones

    def tilt(name, angle):
        bone = bones[name]
        basis = bone.bone.matrix_local.to_3x3()
        bone.rotation_quaternion = (basis.inverted() @ Matrix.Rotation(angle, 3, 'X') @ basis).to_quaternion()
        bone.keyframe_insert(data_path='rotation_quaternion', frame=frame, group=name)

    def elevation(segment):
        return math.atan2(segment.y, -segment.z)

    # Each triangle uses the unchanged lengths on either side of the knee.
    def reach(a, b, d):
        cosine = (a*a + d*d - b*b) / (2*a*d)
        return math.acos(max(-1, min(1, cosine)))

    for frame in range(1, 26):
        phase = (frame - 1) * math.tau / 24
        beat, cycle = math.sin(phase), math.cos(phase)
        hip = bones['Pelvis']
        hip.location.y = -.068 - .027 * math.cos(2 * phase)
        hip.keyframe_insert(data_path='location', frame=frame, group='Pelvis')
        tilt('Harness', -.2 + .024 * math.cos(2 * phase))
        tilt('Helmet', .18 - .02 * math.cos(2 * phase))
        for sign, side in ((-1, 'L'), (1, 'R')):
            step = sign * beat
            lift = max(0, (sign * cycle + .29) / 1.29) ** 1.55
            thigh, shin, boot = ('Thigh.' + side, 'Shin.' + side, 'Boot.' + side)
            a, b, c = (bones[key].bone.head_local for key in (thigh, shin, boot))
            top, lower = b - a, c - b
            u, v = math.hypot(top.y, top.z), math.hypot(lower.y, lower.z)
            forward = .31 * step - .16 * lift
            down = a.z + hip.location.y - c.z - .002 - .33 * lift
            distance = min(math.hypot(forward, down), u + v - .0001)
            line = math.atan2(forward, down)
            upper = line + reach(u, v, distance) - elevation(top)
            calf = line - reach(v, u, distance) - elevation(lower)
            tilt(thigh, upper)
            tilt(shin, calf - upper)
            tilt(boot, -.56 * lift - calf)
            tilt('Upper arm.' + side, -.23 - .61 * step)
            tilt('Forearm.' + side, 1.23 - .28 * step)
            tilt('Scarf.' + side, -.53 + .16 * sign * cycle)
            tilt('Tail.' + side, -.23 + .24 * step)
    arm.animation_data.action.name=arm.name.split(' |')[0]+' | Sprint'
    arm.animation_data.action.use_fake_user=True
    arm.animation_data.action=None
    for bone in arm.pose.bones:
        bone.matrix_basis=Matrix.Identity(4)

def studio(scene):
    scene.render.engine='CYCLES'
    scene.cycles.samples=12
    scene.cycles.use_denoising=True
    scene.render.resolution_x,scene.render.resolution_y=2160,1080
    scene.render.resolution_percentage=100
    scene.render.image_settings.file_format='PNG'
    scene.render.film_transparent=False
    scene.view_settings.view_transform='AgX'
    scene.view_settings.look='AgX - Medium High Contrast'
    scene.world=bpy.data.worlds.new('Pearl')
    scene.world.color=(.62,.7,.79)
    scene.render.fps=24
    scene.frame_start,scene.frame_end=1,24
    cam=make('Lookbook',bpy.data.cameras.new('Orthographic'))
    scene.camera=cam
    cam.data.type='ORTHO'
    cam.data.ortho_scale=4.40
    cam.location=(0,6,1.65)
    cam.rotation_euler=(Vector((0,0,.92))-cam.location).to_track_quat('-Z','Y').to_euler()
    for name,where,power,size,color in [
            ('Sun',(-3.,3.,4.5),320,3.,(1.,.85,.68)),
            ('Sea',(2.,1.2,2.),85,2.,(.67,.85,1.)),
            ('Sky',(1.,-2.4,3.2),480,2.,(.74,.9,1.))]:
        light=bpy.data.lights.new(name,'AREA')
        lamp=make(name,light)
        lamp.location=where
        light.shape='DISK'
        light.size=size
        light.energy=power
        light.color=color
        lamp.rotation_euler=(Vector((0,0,1))-Vector(where)).to_track_quat('-Z','Y').to_euler()
    bpy.ops.mesh.primitive_plane_add(size=200,location=(0,0,0))
    plane=bpy.context.object
    plane.name='Limestone'
    floor=material('Limestone','E5DBCD',.38)
    plane.data.materials.append(floor)

def bake(racers=False):
    stem='racers' if racers else 'couriers'
    studies=ROOT/'target'/stem
    lineup = ['Mint','Dune','Iris','Rook'] if racers else ['Sol','Tide','Gale','Ember']
    scene=bpy.context.scene
    if bpy.context.mode!='OBJECT':
        bpy.ops.object.mode_set(mode='OBJECT')
    bpy.ops.object.select_all(action='SELECT')
    bpy.ops.object.delete()
    for group in list(bpy.data.collections):
        bpy.data.collections.remove(group)
    for action in list(bpy.data.actions):
        bpy.data.actions.remove(action)
    bpy.data.orphans_purge(do_recursive=True)
    out=bytearray()
    stats={}
    arms=[]
    for i,name in enumerate(lineup):
        arm,data=rig(name,design.model(name),1.59-i*1.06)
        run_loop(arm)
        arms.append(arm)
        out.extend(data)
        n,t=struct.unpack_from('<II',data)
        stats[name]=dict(vertices=n,triangles=t,joints=len(arm.data.bones))
    pivots=b''.join(struct.pack('<3f',*a) for _,_,a,_ in design.skeleton())
    if racers:
        assert pivots == (ASSETS/'courier-rig.bin').read_bytes(), 'rig changed; fix: rebake the original courier skeleton first'
    else:
        (ASSETS/'courier-rig.bin').write_bytes(pivots)
    (ASSETS/(stem+'.bin')).write_bytes(out)
    studio(scene)
    studies.mkdir(parents=True,exist_ok=True)
    for side,angle in [('back',math.pi),('front',0.)]:
        for i,arm in enumerate(arms):
            arm.rotation_euler.z=angle+(.35 if i%2==0 else -.35)
        scene.render.filepath=str(studies/(side+'.png'))
        bpy.ops.render.render(write_still=True)
    # Leave each action attached so pressing Play after opening the scene
    # previews the same one-second stride exported with every mesh.
    for arm in arms:
        name=arm.name.split(' | ')[0]
        action=bpy.data.actions[name+' | Sprint']
        arm.animation_data.action=action
        arm.animation_data.action_slot=action.slots[0]
    scene.frame_set(8)
    scene.render.filepath=str(studies/'sprint.png')
    bpy.ops.render.render(write_still=True)
    scene.render.filepath='//../target/'+stem+'/'
    bpy.ops.object.select_all(action='DESELECT')
    bpy.context.view_layer.objects.active=arms[0]
    bpy.ops.wm.save_as_mainfile(filepath=str(ASSETS/(stem.title()+'.blend')),compress=True)
    return stats

if __name__=='__main__':
    report=bake('--racers' in sys.argv)
    print(report)
