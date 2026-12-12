"""Camera-space acting and hand contacts. Poses are baked at the game's 60 Hz."""
from forms import *
import prop
import hands


def ease(t, start, end):
    u=max(0,min(1,(t-start)/(end-start)))
    return u*u*(3-2*u)


def spline(t, keys):
    # Nonuniform Hermite tangents keep acceleration continuous through passing poses.
    i=sum(k[0]<=t for k in keys)-1
    if i<0 or i==len(keys)-1: return list(keys[max(i,0)][1:])
    a,b=keys[i:i+2]
    prev=keys[max(i-1,0)]
    nxt=keys[min(i+2,len(keys)-1)]
    d=b[0]-a[0]
    u=(t-a[0])/d
    result=[]
    for j in range(1,len(a)):
        va=(b[j]-prev[j])*d/(b[0]-prev[0]) if (a[j]-prev[j])*(b[j]-a[j])>0 else 0
        vb=(nxt[j]-a[j])*d/(nxt[0]-a[0]) if (b[j]-a[j])*(nxt[j]-b[j])>0 else 0
        result.append(a[j]+(b[j]-a[j])*u*u*(3-2*u)+u*(1-u)*((1-u)*va-u*vb))
    return result


def pose(x,y,z,rx=0,ry=0,rz=0):
    return M.LocRotScale(V((x,y,z)),rot(rx,ry,rz),None)


def mix(a,b,t):
    return a.lerp(b,t)


def orient_arm(wrist,elbow):
    axis=(elbow-wrist).normalized()
    x=V((0,-.43,1)).cross(axis).normalized()
    y=axis.cross(x)
    return M.LocRotScale(wrist,M((x,y,axis)).transposed().to_quaternion(),None)


REST=(10.75,40,-7.7,4.1,-7.4,14.5)
RELOAD=[
    (1,*REST),(6,11,43,-9.2,1,-8,13),(17,10,46,2.5,13,34,34),
    (23,9,45,4.5,11,43,37),(27,8.1,44,3,10,46,38),
    (32,10.5,46,6.8,15,47,36),(43,11.2,46,4.5,11,39,34),
    (59,9,46.5,5.8,13,47,38),(66,8.8,45,5.4,11,46,37),
    (71,9.5,46,6.2,10,44,37),(74,11.5,47,8.5,11,41,37),
    (79,10,45,5.1,8,37,34),(87,8,44,1,4,17,30),
    (94,9,44,-9.55,2,-7,16),(100,10,44,-7.6,5.9,-5.5,15),(104,*REST)]
INSPECT=[
    (1,*REST),(9,10,42,-8,1,-12,18),(24,2,43,2,12,12,68),
    (35,1,41,2.6,9,6,79),(62,.6,40,2.85,5,-4,84),
    (80,0,39,2.2,8,-20,76),(98,-.6,40,3,10,-31,69),
    (115,2,42,1,12,-12,63),(131,11,44,-10.5,-1,-6,12),
    (138,10,44,-7.45,6,-5,15),(144,*REST)]
# One cassette exits below the camera. Its replacement enters along a different arc.
SWAP=[(25,0,0,0,0,0,0),(29,0,0,-4,0,0,0),(34,-1,0,-15,0,0,0),
      (39,-5,0,-28,3,8,4),(45,-12,1,-43,8,10,16),(49,-17,2,-41,12,9,18),
      (56,-8,-1,-22,9,4,13),(62,-2,-.5,-14,5,1,6),
      (66,0,0,-10.7,0,0,0),(69,0,0,-8.9,0,0,0),
      (72,0,0,.52,0,0,0),(75,0,0,0,0,0,0)]
# These hand anchors use the same local basis as the fingers, not a screen-space offset.
SUPPORT=M(((0,1,0,-4.25),(0,0,1,12.47),(1,0,0,-6.31),(0,0,0,1))) @ pose(0,0,0,-15,0,-1)
HOLD=pose(-4.21,-2.42,-2.55,0,0,2)
MAG=pose(0,-1.08,-21.88)


class Rig:
    def joint(self,name,parent=None):
        o=attach(name,parent)
        o['slot']=len(self.joints)+1
        self.joints.append(o)
        return o

    def __init__(self):
        self.joints=[]
        self.prop=self.joint('01 • Yellowjacket')
        self.mag=self.joint('02 • Cassette')
        self.key=self.joint('03 • Button',self.prop)
        prop.build(self.prop,self.mag,self.key)
        self.left=self.joint('L • Support')
        self.right=self.joint('R • Hold')
        self.L=hands.hand(self.left,self.joint,1)
        self.R=hands.hand(self.right,self.joint,-1)
        self.la=self.joint('L • Sleeve')
        self.ra=self.joint('R • Sleeve')
        hands.sleeve(self.la,True)
        hands.sleeve(self.ra,False)
        self.flash=self.joint('Spark',self.prop)
        self.flash.location=(0,25,0)
        for i in range(2):
            for j in range(9):
                a=j*tau/9+.1*i
                d=V((cos(a),.35,sin(a)))
                w=V((-sin(a),0,cos(a)))
                length=(13 if j%3==0 else 6+j%4)*(1-i*.4)
                base=V((0,2-i,0))
                shape(self.flash,'Pulse',[base,base+d*2+w*(2.8-i),base+d*length,
                      base+d*2-w*(2.8-i),base+V((0,10,0))],[(0,1,2),(0,2,3),(1,2,4),(2,3,4)],
                      'FFFCE6' if i else 'FFAB27',ink=0)
        orb(self.flash,(0,1,0),(3,4,3),'FFFEEE',0)

    def fingers(self,phase,openness,pull):
        for side,(fingers,base,tip) in [(1,self.L),(-1,self.R)]:
            for i,chain in enumerate(fingers):
                angles=[9,61,63]
                if side==-1:
                    angles=[4,29+pull*20,53] if not i else [26,58,40]
                else:
                    # Start below the shell, curl around its right edge, fan into a loose hand.
                    angles=[a*phase+b*(1-phase) for a,b in zip([16,65,59],[2,31,59])]
                    angles=[a*(1-openness)+b*openness for a,b in zip(angles,[-8+i*3,22+i*6,11+i*4])]
                for j,(obj,angle) in enumerate(zip(chain,angles)):
                    spread=((1.5-i)*7*openness if side==1 else 0)
                    lift=(spread if not j else 0) + (3 if side==-1 and not i else 0)
                    obj.rotation_quaternion=rot(x=lift,z=-side*angle)
            if side==1:
                base.rotation_quaternion=rot(8+phase*4,0,-65-phase*21+openness*43)
                tip.rotation_quaternion=rot(-6,0,-23+phase*56+openness*10)
            else:
                base.rotation_quaternion=rot(8,0,97)
                tip.rotation_quaternion=rot(1,0,-70)

    def act(self,clip,t):
        pull=opening=grip=0
        jack=pose(*REST)
        cassette=MAG
        if clip=='Fire':
            kick=[.69,1,.77,.38,.04,-.08,-.04,0][t]
            pull=max(kick,0)
            jack=pose(0,-2.9*kick,.64*kick,0,1.1*kick,-.52*kick) @ jack @ pose(0,0,0,4.3*kick)
        elif clip=='Inspect':
            jack=pose(*spline(t,INSPECT))
        elif clip=='Reload':
            jack=pose(*spline(t,RELOAD))
            cassette=MAG @ pose(*spline(t,SWAP))
            grip=ease(t,7,22)*(1-ease(t,78,93))
            opening=ease(t,3,11)*(1-ease(t,16,25))+ease(t,74,79)*(1-ease(t,86,96))
        jack=jack @ M.Scale(.825,4)
        left=jack @ mix(SUPPORT, cassette @ HOLD,grip)
        if clip=='Reload':
            # Ease clear of the exposed edge on each transfer, keeping firm contact in between.
            lift=4*grip*(1-grip)
            left=jack @ pose(-6*lift,1.5*lift,-5*lift) @ jack.inverted() @ left
        if clip=='Inspect':
            free=ease(t,6,25)*(1-ease(t,104,130))
            opening=.86*free
            extra=spline(t,[(1,-13,40,-14,12,-24,4),(30,-21,40,-15,10,-23,-32),
                            (61,-23,36,-15,24,-9,-23),(93,-20,38,-13,17,-27,-14),
                            (109,-19,39,-12,9,-21,-25),(130,-10,43,-14,2,-15,-16)])
            left=mix(left,pose(*extra) @ M.Scale(.825,4),free)
        left=left @ M.Scale(1.245,4)
        right=jack @ pose(4.68,-3.11,-10.13,0,0,4) @ M.Scale(1.35,4)
        self.prop.matrix_basis=jack
        self.key.location=(0,-pull*4.3,0)
        self.mag.matrix_basis=jack @ cassette
        self.right.matrix_basis=right
        self.left.matrix_basis=left
        for arm,hand,elbow in [(self.la,left,(-30,5,-23)),(self.ra,right,(33,6,-23))]:
            wrist=hand @ V((0,-5.4,0))
            arm.matrix_basis=orient_arm(wrist,V(elbow))
        self.fingers(grip,opening,pull)
        s=[1,.77,.24][t] if clip=='Fire' and t<3 else .00001
        self.flash.scale=(s,s,s)
        self.flash.rotation_quaternion=rot(y=t*24 if s>.1 else 0)

    def palette(self):
        matrices={}
        for o in self.joints:
            m=o.matrix_basis
            if o.parent: m=matrices[o.parent] @ m
            matrices[o]=m
        return matrices
