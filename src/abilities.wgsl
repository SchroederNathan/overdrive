// Ink, enamel, then a paper-white leading edge. The same accent follows a
// charge from the first person coils to the impact and the field emitter.
fn elementTint(kind:f32)->vec3f {
    if kind==1. {return vec3f(.072,.92,1.);}
    if kind==2. {return vec3f(1.,.302,.054);}
    if kind==3. {return vec3f(.742,.365,1.);}
    return vec3f(1.,.686,.095);
}
fn elementHot(kind:f32)->vec3f {
    if kind==1. {return vec3f(.817,1.,1.);}
    if kind==2. {return vec3f(1.,.897,.316);}
    if kind==3. {return vec3f(1.,.736,1.);}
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
    let skin=o.info.y<0.;
    let tm=game.clock.x;
    let discharge=max(0.,1.-age/10.);
    let boost=.26+.65*discharge;
    var phase=0.;
    if kind==1. && c.g>.72 && c.b>.78 {
        let crack=abs(fract(p.y*.283-floor(tm*12.)*.29)-.5);
        phase=fract(p.y*.067-tm*1.74+p.z*.114+.31*crack);
    } else if kind==2. && c.r>.88 && c.b<.32 {
        phase=fract(p.y*.083-abs(p.x)*.056-tm*.93+.046*p.z);
    } else if kind==3. && c.r>.61 && c.b>.9 && c.g<.74 {
        phase=fract(.083*p.y+abs(p.x)*.093+.06*p.z+tm*.81);
    } else {return rgb;}
    let stripe=step(.66,phase)+.52*step(.93,phase);
    if skin {
        // The wider body panels carry only the reflected stripe.
        return mix(rgb,hot,step(.91,phase)*(.16+.4*discharge));
    }
    rgb=mix(.7*rgb,tint,min(.94,boost+.29*stripe));
    return mix(rgb,hot,step(.93,phase)*(.6+.4*discharge));
}

// Styles 30-35 borrow the unit water quad. Anchor the charge to the animated
// glove joint, then interpolate into the saved world trajectory in view space.
fn powerPlate(t:Item,p:vec3f)->vec4f {
    let age=t.params.z;
    let shape=t.params.x;
    let uv=p.xz*2.-vec2f(0.,1.);
    var at=camera(t.at.xyz);
    var size=t.size.x;
    if shape<=31. && age<20. {
        let hand=bone(9u,vec4f(7.2,2.8,0.,1.))+shift();
        let palm=vec3f(hand.x*1.98/game.lens.z,hand.y,hand.z*1.98/game.lens.z)*.01;
        let flight=smoothstep(14.,20.,age);
        at=mix(palm,at,flight);
        size=mix(select(.079,.028,shape==31.)*smoothstep(4.,10.,age),size,flight);
    }
    var near=select(.37,select(.096,.045,shape==35.),shape>=33. && shape!=34.);
    if shape==40. {near=.056;}
    if shape==41. {near=.132;}
    size=min(size,max(.01,at.y*near));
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
    let tint=elementTint(4.-kind);
    let hot=elementHot(4.-kind);
    let ink=vec3f(.059,.04,.129);
    let a=atan2(p.y,p.x+.00001)*.159155;
    var c=tint;
    if shape==40. || shape==41. {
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
        // Two tongues rise at different rates, with a cut-out ink contour.
        let h=p.y*.5+.5;
        let curl=sin(12.57*t-7.*h);
        let x=p.x+.25*curl*h+.07*sin(19.*t+16.*h);
        let flame=min(abs(x+.11)+.54*h,
            abs(x-.31)+.61*h+.06+.08*curl);
        let border=flame+.18*(1.-smoothstep(0.,.22,h));
        if border>.51 || h<.035 {discard;}
        c=select(ink,vec3f(.986,.153,.019),border<.465);
        if border<.37 {c=vec3f(1.,.55,.021);}
        if border<.24 {c=hot;}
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
        let vortex=shape==32.;
        let spin=a+.021*t;
        let spiral=fract(3.*(spin-.42*d));
        let shell=abs(d-.57);
        let arc=abs(d-.82+.085*sin(spin*18.85));
        let notch=fract(6.*spin);
        if d>.61 {
            if vortex {
                if spiral>.24*(1.-d)*2. {discard;}
                c=select(tint,hot,spiral<.037);
            }else{
                if arc>.065 || notch>.84 {discard;}
                c=select(ink,hot,arc<.042);
            }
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
            let flare=p+vec2f(.071*sin(11.*p.y+t*.32),.10);
            if abs(flare.x)+max(.51*flare.y,-flare.y)<.244 {c=vec3f(1.,.24,.044);}
            if abs(flare.x)+abs(flare.y+.072)<.141 {c=vec3f(1.,.95,.48);}
        }
        if kind==1. && d<.087 && !vortex {c=vec3f(1.);}
            if shell>.061 && shell<.13 && notch>.23 {c=hot;}
        }
    }
    return vec4f(c,1.);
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
        let fire=noise(p.xy*6.1+vec2f(0.,age*.04));
        let wash=smoothstep(.3,.83,fire);
        rgb=mix(base*.66,vec3f(1.,.196,.026),.26+.48*wash);
        stroke=min(front,abs(fire-.69)*.32);
    }
    let cog=abs(edge-.04-.06*abs(dial-.5));
    let line=min(min(edge,stroke),select(1.,cog,dial>.42));
    if line>.015 {return rgb;}
    if line>.011 {return tint*.34;}
    return select(tint,hot,line<.004);
}
