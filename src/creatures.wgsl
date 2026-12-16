// One solved palette per visible actor. Apply the same rigid transform
// to its enamel and its ink hull. The local position stays in bind space.
struct Creature {
    p: vec3f,
    n: vec3f,
    color: vec3f,
}
@group(1) @binding(15) var<storage,read> skeletons:array<vec4f>;
fn creaturePose(pos:vec3f,normal:vec3f,pigment:vec3f,id:f32,model:f32,t:Item,tm:f32)->Creature{
    let start=u32(t.size.y)+u32(-id-1.)*3u;
    let u=skeletons[start];let v=skeletons[start+1u];let w=skeletons[start+2u];
    let p=vec4f(pos,1.);
    var body=Creature(vec3f(dot(p,u),dot(p,v),dot(p,w)),
        vec3f(dot(normal,u.xyz),dot(normal,v.xyz),dot(normal,w.xyz)),pigment);
    if (model>=200. && model<208.) {return body;}
    let packed=u32(t.params.x);
    let recoil=f32((packed>>4u)&15u)/9.;
    let rage=f32((packed>>21u)&1u);
    let drive=max(smoothstep(.47,1.,t.params.y),recoil);
    if model==60. {
        // The mask cracks and the runes turn molten at half health.
        if pigment.b>.8 && pigment.g>.8 && pigment.r<.6 {
            body.color=mix(pigment,vec3f(1.,.221,.051),rage);
        }
    }else if pigment.r>.85 && pigment.b<.53 {
        let pulse=drive*(.57+.24*sin(tm*24.));
        let heat=select(0.,rage*(.36+.09*sin(tm*5.)),model==12. || model==13.);
        body.color=mix(body.color,vec3f(1.,.182,.044),max(heat,pulse));
    }
    if (model==12. || model==13. || model==60.) && t.params.y>0. {
        // Current climbs the dark armour seams as the limbs draw back.
        let weld=select(vec3f(1.,.28,.032),vec3f(.864,.31,1.),model==60.);
        let surge=fract(2.6*pos.z-t.params.y*2.);
        if pigment.r>.058 && pigment.r<.45 && surge<.19 {
            body.color+=weld*(.36+.56*drive);
        }
    }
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
    if r>=reach || r<=.59+.4*split || abs(streak)>=open*.056 {discard;}
    return vec4f(select(edge,paper,abs(streak)<.018),1.);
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
