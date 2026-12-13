// Ink, enamel, then a paper-white leading edge. The same accent follows a
// charge from the first person coils to the impact and the field emitter.
fn elementTint(kind:f32)->vec3f {
    if kind==1. {return vec3f(.072,.92,1.);}
    if kind==2. {return vec3f(1.,.302,.054);}
    if kind==3. {return vec3f(.742,.365,1.);}
    if kind==4. {return vec3f(1.,.13,.32);}
    if kind==5. {return vec3f(1.,.386,.053);}
    if kind==6. {return vec3f(.12,1.,.89);}
    if kind==7. {return vec3f(1.,.72,.055);}
    return vec3f(1.,.686,.095);
}
fn elementHot(kind:f32)->vec3f {
    if kind==1. {return vec3f(.817,1.,1.);}
    if kind==2. {return vec3f(1.,.897,.316);}
    if kind==3. {return vec3f(1.,.736,1.);}
    if kind==4. {return vec3f(1.,.86,.87);}
    if kind==5. {return vec3f(1.,.94,.48);}
    if kind==6. {return vec3f(.88,1.,1.);}
    return vec3f(1.,1.,.835);
}

// Bolts skip between insulators, flares run outwards and the prism pulls
// charge inwards. Keep the animated pattern on the enamel, off the gloves.
fn gearPaint(o:Painted, base:vec3f)->vec3f {
    let kind=game.lens.w;
    let age=game.clock.y;
    let tint=elementTint(kind);
    let hot=elementHot(kind);
    let c=o.color;
    let p=o.local;
    if o.info.x==f32(SPARK_JOINT) {
        if kind==0. {return base;}
        return select(tint,hot,c.g>.76);
    }
    if o.info.x>3. {return base;}
    let flash=max(0.,1.-age/4.);
    var rgb=base+tint*flash*.72*smoothstep(5.,21.,p.y);
    if kind==0. {return rgb;}
    let tm=game.clock.x;
    let discharge=max(0.,1.-age/10.);
    let tier=floor(game.clock.w/64.);
    // Three nearly identical ivory inks in the Blender originals. Their
    // blue channel stores the first rank at which each bar lights up.
    let ink=round(c*255.);
    if ink.r==253. && ink.g==254. && ink.b>=212. && ink.b<=214. {
        let pip=ink.b-211.;
        let light=mix(tint,hot,.29+.22*sin(tm*5.4-pip)+.48*discharge);
        return select(vec3f(.083,.12,.173),light,pip<=tier);
    }
    var phase=0.;
    if kind==1. && c.g>.72 && c.b>.78 {
        let crack=abs(fract(p.y*.283-floor(tm*12.)*.29)-.5);
        phase=fract(p.y*.067-tm*1.74+p.z*.114+.31*crack);
    } else if kind==2. && c.r>.88 && c.b<.32 {
        phase=fract(p.y*.083-abs(p.x)*.056-tm*.93+.046*p.z);
    } else if kind==3. && c.r>.61 && c.b>.9 && c.g<.74 {
        phase=fract(.083*p.y+abs(p.x)*.093+.06*p.z+tm*.81);
    } else if kind==4. && c.r>.86 && c.b<.32 && c.g<.25 {
        phase=fract(.113*p.y+.078*p.z-tm*1.18);
    } else if kind==5. && c.r>.87 && c.g>.58 && c.b<.25 {
        phase=fract(.066*p.y+.116*p.x-tm*.71);
    } else if kind==6. && c.b>.89 && c.g>.77 && c.r<.77 {
        phase=fract(.05*p.z-.097*p.y-tm*.97);
    } else if kind==7. && c.r>.91 && c.b<.27 && c.g>.6 {
        phase=fract(.046*p.y+.038*p.z-tm*.46);
    } else {return rgb;}
    let glint=step(.945-.015*tier,phase);
    rgb=mix(rgb,tint,.19*discharge+.076*step(.79,phase));
    return mix(rgb,hot,glint*(.115+.053*tier+.4*discharge));
}

// Styles 30 and up borrow the unit water quad. Anchor the charge to the animated
// glove joint, then interpolate into the saved world trajectory in view space.
fn powerPlate(t:Item,p:vec3f)->vec4f {
    let age=t.params.z;
    let shape=t.params.x;
    let uv=p.xz*2.-vec2f(0.,1.);
    var at=camera(t.at.xyz);
    if shape>=43. {
        // Tall eruptions are rooted in world space. Move the sides in
        // the local horizontal plane so they still read at a grazing angle.
        let delta=eye().xy-t.at.xy;
        let right=normalize(vec2f(-delta.y,delta.x)+vec2f(.00001));
        let cut=smoothstep(.6,3.4,length(delta));
        let rise=(p.z*t.size.y+t.size.z)*cut;
        let shiftX=uv.x*min(t.size.x,.154*length(delta))+p.z*t.at.w;
        return clip(camera(t.at.xyz+vec3f(right*shiftX*cut,rise)));
    }
    if shape==42. {
        // The titan dial is upright in the world. Its two side edges have
        // different depths as the player circles the attack.
        let across=vec3f(cos(t.at.w),-sin(t.at.w),0.);
        return clip(camera(t.at.xyz+(across*uv.x+vec3f(0.,0.,uv.y))*t.size.x));
    }
    if shape==36. {
        let end=camera(t.size.xyz);
        if min(at.y,end.y)<.35 {return vec4f(2.,0.,0.,1.);}
        let along=normalize(end.xz*at.y-at.xz*end.y+vec2f(.00001));
        let side=vec2f(-along.y,along.x);
        let width=min(t.at.w,.012*min(at.y,end.y))*mix(1.,age,p.z);
        // Overlap tapered ends, avoiding seams at sharp bends.
        let offset=(side*uv.x+along*uv.y*.61)*width;
        return clip(mix(at,end,p.z)+vec3f(offset.x,0.,offset.y));
    }
    var size=t.size.x;
    if shape<=31. && age<20. {
        let hand=bone(9u,vec4f(7.2,2.8,0.,1.))+shift();
        let palm=vec3f(hand.x*1.98/game.lens.z,hand.y,hand.z*1.98/game.lens.z)*.01;
        let flight=smoothstep(14.,20.,age);
        at=mix(palm,at,flight);
        size=mix(select(.079,.028,shape==31.)*smoothstep(4.,10.,age),size,flight);
    }
    var near=select(.37,select(.096,.045,shape==35.),shape>=33. && shape!=34.);
    if shape==32. {near=.225;}
    if shape==33. {near=.126;}
    if shape==34. {near=.26;}
    if shape==37. {near=.091;}
    if shape==38. {near=.032;}
    if shape==39. {near=.164;}
    if shape==40. {near=.056;}
    if shape==41. {near=.132;}
    size=min(size,max(.01,at.y*near));
    if shape==33. {
        // Pin the roots to the sampled floor even on a steep camera pitch.
        let root=t.at.xyz+vec3f(0.,0.,(uv.y+1.)*size-.075);
        return clip(camera(root)+vec3f(uv.x*size,0.,0.));
    }
    let v=at+vec3f(uv.x,0.,uv.y)*size;
    var c=clip(v);
    if shape<=31. && age<16. { c.z=.59*c.w; }
    return c;
}

fn powerPaint(o:Painted)->vec4f {
    let p=o.local.xz*2.-vec2f(0.,1.);
    let d=length(p);
    let shape=o.params.x;
    let kind=o.params.y;
    let t=o.params.z;
    if shape==42. {return titanDial(p,d,kind,t);}
    if shape>=43. {return titanBurst(p,shape,kind,t);}
    let tint=elementTint(4.-kind);
    let hot=elementHot(4.-kind);
    let ink=vec3f(.059,.04,.129);
    let a=atan2(p.y,p.x+.00001)*.159155;
    var c=tint;
    if shape==36. {
        let r=abs(p.x);
        let core=select(hot,vec3f(1.),kind==3.);
        c=select(ink,tint,r<.83);
        if r<.37 {c=core;}
    }else if shape==37. {
        // Smoke caps roll away from the ignition point and break up late.
        let rolls=.096*sin(a*37.699+9.*t)+.064*sin(a*25.133-5.*t);
        let rim=d+rolls;
        if rim>.79 || (t>.55 && d<2.7*(t-.55)+rolls) {discard;}
        let shade=length(p-vec2f(.18,.28))+.68*rolls;
        c=select(ink,vec3f(.24,.16,.21),rim<.709);
        if rim<.66 && shade<.65 {c=vec3f(.449,.291,.297);}
        if rim<.69 && shade>.837 {c=vec3f(.934,.223,.048);}
        if rim<.61 && shade>.89 {c=hot;}
    }else if shape==38. {
        let q=rotate(p,t);
        let shard=abs(q.x+.24*q.y)+.56*abs(q.y);
        if shard>.56 {discard;}
        c=select(ink,tint,shard<.414);
        if kind==1. && q.y<.19 {c=ink;}
        if shard<.23 && q.y> -.31 {c=hot;}
    }else if shape==39. {
        let point=abs(rotate(p,.17+1.14*t));
        let rays=abs(fract(a*7.+t*.62)-.5);
        let flare=min(min(point.x,point.y)+d*.076,d*.24+rays*.75);
        if flare>(.084+.083*(1.-t))*(1.-d) {discard;}
        c=select(tint,vec3f(1.),flare<.039*(1.-d));
    }else if shape==40. || shape==41. {
        // Hostile orbs stay red across every attack. Only the hot core
        // changes from amber through peach to magenta.
        let core=vec3f(1.,.94-.13*kind,.082+.19*kind);
        let danger=vec3f(1.,.063,.016);
        if shape==40. {
            let sweep=fract(a*3.-t*1.8);
            let rim=abs(d-.74-.13*sweep);
            let edge=d-.12*abs(sin(a*12.566));
            if edge>.54 && (rim>.098 || sweep>.68) {discard;}
            c=select(ink,danger,edge<.46 || rim<.063);
            if d<.32 {c=core;}
            if d<.19 {c=vec3f(1.);}
        }else{
            let sector=a*11.+t*.32;
            let tooth=.23+.18*hash(vec2f(floor(sector),kind));
            let ridge=abs(d-.44-tooth*(1.-2.*abs(fract(sector)-.5)));
            let width=.155*(1.-t);
            if ridge>width {discard;}
            c=select(ink,danger,ridge<width*.76);
            if ridge<width*.38 {c=core;}
        }
    }else if shape==33. {
        // Three different rise speeds leave cut-outs between the tips.
        // The bottom joins a common white-hot bed. Dark lines go on the
        // outer silhouette, with gold and tangerine curls inside.
        let h=o.local.z;
        // A stable seed prevents flicker as a burning enemy moves.
        let seed=fract(floor(t)*.382);
        let time=6.283185*fract(t);
        let sway=(.11+.24*seed)*h*sin((6.+7.*seed)*h-time);
        let width=.92+.43*fract(seed*19.);
        let q=p.x*width*select(1.,-1.,seed<.43)-.19*h-sway-.088*sin(4.*h-time);
        let crown=.47+.22*sin(time);
        let flare=sin(12.*h-2.*time);
        let x=q+.093*flare*h;
        let main=abs(x)+.51*h-.45+.046*flare;
        let left=abs(q+.41-.12*sin(7.*h-time))+.49*h-.13-.233*seed-.104*sin(time);
        let right=abs(q-.417+.093*flare)+.57*h-.291+.114*sin(time+.3)+.14*seed;
        let foot=.174*q*q-.008-h;
        let edge=max(3.6*foot,min(main,min(left,right))+.12*smoothstep(.77,1.,h));
        if edge>0. {discard;}
        c=select(ink,vec3f(.966,.092,.016),edge< -.046);
        if edge< -.108 {c=vec3f(1.,.376,.014);}
        let core=abs(q+.061*sin(12.*h-time))+.53*h;
        if edge< -.155 || (core<.336 && edge< -.06) {c=vec3f(1.,.724,.023);}
        if core<.213+.038*crown && edge< -.144 {c=vec3f(1.,.961,.455);}
        if core<.146 && edge< -.21 {c=vec3f(1.,1.,.907);}
    }else if shape==32. {
        // The near side of the tilted accretion disk crosses the black core.
        // The far side bends up and around the horizon as two sharp crescents.
        let q=rotate(p,-.28+.08*sin(t*.065));
        let ring=length(vec2f(q.x,q.y*4.5));
        let r=d+.025*sin(a*18.8496+t*.17);
        let hotRim=abs(r-.383);
        let belt=abs(ring-.677+.072*sin(17.*q.x-t*.37));
        let inner=abs(ring-.498);
        let swirl=fract(3.*a-1.65*d-.032*t);
        let far=d>.437 && swirl<.18*(1.-d);
        let disk=(q.y<.02 || d>.365) && (belt<.164 || inner<.075);
        if r>.454 && !disk && !far {discard;}
        c=vec3f(.032,.006,.077);
        if far {c=select(tint,hot,swirl<.037);}
        if r<.452 && r>.333 {c=vec3f(.498,.067,.922);}
        if hotRim<.034 {c=vec3f(.957,.491,1.);}
        if hotRim<.018 {c=vec3f(1.);}
        if disk {
            c=select(ink,vec3f(.753,.188,1.),belt<.118 || inner<.056);
            if belt<.041 || inner<.025 {c=vec3f(1.,.888,1.);}
        }
    }else if shape==34. {
        let ray=abs(fract(13.*a+.88*t)-.5);
        let teeth=d+ray*.47*(1.-t);
        let edge=abs(teeth-.68);
        if edge>.22*(1.-t) {discard;}
        c=select(ink,tint,edge<.19*(1.-t));
        if edge<.082*(1.-t) {c=hot;}
    }else if shape==31. || shape==35. {
        if abs(p.x)+abs(p.y)+abs(p.x*p.y)*5.>1. {discard;}
        if d<.23 {c=hot;}
    }else {
        let spin=a+.021*t;
        let spiral=fract(3.*(spin-.42*d));
        let shell=abs(d-.57);
        let arc=abs(d-.82+.085*sin(spin*18.85));
        let notch=fract(6.*spin);
        if d>.61 {
            if arc>.065 || notch>.84 {discard;}
            c=select(ink,hot,arc<.042);
        }else{
            c=select(ink,tint,shell>.05);
            if shell>.13 { c=select(hot,ink,kind==1.); }
            if kind==1. && d<.42 && spiral<.22 {c=vec3f(.22,.095,.39);}
            if kind==3. && d<.44 {
                let zig=p.x-.48*p.y+select(-.13,.13,p.y<0.);
                if abs(zig)<.13-.19*abs(p.y) {c=ink;}
                if abs(zig)<.09-.16*abs(p.y) {c=vec3f(.067,.417,.898);}
            }
            if kind==2. && d<.45 {
                let flame=p+vec2f(.071*sin(11.*p.y+t*.32),.10);
                if abs(flame.x)+max(.51*flame.y,-flame.y)<.244 {c=vec3f(1.,.24,.044);}
                if abs(flame.x)+abs(flame.y+.072)<.141 {c=vec3f(1.,.95,.48);}
            }
            if kind==1. && d<.087 {c=vec3f(1.);}
            if shell>.061 && shell<.13 && notch>.23 {c=hot;}
        }
    }
    return vec4f(c,1.);
}

// Reflected colours keep the foliage and nearby masonry in the same light
// as the eruption. The effect remains local to the impact, never the camera.
fn fieldLight(o:Painted, base:vec3f)->vec3f {
    let code=u32(game.field.w);
    let kind=code&3u;
    let t=f32(code>>3u);
    let radius=array<f32,4>(1.,12.,8.,10.)[kind]*select(1.,1.35,(code&4u)!=0u);
    let delta=game.field.xyz-o.world;
    let falloff=1.-dot(delta,delta)/(radius*radius*1.22);
    if falloff<=0. {return base;}
    let end=array<f32,4>(0.,72.,180.,26.)[kind];
    let strength=falloff*smoothstep(0.,6.,t)*(1.-smoothstep(end-16.,end,t));
    if kind==2u {
        let flicker=.63+.115*sin(t*.31+o.world.x*1.8)+.18*max(0.,1.-t/27.);
        return mix(base,base*vec3f(.95,.31,.19)+vec3f(.784,.17,.009),flicker*strength);
    }
    if kind==1u {return mix(base,base*.54+vec3f(.172,.024,.344),strength*.87);}
    return base+vec3f(.065,.369,.47)*strength;
}

// Linear interpolation across a triangular grid gives the cracks rock-like
// corners. The same edges persist while the pulse travels underneath.
fn crust(p:vec2f)->f32 {
    let tile=floor(p);
    let f=fract(p);
    let x=select(vec2f(0.,1.),vec2f(1.,0.),f.x>f.y);
    let side=hash(tile+x);
    return (1.-max(f.x,f.y))*hash(tile)+min(f.x,f.y)*hash(tile+1.)+abs(f.x-f.y)*side;
}

// A compact integer stores the field age, radius mod and element. Project
// the influence sphere onto real surfaces, including bridges and shallow water.
fn groundField(o:Painted,base:vec3f)->vec3f {
    let code=u32(game.field.w);
    let kind=code&3u;
    let age=f32(code>>3u);
    let radius=array<f32,4>(1.,12.,8.,10.)[kind]*select(1.,1.35,(code&4u)!=0u);
    let p=(o.world-game.field.xyz)/radius;
    let d=length(p);
    let end=array<f32,4>(0.,72.,180.,26.)[kind];
    if d>1. || age>end {return base;}
    let limit=smoothstep(0.,10.,age)*(1.-smoothstep(end-12.,end,age));
    let edge=abs(d-.985*limit);
    let crest=fract(age*.031);
    let front=abs(d-select(crest,1.-crest,kind==1u));
    let tint=elementTint(4.-f32(kind));
    let hot=elementHot(4.-f32(kind));
    if d>limit {return base;}
    let turns=atan2(p.y,p.x+.00001)*.159155;
    let dial=fract(turns*24.-age*.036);
    let band=abs(fract(3.*turns+.04*age-d*1.79)-.5);
    var rgb=mix(base,tint,.12);
    var stroke=front;
    if kind==1u {
        stroke=min(front,band*.29);
    }else if kind==2u {
        // Stable fractures run outwards. The hot front follows the eruption
        // rather than redrawing the entire fracture network on every frame.
        let stone=crust(p.xy*8.8);
        let flakes=crust(p.xy*19.7);
        let lava=abs(stone+.19*flakes-.593);
        let vein=abs(fract(turns*9.+.61*stone+.34*flakes)-.5);
        let crack=min(lava,vein*.81);
        let heat=clamp(.29+.5*(1.-d)+.45*(1.-smoothstep(.01,.26,front)),0.,1.);
        let earth=base*vec3f(.43,.25,.23)+vec3f(.092,.027,.048)*step(.48,flakes);
        rgb=mix(earth,vec3f(.99,.135,.01),heat*.58);
        if crack<.09 {
            rgb=select(vec3f(.127,.026,.073),tint,crack<.049);
            if crack<.017 {rgb=mix(vec3f(1.,.396,.014),hot,heat);}
        }
        stroke=abs(1.-d-.066*stone);
    }
    let cog=abs(edge-.04-.06*abs(dial-.5));
    let line=min(min(edge,stroke),select(1.,cog,dial>.42));
    if line>.015 {return rgb;}
    if line>.011 {return tint*.34;}
    return select(tint,hot,line<.004);
}
