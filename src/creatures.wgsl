// All poses use the local coordinates of the Blender kit, before placement.
// A face belongs to one rigid link. Solve children before rotating the root,
// and apply the identical transform to the shaded mesh and the ink hull.
struct Creature {
    p: vec3f,
    n: vec3f,
    color: vec3f,
}
fn nod(b:Creature,at:vec2f,angle:f32)->Creature{
    return Creature(vec3f(b.p.x,at+rotate(b.p.yz-at,angle)),vec3f(b.n.x,rotate(b.n.yz,angle)),b.color);
}
fn bank(b:Creature,at:vec2f,angle:f32)->Creature{
    return Creature(vec3f(at+rotate(b.p.xz-at,angle),b.p.y).xzy,vec3f(rotate(b.n.xz,angle),b.n.y).xzy,b.color);
}
fn pan(b:Creature,at:vec2f,angle:f32)->Creature{
    return Creature(vec3f(at+rotate(b.p.xy-at,angle),b.p.z),vec3f(rotate(b.n.xy,angle),b.n.z),b.color);
}

// Carry the mechanical chassis (or just the boot) on an orthonormal basis.
// Keep the sole on the sampled plane and rotate the lighting with it.
fn followGrade(link:Creature,grade:vec2f)->Creature{
    let up=normalize(vec3f(-grade,1.));
    let right=normalize(vec3f(1.,0.,grade.x));
    let axes=mat3x3f(right,cross(up,right),up);
    return Creature(axes*link.p,axes*link.n,link.color);
}

// Swing a rigid link about its root from rest to its solved direction.
fn aimLink(link:Creature,root:vec3f,rest:vec3f,goal:vec3f)->Creature{
    let a=normalize(rest);let b=normalize(goal);
    let axis=cross(a,b);
    let k=1./max(.001,1.+dot(a,b));
    let v=link.p-root;
    let p=link.p+cross(axis,v+k*cross(axis,v));
    let n=link.n+cross(axis,link.n+k*cross(axis,link.n));
    return Creature(p,n,link.color);
}

// Opposite diagonal legs share a stance. Solve the knee outwards in the
// plane through hip, planted toe and rest knee, leaving the heel on the dirt.
fn crawlerLeg(link:Creature,lower:bool,side:f32,front:f32,phase:f32,pace:f32,bob:f32,high:f32)->Creature{
    let hip=vec3f(0.,front*.31,.48);
    let knee=vec3f(-side*.74,front*.61,high);
    let toe=vec3f(-side*.93,front*.82,0.);
    let lift=max(0.,cos(phase))*pace;
    let foot=toe+vec3f(0.,.28*sin(phase)*pace,.021+.21*lift-bob);
    let d=distance(hip,foot);
    let dir=(foot-hip)/d;
    let a=knee-hip;let b=toe-knee;
    let along=(dot(a,a)-dot(b,b)+d*d)/(2.*d);
    let out=normalize(a-dir*dot(a,dir));
    let bend=hip+along*dir+out*sqrt(max(0.,dot(a,a)-along*along));
    if lower {
        var limb=aimLink(link,knee,b,foot-bend);
        limb.p+=bend-knee;
        return limb;
    }
    return aimLink(link,hip,a,bend-hip);
}

// Solve the two rigid link angles from the hip and ankle. The sole follows a
// level stance stroke, lifting only on its return. Crouching during a charge
// moves the knee instead of pulling the feet off the ground.
fn leg(link:Creature,j:u32,phase:f32,pace:f32,squat:f32,x:f32,grade:vec2f,climb:f32)->Creature {
    let hip=vec2f(0.,.97);
    let restKnee=vec2f(.079,.51);
    let restFoot=vec2f(-.05,.16);
    let swing=max(0.,cos(phase))*pace;
    let y=restFoot.x+.256*sin(phase)*pace+.18*climb;
    let ankle=vec2f(y,min(.85,restFoot.y+squat+(.185+.13*climb)*swing+dot(grade,vec2f(x,y))));
    let axis=ankle-hip;
    let d=length(axis);
    let a=distance(restKnee,hip);
    let b=distance(restFoot,restKnee);
    let along=(a*a-b*b+d*d)/(2.*d);
    let across=sqrt(max(0.,a*a-along*along));
    let knee=hip+(along*axis+across*vec2f(-axis.y,axis.x))/d;
    var limb=link;
    if j>=13u {
        let pivot=vec3f(x,restFoot.x,0.);
        limb.p-=pivot;
        limb=followGrade(limb,grade);
        limb.p+=pivot+vec3f(0.,ankle-restFoot);
    }else if j>=3u {
        let v=ankle-knee;
        limb=nod(link,restKnee,atan2(v.x,-v.y)-atan2(-.129,.35));
        limb.p+=vec3f(0.,knee-restKnee);
    }else{
        limb=nod(link,hip,atan2(knee.x,.97-knee.y)-atan2(.079,.46));
    }
    return limb;
}

fn creaturePose(pos:vec3f,normal:vec3f,pigment:vec3f,id:f32,model:f32,t:Item,tm:f32)->Creature{
    let j=u32(-id-1.);
    let packed=u32(t.params.x);
    let hit=f32(packed&15u)/6.;
    let recoil=f32((packed>>4u)&15u)/9.;
    let stride=f32((packed>>8u)&255u)*.024543693;
    let pace=f32((packed>>16u)&31u)/31.;
    let rage=f32((packed>>21u)&1u);
    let climb=f32((packed>>22u)&1u)*pace;
    let grade=rotate(t.size.yz,t.at.w);
    let brace=smoothstep(0.,.6,t.params.y)+recoil*recoil;
    let drive=smoothstep(.47,1.,t.params.y)+recoil;
    let side=select(-1.,1.,(j&1u)!=0u);
    let phase=stride+select(3.14159265,0.,side>0.);
    let idle=sin(tm*2.57+model);
    var body=Creature(pos,normal,pigment);
    if model==60. {
        // The two fractured dials revolve in opposite directions. In the
        // enraged phase the old blue runes kindle and the jaw pitches down.
        body.p*=4.;
        if j==1u || j==2u {
            let spin=select(.218,-.309,j==2u);
            body=bank(body,vec2f(0.,2.27),tm*spin+side*.34*drive);
        }else if j==3u {
            body=bank(body,vec2f(0.,1.968),tm*1.62+1.24*drive);
            body.p.y+=.15*brace-.09*recoil;
        }else if j==4u {
            body=pan(body,vec2f(0.,.12),.137*sin(tm*1.77)*(1.-brace));
            body=nod(body,vec2f(.12,2.589),-.125+.062*idle-.219*drive);
        }else if j>=11u {
            let angle=tm*.886+drive*.302;
            body=pan(body,vec2f(0.),angle);
            body.p.z+=.186*sin(2.8*tm+f32(j)*1.6)+brace*.27;
        }else if j>=5u {
            if j>=9u {body=nod(body,vec2f(.824,1.244),.198+.26*idle+.64*drive);}
            if j>=7u {body=nod(body,vec2f(.031,1.624),-.01+.121*idle+.349*brace+.24*recoil);}
            body=bank(body,vec2f(1.08*side,2.365),side*(.127+.085*idle+.346*brace));
            body=nod(body,vec2f(.048,2.365),.083*side*idle+.348*drive+.241*recoil);
        }
        if pigment.b>.8 && pigment.g>.8 && pigment.r<.6 {
            body.color=mix(pigment,vec3f(1.,.221,.051),rage);
        }
        body.p.z+=.124*idle+.386*brace-.216*recoil;
        body.p*=.25;
    }else if model==4. {
        if j==1u {body=nod(body,vec2f(0.,.5),-stride);}
        body=bank(body,vec2f(0.,.14),.044*sin(stride)*pace);
        body.p.z-=.014;
    }else if model==0. || model==1. || model==7. {
        let span=select(select(1.12,1.22,model==7.),.88,model==0.);
        let base=select(select(.54,.61,model==7.),.39,model==0.);
        body.p=pos*span-vec3f(0.,0.,base);
        if j==9u {
            body=pan(body,vec2f(0.,.273),.18*idle*(1.-brace));
        }else if j>0u && model==0. {
            let hub=vec2f(-side*.67,select(-.56,.56,j>=3u));
            body=pan(body,hub,side*tm*41.);
        }else if j>0u {
            let fold=select(.065*idle+.137*drive,.22-.71*brace,j>=3u);
            body=bank(body,vec2f(.402*side,0.),side*fold);
            if j>=3u {body.p.x+=side*brace*.204;}
        }
        body=nod(body,vec2f(0.),-.171*pace+.298*recoil-.105*drive);
        body=bank(body,vec2f(0.),.093*idle);
        body.p=(body.p+vec3f(0.,0.,base))/span;
    }else if model==9. {
        if j==9u {
            body=pan(body,vec2f(0.),(1.-brace)*idle*.23);
            body=nod(body,vec2f(0.,.61),.116*brace+.22*recoil);
            body.p.y-=.139*recoil;
        }else if j>0u {
            body.p.z+=.003*pace*sin(phase*7.)-.004;
        }
    }else if model==5. || model==6. || model==10. || model==11. {
        let span=select(select(1.,1.17,model==6.),select(1.52,1.48,model==11.),model>=10.);
        body.p*=span;
        // Disruptor and Sentinel share the footprint but carry taller knees.
        // Rotate both links around their actual exported hinge centres.
        let high=select(.74,1.28,model>=10.);
        let bob=.032*pace*abs(sin(stride))-.054*drive;
        if j>=1u && j<=8u {
            let front=select(-1.,1.,((j-1u)&2u)!=0u);
            let cycle=phase+select(0.,3.14159265,front>0.);
            body=crawlerLeg(body,j>4u,side,front,cycle,pace,bob,high);
        }else if j==9u {
            body=pan(body,vec2f(0.,.19),.154*idle*(1.-brace));
            body=nod(body,vec2f(0.,.54),.187*brace+.265*recoil);
        }else if j==10u {
            if model==10. {body=bank(body,vec2f(0.,1.),tm*2.8+drive*.64);}
            else {body=pan(body,vec2f(0.,-.5),.419*idle);}
        }
        body.p.z+=bob;
        body.p/=span;
    }else{
        let span=select(select(2.,2.12,model==8. || model==12.),2.17,model==13.);
        // Keep the torso upright while the downhill leg extends. The foot
        // centres use the widths of the exported hip rigs in frontier.py.
        let width=select(select(.88,1.29,model==3.),.79,model==8.);
        let stepX=.237*1.42*select(width,select(1.37,1.47,model==13.),model>=12.);
        let slope=grade*min(1.,.50/max(.001,length(grade)));
        let drop=min(.22,abs(slope.x)*stepX+abs(slope.y)*.21);
        // On arrival the knees absorb the impact, then the shoulders open
        // as the machine stands. The sole solver still follows the terrain.
        let dropPose=select(0.,1.-smoothstep(14.,24.,game.action.z),model>=12.);
        let squat=.043*pace*(1.+sin(stride)*sin(stride))+.024*(1.-idle)+.13*brace+drop+.06*climb+.18*dropPose;
        body.p*=span;
        if (j>=1u && j<=4u) || j>=13u {
            body=leg(body,j,phase,pace,squat,side*stepX,slope,climb);
        }else{
            if j==9u {
                body=pan(body,vec2f(0.,.052),.157*idle*(1.-brace));
                body=nod(body,vec2f(.049,1.62),.048*idle-.147*drive+.146*hit);
            }else if j>=5u {
                if j>=11u {body=bank(body,vec2f(.9605*side,.91),side*(tm*6.4+drive*3.7-3.1*dropPose));}
                if j>=7u {body=nod(body,vec2f(-.035,1.04),.108+.313*brace-.298*recoil);}
                let swing=-sin(phase)*.482*pace+climb*(1.42-.32*sin(phase));
                body=nod(body,vec2f(0.,1.52),swing+.071*idle+.357*drive+.221*recoil+.64*dropPose);
            }
            body=pan(body,vec2f(0.),.091*pace*sin(stride));
            body=nod(body,vec2f(0.,.97),-.104*pace+.091*brace+.166*hit-.24*climb-.24*dropPose);
        }
        body.p.z-=squat;
        body.p/=span;
    }
    if model==4. || model==5. || model==6. || model==9. || model==10. || model==11. {
        body=followGrade(body,grade);
        if climb>0. {body=nod(body,vec2f(0.,.45),1.02*climb);}
    }
    if pigment.r>.85 && pigment.b<.53 {
        let pulse=drive*(.57+.24*sin(tm*24.));
        let heat=select(0.,rage*(.36+.09*sin(tm*5.)),model==12. || model==13.);
        body.color=mix(body.color,vec3f(1.,.182,.044),max(heat,pulse));
    }
    if (model==12. || model==13. || model==60.) && t.params.y>0. {
        // Current climbs the dark armour seams as the limbs draw back.
        let weld=select(vec3f(1.,.28,.032),vec3f(.864,.31,1.),model==60.);
        let surge=fract(2.6*pos.z-t.params.y*2.);
        if pigment.r<.45 && surge<.19 {
            body.color+=weld*(.36+.56*drive);
        }
    }
    body.p.y-=.039*hit;
    return body;
}

// Goliath punches out an octagonal hazard stamp. The larger machine tears
// through a rotating saw. Split both signs into flying wedges at the end.
fn breach(p:vec2f,r:f32,giant:bool,t:f32)->vec4f {
    let forge=smoothstep(0.,.23,t);
    let split=smoothstep(.5,1.,t);
    let open=forge*(1.-split);
    if p.y< -.47 || r>.99 || r<.28 || open<.001 {discard;}
    let ink=vec3f(.048,.049,.102);
    let edge=select(vec3f(1.,.32,.012),vec3f(.99,.119,.068),giant);
    let gold=select(vec3f(1.,.756,.079),vec3f(1.,.429,.017),giant);
    let paper=vec3f(1.,.984,.754);
    let angle=atan2(p.y,p.x)*.15915494;
    let octagon=max(max(abs(p.x),abs(p.y)),dot(abs(p),vec2f(.707107)));
    let dial=select(octagon,r,giant);
    let count=select(8.,13.,giant);
    let turn=angle+select(.0625,.24*t,giant);
    let cell=fract(turn*count)-.5;
    let spoke=abs(cell);
    let radius=.535+split*.13;
    let ring=abs(dial-radius);
    let rim=.105*open;
    if ring<rim && spoke<.485-split*.32 {
        var c=select(ink,edge,ring<rim*.84);
        if ring<rim*.64 {
            let stripe=fract(turn*48.+6.*dial-t*1.8);
            c=select(gold,ink,stripe<.45);
        }
        if ring<rim*.3 {c=select(paper,edge,giant);}
        return vec4f(c,1.);
    }
    // Broad crenellations with lit piston heads or swept cutting teeth.
    let out=dial-radius-.079;
    let tooth=select(spoke*1.32,abs(cell-out*.77)*1.63,giant);
    let blade=max(tooth+out*select(.4,1.12,giant),abs(out-.098)*2.22+.099);
    if out>0. && blade<open*.453 {
        var c=select(ink,gold,blade<open*.395);
        if blade<open*.311 {c=edge;}
        if blade<open*.235 {c=paper;}
        if !giant && abs(out-.102)<.022 {c=ink;}
        return vec4f(c,1.);
    }
    let streak=fract(35.*angle-.07*t)-.5;
    let reach=.72+.23*hash(vec2f(floor(35.*angle-.07*t),4.));
    if r<reach && r>.59+.4*split && abs(streak)<open*.056 {
        return vec4f(select(edge,paper,abs(streak)<.018),1.);
    }
    discard;
}

// Broken, counter-rotating mechanical seals. The open centre keeps the
// combatant readable. Release blows out the rim before the teeth disappear.
fn titanDial(p:vec2f,r:f32,kind:f32,phase:f32)->vec4f {
    if kind>=22. {return breach(p,r,kind==23.,phase);}
    if r<.42 || r>.99 || p.y< -.48 {discard;}
    let crown=kind==14.;
    let giant=kind==13.;
    let heat=min(phase,1.);
    let burst=max(0.,phase-1.);
    let angle=atan2(p.y,p.x)*.15915494;
    let spin=game.clock.x*.074+heat*heat*.094;
    let count=select(8.,12.,giant);
    let turn=fract((angle+spin)*count)-.5;
    let wing=abs(turn);
    let clock=fract((angle-spin*.61)*24.);
    let ink=vec3f(.081,.045,.117);
    let rim=select(vec3f(1.,.193,.032),vec3f(.651,.133,1.),crown);
    let enamel=select(vec3f(1.,.682,.068),vec3f(1.,.536,.992),crown);
    let core=select(vec3f(1.,.986,.616),vec3f(.977,.951,1.),crown);
    // Unfurl from the apex towards the shoulders.
    let span=.52*heat+.042-.43*burst;
    if abs(fract(angle+.25)-.5)>.75*span+.051 {discard;}
    // Licks of plasma chase the ratchet. Each kink follows a tooth instead
    // of changing randomly at every camera sample.
    let zig=abs(fract(angle*32.-spin*5.)-.5);
    let spark=abs(r-.754-.12*zig+.05*wing);
    if spark<.015*heat && burst<.42 && wing>.17 && clock>.093 {
        return vec4f(select(rim,core,spark<.008),1.);
    }
    let edge=abs(r-.652);
    let ring=edge+.13*max(wing-.325,0.);
    let gap=burst*.055;
    var c=ink;
    if ring<.05-gap && wing<.46-.32*burst {
        if ring<.035-gap {c=rim;}
        if ring<.02-gap {c=select(enamel,core,heat>.79);}
    }else if abs(r-.535)<.024-gap && clock<.69-.3*burst {
        if abs(r-.535)<.012-gap {c=core;}
    }else{
        // Broad pistons, raked drill blades and long split crown points.
        var tooth=max(wing*.5,abs(r-.785)*.86+.206*wing);
        if giant {
            let rake=turn-(r-.796)*1.78;
            tooth=max(.51*abs(rake),abs(r-.796)*.66+.24*abs(rake));
        }
        if crown {
            tooth=abs(r-.79)*.58+wing*.53;
        }
        let distance=tooth+burst*.108;
        if distance>.11 {discard;}
        if distance<.094 {c=rim;}
        if distance<.069 {c=select(enamel,core,turn<0.);}
        if distance<.033 {c=select(core,ink,crown);}
        if !crown && !giant && r<.848 && abs(fract((r-.14)*17.)-.5)<.172 {
            c=ink;
        }
    }
    return vec4f(c,1.);
}
