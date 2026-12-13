// An eclipsed sun lights the upper slices of the same drifting cloud field.
fn courtSky(ray:vec3f,cover:f32,edge:f32,shadow:f32)->vec3f{
    let d=length(ray-normalize(vec3f(-.31,1.,.63)));
    let rim=1.-smoothstep(.003,.017,abs(d-.125));
    let flash=pow(max(0.,sin(game.clock.x*1.47)),28.);
    let halo=vec3f(1.,.298,.083)*exp(-3.75*d);
    var sky=mix(vec3f(.984,.335,.148),vec3f(.099,.071,.214),smoothstep(.02,.65,ray.z));
    sky+=halo*.58;
    sky=mix(vec3f(.044,.031,.097),sky,smoothstep(.12,.126,d));
    sky+=rim*vec3f(1.,.723,.265);
    let vapor=mix(vec3f(.416,.239,.359),vec3f(.097,.098,.207),shadow);
    let storms=vapor+vec3f(.17,.24,.33)*flash+halo*(1.-smoothstep(.76,.95,cover));
    return mix(sky,storms,smoothstep(.79-edge,.79+edge,cover)*smoothstep(.035,.27,ray.z));
}

fn inCourt(p:vec2f)->bool {
    return (abs(p.x)<62. && abs(p.y-752.)<62.) || (abs(p.x)<18. && abs(p.y-671.)<19.);
}

fn courtFloor(pos:vec2f)->vec3f {
    let tm=game.clock.x;
    let p=pos-vec2f(0.,752.);
    let d=length(p);
    let mark=paperAt(p*.069);
    let uv=p+mark.rg*.14;
    let stepUV=uv*vec2f(.152,.268);
    let tile=stepUV+vec2f(.5*floor(stepUV.y),0.);
    let st=abs(fract(tile)-.5);
    let groove=.5-max(st.x,st.y);
    let slab=mix(vec3f(.135,.129,.203),vec3f(.311,.288,.391),hash(floor(tile)));
    let base=mix(vec3f(.05,.044,.093),slab,plate(groove,.012,.006));
    var rock=base*(1.+.88*mark.r+.98*mark.b+.49*mark.g)+vec3f(.08,.067,.092)*(1.-plate(groove,.023,.006));
    let heat=noise(p*.32+tm*vec2f(.21,.13));
    let molten=mix(vec3f(1.,.172,.035),vec3f(1.,.879,.278),plate(heat,.64,.025));
    let channel=min(abs(d-20.),abs(d-50.));
    let edge=min(abs(d-34.),abs(d-9.));
    let axis=abs(atan2(p.x,p.y+.0001)*1.909859);
    let wedge=abs(fract(axis+.5)-.5)*d;
    let radial=select(100.,wedge*.52,d>9. && d<50.);
    let brass=min(min(radial,edge),abs(channel-1.21));
    if p.y< -61. {
        let stripe=min(abs(abs(p.x)-12.),abs(abs(p.x)-15.5));
        rock=mix(rock,vec3f(.766,.365,.132),1.-plate(stripe,.29,.026));
        rock+=vec3f(.8,.15,.024)*(1.-plate(stripe,.088,.021));
        let lamp=1.-smoothstep(0.,17.,length(vec2f(p.x,p.y+62.)));
        return rock+vec3f(.51,.112,.024)*lamp*lamp;
    }
    let stamp=abs(fract(axis*6.+.5)-.5);
    let etching=abs(edge-1.5+stamp*2.);
    let filigree=min(brass,select(8.,etching,stamp<.4));
    rock=mix(rock,vec3f(.833,.459,.177),1.-plate(filigree,.137,.025));
    let split=min(channel,abs(max(abs(p.x),abs(p.y))-57.));
    let light=1.-smoothstep(.4,3.15,split);
    rock+=vec3f(.59,.089,.027)*light*light*(.43+.57*heat);
    rock=mix(rock,molten,1.-plate(split,.66+.09*mark.r,.046));
    let wake=fract(.23*tm-.014*d);
    rock+=vec3f(.18,.83,1.)*(1.-plate(brass,.061,.02))*plate(wake,.74,.035);
    // The floor opens beneath the King. Sweep the heat into the seams
    // first, then a rim of white brass follows the widening eclipse.
    let gate=game.reserved.z;
    if gate>220. && gate<328. {
        let radius=length(p-vec2f(0.,5.));
        let charge=smoothstep(220.,242.,gate)*(1.-smoothstep(302.,328.,gate));
        let open=smoothstep(237.,268.,gate)*(1.-smoothstep(297.,324.,gate));
        let seam=radius-15.5*open+mark.r*.32;
        let tint=vec3f(1.,.218,.047);
        rock+=tint*charge*(1.-smoothstep(8.,31.,radius))*(.55+.55*heat);
        let abyss=vec3f(.045,.021,.113)+tint*(.15+.28*heat)*smoothstep(-6.,-.6,seam);
        rock=mix(rock,abyss,open*(1.-plate(seam,0.,.085)));
        let rim=abs(seam);
        rock+=tint*(1.-smoothstep(.21,3.4,rim))*charge;
        rock=mix(rock,vec3f(1.,.97,.68),charge*(1.-plate(rim,.36,.16)));
    }
    return rock;
}

fn enamel(o:Painted,base:vec3f)->vec3f{
    let model=o.info.y;let c=o.color;
    let t=game.reserved.z;
    let pos=o.world;
    let tm=game.clock.x;
    let relief=paperAt(vec2f(pos.x+pos.y,pos.z)*.069);
    var ink=base*(.92+relief.r*1.38+relief.b*.73);
    let flame=vec3f(1.,.193,.041);
    let firelight=1.-smoothstep(18.,26.,pos.z);
    let pulse=smoothstep(41.,84.,t)*(1.-smoothstep(173.,247.,t));
    let charge=step(.71,fract(.051*pos.z-tm*.44));
    ink+=vec3f(.42,.057,.022)*firelight*firelight;
    if c.r>.98 && c.g<.39 {
        ink=flame+vec3f(0.,.35,.12)*pulse;
    }else if c.r>.98 && c.g>.68 {
        ink=mix(ink,c,.48+.42*pulse);
    }else if c.b>.9 && c.g>.78 {
        ink=mix(vec3f(.132,.743,.97),vec3f(.78,1.,1.),charge);
    }
    if model==61. {
        let eye=length((o.local.xz-vec2f(0.,15.))*vec2f(.51,1.));
        let blaze=1.-smoothstep(0.,8.5,eye);
        ink+=vec3f(1.,.135,.023)*blaze*blaze*(.42+.79*pulse);
        if eye<3.88 && c.r<.17 {ink*=.36;}
        if eye<3.4 && c.r>.97 && c.g>.79 {ink=mix(flame,vec3f(1.,.97,.704),pulse);}
        ink+=vec3f(1.,.18,.037)*(1.-smoothstep(0.,1.44,o.local.x))*pulse;
    }
    if model==128. {
        // The two offerings wake up just ahead of the latch. Leave the
        // recessed hoods dark so the eye and fingers read at speed.
        let arm=smoothstep(31.,78.,t)*(1.-smoothstep(123.,172.,t));
        let light=vec3f(.11,.833,1.);
        let dist=length(o.local-vec3f(0.,-3.31,17.75));
        let spill=1.-smoothstep(.3,5.66,dist);
        let rate=.55+.13*sin(tm*3.6)+.51*arm;
        ink+=light*(spill*spill*rate);
        if o.info.x< -1. {ink=c*(.98+.24*rate)+.31*arm;}
        if c.b>.68 && c.g>.53 && c.r<.46 {ink=mix(light,vec3f(.84,1.,1.),arm*.87);}
    }
    if model==129. {
        let shine=dot(normalize(o.normal),normalize(normalize(eye()-pos)+vec3f(-.566,-.392,.726)));
        ink+=vec3f(1.,.65,.22)*.34*plate(shine,.955,.013);
        ink+=vec3f(.51,.17,.072)*pulse;
    }
    if model==66. {ink=mix(flame,vec3f(1.,.904,.465),step(0.,o.local.z));}
    return ink;
}
