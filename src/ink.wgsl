struct Frame {
    eye: vec4f,
    clock: vec4f,
    motion: vec4f,
    action: vec4f,
    marks: array<vec4f,3>,
    reserved: vec4f,
    joints: array<vec4f,108>,
}
@group(1) @binding(1) var<storage,read> game: Frame;
struct Vertex {
    @location(0) pos: vec4f,
    @location(1) norm: vec4f,
    @location(2) hull: vec4f,
    @builtin(instance_index) instance: u32,
}
struct Painted {
    @builtin(position) clip: vec4f,
    @location(0) normal: vec3f,
    @location(1) color: vec3f,
    @location(2) world: vec3f,
    @location(3) @interpolate(flat) info: vec3f,
    @location(4) local: vec3f,
}
fn rotate(p: vec2f,a:f32) -> vec2f {
    return vec2f(cos(a)*p.x-sin(a)*p.y,sin(a)*p.x+cos(a)*p.y);
}
fn aspect() -> f32 { return exact_globals.viewport.x/exact_globals.viewport.y; }
fn camera(world: vec3f) -> vec3f {
    let d = world-vec3f(game.eye.xy,1.65);
    let p = rotate(d.xy,game.eye.z);
    return vec3f(p.x,rotate(vec2f(p.y,d.z),-game.eye.w));
}
fn bone(i:u32, v:vec4f) -> vec3f {
    return vec3f(dot(v,game.joints[i]),dot(v,game.joints[i+1u]),dot(v,game.joints[i+2u]));
}
fn shift() -> vec3f {
    let tm = game.clock.x;
    let step = game.motion.z;
    let walk = game.motion.w;
    let lower=smoothstep(0.,5.,min(game.reserved.y,11.-game.reserved.y));
    return vec3f(.29*sin(tm*1.84)+1.23*sin(step)*walk-2.1*game.motion.x,
                 .23*cos(tm*1.5),
                 .258*sin(tm*2.31)+.72*cos(2.*step)*walk-1.53*game.motion.y-45.*lower);
}
fn transform(v:Vertex,line:bool) -> Painted {
    var o:Painted;
    let id=v.pos.w;
    var p=v.pos.xyz;
    var age=999.;
    var norm=v.norm.xyz;
    let rgb=u32(v.norm.w);
    if line { p+=v.hull.xyz*v.hull.w*1.17; }
    if id<0. {
        let mark=game.marks[exact_record(v.instance).word0];
        age=mark.w;
        let recoil=sin(age*.48)*exp(-age*.17);
        p=vec3f(p.x,rotate(p.yz,-recoil*.36));
        p+=mark.xyz+vec3f(0.,.23*recoil,0.);
    }
    var view=camera(p);
    var depth=.055;
    var f=1.94;
    if id>0. {
        let joint=(u32(id)-1u)*3u;
        p=bone(joint,vec4f(p,1.))+shift();
        norm=normalize(bone(joint,vec4f(norm,0.)));
        view=p;
        depth=.48*p.y+1.95;
        f=1.98;
    }
    o.clip=vec4f(view.x*f/aspect(),view.z*f,depth,view.y);
    o.color=vec3f(f32(rgb>>16u),f32((rgb>>8u)&255u),f32(rgb&255u))/255.;
    o.info=vec3f(id,age,v.hull.w);
    o.normal=norm;
    o.world=p;
    o.local=v.pos.xyz;
    return o;
}
@vertex fn project(v:Vertex) -> Painted { return transform(v,false); }
@vertex fn expand(v:Vertex) -> Painted { return transform(v,true); }
@fragment fn outline(o:Painted,@builtin(front_facing) face:bool) -> @location(0) vec4f {
    if face || o.info.z==0. {discard;}
    return vec4f(.062,.069,.095,1.);
}
fn hash(p:vec2f)->f32 {
    var f=fract(vec3f(p.xyx)*vec3f(.1031,.103,.0973));
    f+=dot(f,f.yzx+33.33);
    return fract((f.x+f.y)*f.z);
}
@fragment fn paint(o:Painted)->@location(0) vec4f {
    var n=normalize(o.normal);
    if o.info.x>0. && dot(o.world,n)>0. { n=-n; }
    let c=o.color;
    let id=o.info.x;
    let l=dot(n,normalize(vec3f(-.58,-.44,.82)));
    let grain=hash(o.clip.xy)-.5;
    var rgb=c;
    if id==0. {
        let d=length(o.world-vec3f(game.eye.xy,1.65));
        let ambient=vec3f(.60,.68,.80);
        rgb=c*(ambient+vec3f(.48,.365,.234)*smoothstep(-.31,.78,l));
        let fog=1.-exp(-.021*max(d-8.,0.));
        rgb=mix(rgb,vec3f(1.,.879,.746),fog*.92);
        rgb=mix(rgb,vec3f(.76,.835,.86),.055);
        for (var i=0u;i<3u;i++){
            let dist=length(o.world.xy-game.marks[i].xy);
            if o.world.z<.1 {rgb*=.78+.22*smoothstep(.23,.8,dist);}
        }
        rgb+=grain*.019;
    } else if id<0. {
        rgb=c*(.74+.38*smoothstep(-.3,.43,l));
        rgb+=vec3f(.95,.87,.56)*max(1.-o.info.y/5.,0.);
    } else {
        let view=normalize(-o.world);
        let rim=pow(1.-clamp(abs(dot(view,n)),0.,1.),3.);
        let band=.26*smoothstep(-.44,-.38,l)+.51*smoothstep(.10,.14,l)+.23*smoothstep(.58,.62,l);
        let shadow=vec3f(.6,.5,.55);
        let sun=vec3f(1.1,1.08,1.06);
        rgb=c*mix(shadow,sun,band)+vec3f(.025,.034,.06)*(1.-band);
        let halfSun=normalize(view+vec3f(-.58,-.44,.82));
        let high=dot(halfSun,n);
        let gloss=select(.07,.26,id<4.);
        rgb+=vec3f(.98,.95,.84)*(gloss*smoothstep(.958,.972,high)+.22*rim*max(0.,l+.18));
        if id==1. && abs(o.local.x)>3.35 && abs(o.local.x)<3.62 {
            let fleck=hash(floor(o.local.yz*9.));
            if fleck>.989 {rgb*=.78;}
        }
        // Animated bloom is painted into the prop near the pulse.
        rgb+=vec3f(.81,.43,.12)*max(0.,1.-game.clock.y/3.)*smoothstep(6.,22.,o.local.y);
        if id==1. && c.r>.9 && c.b>.74 { rgb=mix(rgb,c,.75); }
        rgb+=grain*.016;
    }
    if (c.g>.79 && c.b>.82 && c.r<.72) || id==36. { rgb=c; }
    return vec4f(rgb,1.);
}

@vertex fn fullscreen(@location(0) p:vec2f)->@builtin(position) vec4f { return vec4f(p,0.,1.); }
@vertex fn foreground(@location(0) p:vec2f)->@builtin(position) vec4f { return vec4f(p,1.,1.); }
@fragment fn sky(@builtin(position) p:vec4f)->@location(0) vec4f {
    let uv=p.xy/exact_globals.viewport;
    let h=clamp((.52-uv.y+game.eye.w)*1.86,0.,1.);
    return vec4f(mix(vec3f(1.,.925,.79),vec3f(.22,.69,.91),h)+.013*(hash(p.xy)-.5),1.);
}
@fragment fn hud(@builtin(position) p:vec4f)->@location(0) vec4f {
    let d=abs((p.xy-exact_globals.viewport*.5)*1080./exact_globals.viewport.y);
    let big=max(d.x,d.y);
    let small=min(d.x,d.y);
    if (big>6. && big<19. && small<2.5) || length(d)<3. {
        let core=(small<1.45 && big<18. && big>7.) || length(d)<1.9;
        return select(vec4f(0.,0.,.02,.84),vec4f(1.),core);
    }
    discard;
}
