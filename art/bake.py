"""Bake local meshes and affine palettes for the custom Exact3 producer."""
import struct
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
for module in ('forms','prop','hands','rig','yard'):
    sys.modules.pop(module,None)
from forms import *
import rig
import yard

OUT=HERE.parent/'assets'
SCENE=bpy.context.scene


def target():
    # A ceramic floating bullseye, with bracket fins and a luminous thrust ring.
    base=attach('Hover mark',None)
    base['slot']=-1
    for y,r,c in [(0,.705,INK),(-.076,.662,'E84F32'),(-.14,.539,CREAM),
                  (-.18,.441,'EF4933'),(-.22,.275,CREAM),(-.25,.189,'EB382D')]:
        pipe(base,(0,y,0),(0,y+.134,0),r,c,36,.016,.009)
    for s in (-1,1):
        box(base,(s*.729,.03,0),(.17,.34,.49),INK,.055,.015)
        box(base,(s*.751,-.13,0),(.106,.073,.31),SHELL,.03,.005)
        box(base,(s*.894,.054,.1),(.195,.26,.55),GRAPHITE,.04,.011,rot(y=s*17))
        box(base,(s*.924,-.078,.16),(.107,.018,.27),CYAN,0,0,rot(y=s*17))
    pipe(base,(0,0,-.74),(0,0,-.58),.3,BLACK,12,.035,.01)
    pipe(base,(0,0,-.782),(0,0,-.74),.225,CYAN,16,0,0)
    return base


def geometry(name, objects):
    # A vertex retains both a shading normal and a continuous normal for the ink silhouette.
    table={}
    vertices=bytearray()
    indices=bytearray()
    vertex=struct.Struct('<12f')
    for obj in objects:
        if obj.type!='MESH': continue
        mesh=obj.data
        mesh.calc_loop_triangles()
        xform=obj.matrix_basis.copy()
        parent=obj.parent
        while parent and 'slot' not in parent:
            xform=parent.matrix_basis @ xform
            parent=parent.parent
        slot=parent['slot'] if parent else 0
        norm=xform.to_3x3().inverted().transposed()
        flip=xform.determinant()<0
        pts=[xform @ v.co for v in mesh.vertices]
        normals=[(norm @ v.normal).normalized() for v in mesh.vertices]
        colors=[m['color'] for m in mesh.materials]
        for tri in mesh.loop_triangles:
            face=(norm @ tri.normal).normalized()
            if face.length<.01: continue
            for i in reversed(tri.vertices) if flip else tri.vertices:
                smooth=normals[i]
                n=smooth if tri.use_smooth else face
                row=vertex.pack(*pts[i],slot,*n,colors[tri.material_index],*smooth,obj['line'])
                if row not in table:
                    table[row]=len(table)
                    vertices.extend(row)
                indices.extend(struct.pack('<I',table[row]))
    with (OUT/name).open('wb') as f:
        f.write(struct.pack('<I',len(vertices)))
        f.write(vertices)
        f.write(indices)
    print(name,len(vertices)//48,'vertices',len(indices)//12,'triangles')


def clips(actor, save):
    data=bytearray()
    scene=SCENE
    scene.timeline_markers.clear()
    scene.render.fps=60
    n=0
    prev={}
    for name,start,length in [('Ready',0,1),('Fire',0,8),('Reload',1,104),('Inspect',1,144),('Gloves',1,156)]:
        scene.timeline_markers.new(name,frame=n+1)
        for t in range(start,start+length):
            actor.act(name,t)
            n+=1
            for ob,m in actor.palette().items():
                data.extend(struct.pack('<12f',*(v for row in list(m)[:3] for v in row)))
                if save:
                    # Preserve quaternion hemisphere at the 180 degree crossing.
                    if ob in prev and ob.rotation_quaternion.dot(prev[ob])<0:
                        ob.rotation_quaternion.negate()
                    prev[ob]=ob.rotation_quaternion.copy()
                    for prop in ('location','rotation_quaternion','scale'):
                        ob.keyframe_insert(data_path=prop,frame=n)
    scene.frame_start=1
    scene.frame_end=n
    scene.frame_set(1)
    actor.act('Ready',0)
    (OUT/'poses.bin').write_bytes(data)
    print(n,'frames',len(actor.joints),'joints')


def run(save=False,level=True):
    # Only the disposable factory-startup scene passed to this script is used.
    scene=SCENE
    bpy.data.batch_remove(ids=list(scene.objects))
    bpy.data.orphans_purge(do_recursive=True)
    actor=rig.Rig()
    clips(actor,save)
    geometry('arms.bin',list(scene.objects))
    if level:
        base=target()
        geometry('target.bin',base.children_recursive)
        bpy.data.batch_remove(ids=[*base.children_recursive,base])
        yard.build()
        geometry('yard.bin',[obj for obj in scene.objects if not obj.parent])
    if save:
        # Keep the first-person file self-contained and easy to edit.
        bpy.data.batch_remove(ids=[ob for ob in scene.objects if ob.type=='MESH' and not ob.parent])
        camera=bpy.data.cameras.new('Viewmodel')
        camera.lens=20
        camera.clip_start=.1
        scene.camera=attach('FPS',None,camera,(0,0,0),rot(90))
        scene.render.engine='BLENDER_WORKBENCH'
        scene.render.resolution_x,scene.render.resolution_y=1920,1080
        scene.render.resolution_percentage=100
        scene.view_settings.view_transform='Standard'
        for area in bpy.context.screen.areas:
            if area.type=='VIEW_3D':
                space=area.spaces.active
                space.region_3d.view_perspective='CAMERA'
                space.overlay.show_overlays=False
                space.shading.color_type='MATERIAL'
                space.shading.light='STUDIO'
        scene.display.shading.color_type='MATERIAL'
        scene.display.shading.show_object_outline=True
        scene.display.shading.show_cavity=True
        bpy.ops.wm.save_as_mainfile(filepath=str(OUT/'Yellowjacket.blend'),compress=True)


if __name__=='__main__':
    run(save=True)
