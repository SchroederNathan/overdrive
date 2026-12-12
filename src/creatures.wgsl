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

// Solve the two rigid link angles from the hip and ankle. The sole follows a
// level stance stroke, lifting only on its return. Crouching during a charge
// moves the knee instead of pulling the feet off the ground.
fn leg(link:Creature,j:u32,phase:f32,pace:f32,squat:f32)->Creature {
    let hip=vec2f(0.,.97);
    let restKnee=vec2f(.079,.51);
    let restFoot=vec2f(-.05,.16);
    let ankle=restFoot+vec2f(.218*sin(phase)*pace,.185*max(0.,cos(phase))*pace+squat);
    let axis=ankle-hip;
    let d=length(axis);
    let a=distance(restKnee,hip);
    let b=distance(restFoot,restKnee);
    let along=(a*a-b*b+d*d)/(2.*d);
    let across=sqrt(max(0.,a*a-along*along));
    let knee=hip+(along*axis+across*vec2f(-axis.y,axis.x))/d;
    var limb=link;
    if j>=13u {
        limb.p+=vec3f(0.,ankle-restFoot);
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
        body=bank(body,vec2f(0.,.14),.098*sin(stride)*pace);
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
            body.p.z+=.012*pace*sin(phase*7.);
        }
    }else if model==5. || model==6. || model==10. || model==11. {
        let span=select(select(1.,1.17,model==6.),select(1.52,1.48,model==11.),model>=10.);
        body.p*=span;
        let hovering=model>=10.;
        if j>=1u && j<=8u {
            let front=select(-1.,1.,((j-1u)&2u)!=0u);
            let cycle=phase+select(0.,3.14159265,front>0.);
            let lift=max(0.,cos(cycle))*pace;
            if j>4u {
                body=nod(body,vec2f(front*.61,select(.74,1.28,hovering)),
                    front*(.279*lift+.157*drive+.116*recoil));
            }
            let swing=select(.263*sin(cycle)*pace,.198*sin(cycle+tm*2.21),hovering);
            body=nod(body,vec2f(front*.31,.48),swing+front*.105*brace);
            body=bank(body,vec2f(0.,.48),-side*.087*lift);
        }else if j==9u {
            body=pan(body,vec2f(0.,.19),.154*idle*(1.-brace));
            body=nod(body,vec2f(0.,.54),.187*brace+.265*recoil);
        }else if j==10u {
            if model==10. {body=bank(body,vec2f(0.,1.),tm*2.8+drive*.64);}
            else {body=pan(body,vec2f(0.,-.5),.419*idle);}
        }
        body.p.z+=.032*pace*abs(sin(stride))-.054*drive;
        body.p/=span;
    }else{
        let span=select(select(2.,2.12,model==8. || model==12.),2.17,model==13.);
        let squat=.043*pace*(1.+sin(stride)*sin(stride))+.024*(1.-idle)+.13*brace;
        body.p*=span;
        if (j>=1u && j<=4u) || j>=13u {
            body=leg(body,j,phase,pace,squat);
        }else{
            if j==9u {
                body=pan(body,vec2f(0.,.052),.157*idle*(1.-brace));
                body=nod(body,vec2f(.049,1.62),.048*idle-.147*drive+.146*hit);
            }else if j>=5u {
                if j>=11u {body=bank(body,vec2f(.9605*side,.91),side*(tm*6.4+drive*3.7));}
                if j>=7u {body=nod(body,vec2f(-.035,1.04),.108+.313*brace-.298*recoil);}
                let swing=-sin(phase)*.482*pace;
                body=nod(body,vec2f(0.,1.52),swing+.071*idle+.357*drive+.221*recoil);
            }
            body=pan(body,vec2f(0.),.091*pace*sin(stride));
            body=nod(body,vec2f(0.,.97),-.104*pace+.091*brace+.166*hit);
        }
        body.p.z-=squat;
        body.p/=span;
    }
    if pigment.r>.85 && pigment.b<.53 {
        let pulse=drive*(.57+.24*sin(tm*24.));
        body.color=mix(body.color,vec3f(1.,.182,.044),pulse);
    }
    body.p.y-=.039*hit;
    return body;
}
