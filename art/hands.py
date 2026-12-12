"""First-person hands, articulated along the finger joints. +X points into the palm."""
from forms import *
import math


def oval(y,x,z,w,h,n=16):
    return [(x+w*cos(i*tau/n),y,z+h*sin(i*tau/n)) for i in range(n)]


def hand(root, joint, side):
    # The back of the glove forms one tapered surface over the metacarpals.
    p = attach('Glove',root)
    p.scale.x=side
    loops=[(-6.3,0,-.2,1.83,2.64),(-4.6,0,-.1,2.03,2.85),(-2.45,.22,0,2.27,3.36),
           (.3,.15,0,2.24,3.94),(2.6,0,.06,1.86,4.04),(4,0,.22,1.45,3.64),(4.55,.1,.23,1.12,3.22)]
    loft(p,'Palm',[oval(*r) for r in loops],BLACK,.092)
    orb(p,(1.11,-1.15,1.56),(1.44,3.81,2.24),LEATHER,.048,rot(x=24),'Thenar')
    orb(p,(1.16,-.1,-1.65),(1.0,3.71,1.77),LEATHER,.045,rot(x=-10),'Palm reinforcement')
    # Binding and stitched cream knuckle protector, inset finger pads.
    for start,end,c,rad in [(-5.99,-3.31,INK,1.07),(-5.64,-3.58,CREAM,1.10),(-3.72,-3.39,SHELL,1.12)]:
        loft(p,'Binding',[oval(y,0,0,rad*2.01,rad*2.92) for y in (start,end)],c,.054)
    for z in [-2.1,2.1]:
        stroke(p,[(-1.72,-3.48,z),(-1.91,-1.2,z*1.12),(-1.76,1.7,z*1.32),(-1.18,3.0,z*1.53)],.123,SHELL,.028)
    box(p,(-1.94,.44,.07),(.86,3.12,5.72),INK,.43,.07)
    box(p,(-2.16,.52,.09),(.72,2.98,5.52),SHELL,.33,.035)
    box(p,(-2.37,.56,.14),(.67,2.47,5.25),CREAM,.36,.03)
    for z in (-1.75,-.55,.7,1.91):
        box(p,(-2.64,1.12,z),(.58,1.57,1.09),'F7EBD1',.28,.038,rot(z=-5))
    box(p,(-2.08,-2.14,.06),(.43,1.49,4.86),INK,.19,.025)
    box(p,(-2.26,-2.1,.06),(.31,1.18,4.64),'CDBDA8',.145,.023)
    for j in range(7):
        box(p,(-2.43,-2.11,-1.8+j*.6),(.07,.64,.069),LEATHER,0,0,rot(x=25))
    # Each digit is a three-piece taper. The last piece rounds over the nail bed.
    fingers=[]
    for i,(z,start,length,rad) in enumerate(((3,2.82,1,.98),(1.06,3.11,1.06,1),
                                             (-.88,2.9,.987,.955),(-2.63,2.37,.843,.871))):
        parent=root
        chain=[]
        for j,size in enumerate((3.24,2.43,2.04)):
            seg=joint(('Left' if side==1 else 'Right')+f' / {i+1}.{j+1}',parent)
            seg.location=(.12*side,start,z) if j==0 else (0,prev,0)
            L=size*length
            R=rad*(1-j*.105)
            if j==0:
                loft(seg,'Fingerless',[oval(t*L,0,0,R*w,R*w*.96,12) for t,w in
                     [(-.25,.84),(.06,1.09),(.54,1),(.73,.94)]],GRAPHITE,.056)
                loft(seg,'Welt',[oval(t*L,0,0,R*w,R*w,12) for t,w in [(.57,1.02),(.76,1.01),(.8,.94)]],INK,.038)
                box(seg,(-side*1.26*R,.26*L,0),(.78,L*.75,R*1.46),BLACK,.18,.046)
                box(seg,(-side*1.66*R,.27*L,0),(.31,L*.55,R*.84),SHELL,.135,.021)
                orb(seg,(0,.89*L,0),(R*.9,.46*L,R*.88),SKIN,.035)
            else:
                profile=([(-.28,.55),(-.1,.94),(.18,1.04),(.59,.95),(.85,.91),(1.15,.8),(1.28,.44)]
                         if j==1 else [(-.25,.63),(.09,1.05),(.61,1),(.81,.92),(.993,.67),(1.08,.31)])
                loft(seg,'Knuckle' if j==1 else 'Finger tip',[oval(t*L,0,0,w*R,w*R*.94,12) for t,w in profile],SKIN,.047)
                for yy in (.16,.33) if j==1 else (.175,):
                    stroke(seg,[(-side*R*.82,yy*L,-.46*R),(-side*R*1.05,yy*L+.06,0),
                                (-side*R*.87,yy*L,.4*R)],.036,SEAM)
                if j==2:
                    orb(seg,(-side*.94*R,.622*L,0),(.116,.316*L,.65*R),NAIL,.026,rot(z=-side*8),'Nail')
            chain.append(seg)
            parent=seg
            prev=L
        fingers.append(chain)
    thenar=joint('Thumb base',root)
    thenar.location=(side*.16,-2.21,2.18)
    skin=attach('Thumb pad',thenar)
    skin.scale.x=side
    loft(skin,'Thumb wrap',[oval(y,0,0,w,w,14) for y,w in [(-.8,1.19),(.1,1.77),(2.65,1.48),(4.21,1.27)]],BLACK,.083)
    box(skin,(-1.31,2.33,.26),(.63,2.34,1.76),SHELL,.3,.04,rot(z=-8))
    loft(skin,'Thumb welt',[oval(y,0,0,w,w) for y,w in [(3.51,1.46),(4.22,1.37)]],INK,.035)
    loft(skin,'Thumb',[oval(y,0,0,w,w*.91) for y,w in [(3.74,1.21),(4.29,1.25),(5.18,1.22),(5.9,1.13)]],SKIN,.057)
    thumb=joint('Thumb tip',thenar)
    thumb.location=(0,5.45,0)
    loft(thumb,'Thumb end',[oval(y,0,0,w,w*.921) for y,w in [(-.61,.9),(.32,1.23),(1.74,1.14),(2.51,1.02),(2.89,.69),(3.04,.35)]],SKIN,.055)
    orb(thumb,(-1.038,1.74,.27),(.205,1.02,.75),NAIL,.032,rot(y=14,z=-4),'Thumbnail')
    for j in (.35,.57):
        stroke(thumb,[(-.87,j,-.65),(-1.22,j+.09,0),(-.95,j,.64)],.045,SEAM)
    return fingers,thenar,thumb


def sleeve(root,watch):
    # Local Z runs from wrist to elbow. The fabric pinches between alternating folds.
    pipe(root,(0,0,-2.75),(0,0,.2),(2.79,3.08),BLACK,22,.23,.05)
    pipe(root,(0,0,.2),(0,0,3.6),(2.98,3.48),SKIN,22,.23,.065)
    pipe(root,(0,0,-1.8),(0,0,.63),3.12,INK,24,.19,.065)
    pipe(root,(0,0,-1.52),(0,0,.34),3.22,GRAPHITE,24,.09,.04)
    pipe(root,(0,0,-.06),(0,0,.28),3.28,SHELL,24,.05,.025)
    for i in range(6):
        a=i*tau/6
        box(root,(3.14*cos(a),3.14*sin(a),-.72),(.42,2.48,1.27),CREAM,.17,.045,rot(z=i*60))
    pipe(root,(0,0,1.62),(0,0,6.6),(3.41,4.27),BLACK,28,.24,.075)
    for i in range(32):
        a=i*tau/32
        pipe(root,(3.39*cos(a),3.39*sin(a),2),(4.16*cos(a),4.16*sin(a),6.13),.154,GRAPHITE,6,0,.027)
    pipe(root,(0,0,5.56),(0,0,6.31),4.34,INK,24,.19,.06)
    if watch:
        for z in (1.79,4.81):
            pipe(root,(0,0,z),(0,0,z+.62),4.12,BLACK,20,.13,.06)
        pipe(root,(0,0,2.37),(0,0,4.87),4.04,LEATHER,20,.07,.04)
        w=attach('Chronograph',root,None,(0,0,3.61),rot(x=0,y=0,z=0))
        for y,x,z,t,c in [(3.55,6.69,5.24,1.83,INK),(4.24,6.39,5.09,1.31,SILVER),
                            (4.83,5.68,4.57,.72,BLACK),(5.145,4.95,3.67,.38,'135661'),
                            (5.33,4.51,3.32,.17,'20959F')]:
            box(w,(0,y,0),(x,t,z),c,min(t*.48,.69),.053)
        for x in (-2.61,2.61):
            for z in (-1.78,1.78):
                pipe(w,(x,4.76,z),(x,5,z),.162,INK,8,0,0)
        for x in range(10):
            box(w,(-1.76+x*.39,5.43,1.03),(.22,.045,.53 if x%3==0 else .34),CYAN,0,0)
        label(w,'10:24',(0,5.45,-.31),1.78,rot(x=-90),CYAN,.87)
        box(w,(3.25,3.49,.38),(.84,.92,1.62),AMBER,.21)
    specs=[(5.86,4.0,0),(6.61,4.94,.17),(8.19,5.72,.33),(9.21,5.81,.74),
           (9.87,5.32,.75),(11.26,5.64,-.25),(13.44,6.18,-.61),(15.89,6.26,-.68),
           (16.93,5.53,-.83),(18.37,5.96,.47),(21.72,6.62,1.13),(23.81,6.44,.63),
           (25.33,5.99,.47),(26.92,6.15,-.21),(29.53,7.24,-.7),(34.5,7.41,.25),(42,7.24,0)]
    def point(j,a,delta=0):
        z,r,pulse=specs[j]
        radius = r + delta + (.21*sin(5*a+z*.2) + .32*cos(3*a-z*.15))*min(1,j/3)
        return (radius*cos(a),radius*sin(a),z+pulse*(1.39*sin(2*a+j*.29)+.58*cos(3*a+z*.15)))
    n=32
    arm=loft(root,'Windbreaker',[[point(j,tau*i/n) for i in range(n)] for j in range(len(specs))],SHELL,.115,False)
    for c in (BLACK,AMBER,LIGHT,'E5A323'):
        arm.data.materials.append(paint(c))
    for face in arm.data.polygons[:-2]:
        j,i=divmod(face.index,n)
        if 18 <= i <= 29: face.material_index=1
        elif j in (3,7,11) and i%8<6: face.material_index=2
        elif j in (1,5,9,13) and i%7<5: face.material_index=3
        elif j in (4,8,12): face.material_index=4
    for a,b,c,offset in [(1.414,1.83,INK,.061),(1.44,1.799,CREAM,.102),(1.08,1.167,CREAM,.08)]:
        for j in range(len(specs)-1):
            for k in range(3):
                a0=a+(b-a)*k/3
                a1=a+(b-a)*(k+1)/3
                decal(root,[point(j,a0,offset),point(j+1,a0,offset),point(j+1,a1,offset),point(j,a1,offset)],c)
