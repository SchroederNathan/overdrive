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

fn cachePaint(o:Painted, base:vec3f)->vec3f {
    let kind=o.params.x;
    if kind<0. {return base;}
    let p=o.local;
    let tm=game.clock.x;
    let c=o.color;
    if o.info.y==41. {
        let index=floor((p.z-.56)/.14);
        let pulse=fract(.25*index-tm*1.75);
        if c.g>.96 && c.b>.96 {
            return mix(elementTint(kind),elementHot(kind),step(.71,pulse));
        }
        return base+elementTint(kind)*.28*step(.69,pulse)*step(.42,p.z);
    }
    let sweep=fract((p.x+.28*p.z)*.29-tm*.58);
    let glint=step(.94,sweep)+.4*step(.87,sweep);
    if c.g>.96 && c.b>.96 {return mix(c,vec3f(1.),step(.55,fract(tm*1.16)));}
    return base+vec3f(.28,.26,.2)*glint;
}

// The field is painted on walkable surfaces, so the ring follows slopes
// and breaks cleanly at the edge of elevated walkways.
fn groundField(o:Painted,base:vec3f)->vec3f {
    let kind=game.field.w;
    let p=(o.world.xy-game.field.xy)/17.;
    let d=length(p);
    let age=game.field.z;
    let wave=fract(age/42.);
    let front=select(wave,1.-wave,kind==3.);
    let limit=smoothstep(-2.,14.,age)*(1.-smoothstep(226.,242.,age));
    let edge=abs(d-.987*limit);
    // Skip the expensive angular work between bands. All distances are
    // measured in fractions of the actual 17m influence radius.
    if d>limit || (d>.18 && edge>.093 && abs(d-front)>.067) {return base;}
    let turns=atan2(p.y,p.x+.00001)*.159155;
    let dial=fract(turns*24.-age*.036);
    let tip=abs(dial-.5);
    var ripple=0.;
    if kind==1. {
        let tooth=abs(fract(36.*turns+floor(age*.34)*.241)-.5);
        ripple=.071*(tooth-.25);
    }else if kind==2. {
        ripple=.073*tip;
    }else{
        ripple=.034*sin(37.699*turns+.121*age);
    }
    let crest=abs(d-front-ripple);
    let halo=abs(d-.113-.011*sin(age*.17));
    let cog=abs(edge-.04-.06*tip);
    let line=min(min(edge,crest),min(halo,select(1.,cog,tip<.31)));
    if line>.008 {return base;}
    let tint=elementTint(kind);
    if line>.0065 {return tint*.29;}
    if line<.0024 && (dial>.32 || crest<.007) {return elementHot(kind);}
    return tint;
}
