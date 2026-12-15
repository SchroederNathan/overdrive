"""Bind-space shapes for the two sky couriers. Blender axes are +Y forward and +Z up."""
import math
import struct
from mathutils import Vector, Matrix

TAU = 2 * math.pi
X, Y, Z = (Vector(unit) for unit in ((1,0,0),(0,1,0),(0,0,1)))


class Surface:
    def __init__(self, palette):
        self.palette = palette
        self.points, self.faces, self.pigments, self.joints, self.groups = [], [], [], [], []
        self.joint = 0

    def vertices(self, points):
        start = len(self.points)
        self.points.extend(tuple(round(v,5) for v in p) for p in points)
        ids = range(start,len(self.points))
        self.groups.extend([self.joint]*len(ids))
        return list(ids)

    def face(self, indices, paint):
        self.faces.append(tuple(indices))
        self.pigments.append(list(self.palette).index(paint))
        self.joints.append(self.joint)

    def connect(self, rings, paint, caps=True):
        bands = paint if isinstance(paint,list) else [paint]*(len(rings)-1)
        for a,b,color in zip(rings,rings[1:],bands,strict=False):
            for j in range(len(a)):
                k=(j+1)%len(a)
                self.face((a[j],a[k],b[k],b[j]),color)
        if caps:
            self.face(rings[0][::-1],bands[0])
            self.face(rings[-1],bands[-1])

    def loft(self, center, levels, paint, sides=12, power=1, transform=None):
        """Superellipse sections with separate widths, depths and offsets."""
        def curve(v):
            return math.copysign(abs(v)**power,v)
        rings=[]
        for row in levels:
            z,rx,ry,*shift=row
            dy,dx=(shift+[0,0])[:2]
            points=[]
            for j in range(sides):
                a=(j+.5)*TAU/sides
                q=Vector((dx+rx*curve(math.cos(a)),dy+ry*curve(math.sin(a)),z))
                points.append(Vector(center)+(transform @ q if transform else q))
            rings.append(self.vertices(points))
        self.connect(rings,paint)

    def oval(self, center, size, paint, segments=10, rows=5, transform=None):
        a,b,c=size
        layers=[]
        for i in range(rows+1):
            phase=math.pi*(i/rows-.5)
            k=max(.12,math.cos(phase))
            layers.append((math.sin(phase)*c,k*a,k*b))
        self.loft(center,layers,paint,segments,transform=transform)

    def barrel(self, a, b, r, paint, sides=10, bevel=.16):
        a,b=Vector(a),Vector(b)
        axis=b-a
        orient=Z.rotation_difference(axis.normalized()).to_matrix()
        radius,tip=r if isinstance(r,tuple) else (r,r)
        lip=min(axis.length*.24,min(radius,tip)*bevel)
        self.loft(a,[(0,radius-lip,radius-lip),(lip,radius,radius),
                     (axis.length-lip,tip,tip),(axis.length,tip-lip,tip-lip)],
                  paint,sides,transform=orient)

    def box(self, center, size, paint, bevel=.009, transform=None):
        x,y,z=(v/2 for v in size)
        r=min(bevel,x*.7,y*.7,z*.7)
        rings=[]
        for h,u,v in [(-z,x-r,y-r),(-z+r,x,y),(z-r,x,y),(z,x-r,y-r)]:
            k=min(r,u*.65,v*.65)
            pts=[(u-k,v),(k-u,v),(-u,v-k),(-u,k-v),(k-u,-v),(u-k,-v),(u,k-v),(u,v-k)]
            coords=[Vector((a,b,h)) for a,b in pts]
            rings.append(self.vertices([Vector(center)+(transform @ q if transform else q) for q in coords]))
        self.connect(rings,paint)

    def strip(self, path, width, thickness, paint, axis=X):
        """Follow a 3D path with a flat bevelled ribbon. The width can taper."""
        rings=[]
        for i,p in enumerate(path):
            t=(Vector(path[min(i+1,len(path)-1)])-Vector(path[max(i-1,0)])).normalized()
            norm=t.cross(axis).normalized()
            across=norm.cross(t).normalized()
            half=(width[i] if isinstance(width,list) else width)*.5
            up=norm*(thickness*.5)
            side=across*half
            p=Vector(p)
            rings.append(self.vertices((p-side-up,p+side-up,p+side+up,p-side+up)))
        self.connect(rings,paint)

    def window(self, rows, paint, arc=1.12, n=12):
        """Panel following the curved helmet. Each edge can bend over the cheeks."""
        rings=[]
        for z,rx,ry,bend,y in rows:
            points=[]
            for i in range(n+1):
                t=i/n*2-1
                points.append((math.sin(t*arc)*rx, math.cos(t*arc)*ry+y, z+bend*t*t))
            rings.append(self.vertices(points))
        for low,high in zip(rings,rings[1:]):
            for j in range(n):
                self.face([low[j],high[j],high[j+1],low[j+1]],paint)

    def bake(self, mesh):
        mesh.calc_loop_triangles()
        buf=bytearray(struct.pack('<II',len(mesh.vertices),len(mesh.loop_triangles)))
        for v in mesh.vertices:
            buf.extend(struct.pack('<3f3bx',*v.co,*(round(127*n) for n in v.normal)))
        for t in mesh.loop_triangles:
            color=list(self.palette.values())[t.material_index]
            buf.extend(struct.pack('<HHH3sB',*t.vertices,bytes.fromhex(color),self.joints[t.polygon_index]))
        return buf


def angle(axis,v):
    return Matrix.Rotation(v,3,axis)
