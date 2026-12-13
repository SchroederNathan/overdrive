// Project the committed footprint into the ink on walkable surfaces.
// The near edge stays bright, even when a swell or slope hides a 3D stripe.
fn titanLane(q:vec2f, span:f32, gap:f32, rage:bool)->f32 {
    let main=abs(q.y)-2.3;
    let flanks=abs(abs(q.y)-gap)-1.15;
    return max(abs(q.x)-span,select(main,min(main,flanks),rage));
}
fn titanFloor(pos:vec3f, base:vec3f)->vec3f {
    let kind=abs(game.titan.w);
    let rage=game.titan.w<0.;
    let dt=game.sweep.w;
    let ring=kind==1. || kind==4.;
    let sweep=kind==5.;
    let last=select(select(0.,36.,sweep),select(30.,39.,kind==1.),ring);
    if dt>last+7. || pos.z>game.titan.z+4. {return base;}
    let delta=pos.xy-game.titan.xy;
    let axis=game.sweep.xy;
    let q=vec2f(dot(delta,axis),dot(delta,vec2f(-axis.y,axis.x)));
    let extent=game.sweep.z;
    let edge=vec2f(abs(q.x),abs(q.y));
    var field=0.;
    if ring {
        // Before Goliath strikes, keep the preview at the chassis.
        let radius=select(extent,3.8,dt<0. && kind==1.);
        field=abs(length(q)-radius)-.85;
    }else if kind==2. || kind==6. {
        field=titanLane(q,extent,select(7.5,10.,kind==6.),rage);
        if kind==6. {field=min(field,titanLane(q.yx,extent,10.,rage));}
    }else{
        // Fold four or six spokes onto the closest positive half-axis.
        var sector=select(edge.yx,edge,edge.x>=edge.y);
        if rage {
            let along=dot(edge,vec2f(.5,.8660254));
            if along>edge.x {sector=vec2f(along,abs(dot(edge,vec2f(-.8660254,.5))));}
            else {sector=edge;}
        }
        if sweep {
            field=max(sector.y-.84-sector.x*.024,sector.x-extent);
        }else{
            field=min(length(q)-extent,length(sector-vec2f(10.5,0.))-3.1);
        }
    }
    if field>2.6 {return base;}
    let court=kind>=5.;
    let ember=select(vec3f(1.,.185,.018),vec3f(.76,.14,1.),court);
    let white=select(vec3f(1.,.89,.44),vec3f(1.,.82,1.),court);
    let border=1.-smoothstep(.044,.132,abs(field));
    let heat=1.-smoothstep(-.72,2.6,field);
    if dt<0. {
        let hatch=step(.61,fract(dot(q,vec2f(.8,.5))-.033*dt));
        let locked=smoothstep(-27.,-3.,dt);
        let ink=step(field,0.)*(.13+.18*hatch+.17*locked);
        let warningTint=mix(base,base*vec3f(.35,.22,.44)+ember*.94,ink);
        return mix(warningTint,mix(ember,white,locked),border*.92)+ember*.084*heat;
    }
    let linger=1.-smoothstep(last,last+8.,dt);
    let wave=1.-smoothstep(0.,8.,dt);
    let lit=base+ember*heat*(.46+.57*wave);
    return mix(base,mix(lit,white,border*.66),linger);
}

// Inked slabs, molten projectiles, explosive geysers and the King's
// fractured prisms. Each shape is a single instanced vertical plane.
fn titanBurst(p:vec2f, shape:f32, seed:f32, age:f32)->vec4f {
    let ink=vec3f(.056,.029,.099);
    let amber=vec3f(1.,.38,.018);
    let bone=vec3f(1.,.973,.772);
    let violet=vec3f(.734,.091,1.);
    let t=fract(seed*.61803);
    let h=.5+.5*p.y;
    let x=p.x;
    var c=ink;
    if shape==43. {
        // A chipped basalt slab, split along a molten diagonal.
        let ridge=.12+.29*t;
        let seam=x+.32*h+.06*sin(13.*h+seed);
        let cut=abs(x)+.52*h+.14*step(.69,h)+.13*step(.56,h)*step(x,0.)-.922;
        let top=h-.97+.38*abs(x-ridge*.28);
        let face=max(cut,top);
        if face>0. {discard;}
        if face< -.062 {c=select(vec3f(.26,.11,.13),vec3f(.56,.19,.043),seam>.08);}
        if (face< -.043 && abs(seam)<.103) || (cut> -.19 && cut< -.077 && x>0.) {c=amber;}
        if (abs(seam)<.047 || h<.25*(1.-age)) && face< -.11 {c=bone;}
        if h>.55 && face< -.13 && abs(x+.043)<.07 {c=ink;}
    }else if shape==44. {
        // A dense rock at the bottom with asymmetric flame pennants.
        let v=vec2f(x,(h-.228)*3.82);
        let r=max(abs(dot(v,vec2f(.819,.574))),max(abs(v.x),abs(v.y+.21*v.x)));
        let tail=abs(x+.16*sin(10.*h+seed+age*9.))+.84*h;
        let tooth=.088*sin(x*13.+age*8.);
        if r>.67 && tail>.9+tooth {discard;}
        if tail<.8+tooth {c=vec3f(.99,.115,.013);}
        if tail<.63+tooth {c=amber;}
        if tail<.53 {c=bone;}
        if r<.66 {
            let crack=abs(v.y+.27*x-.086*sin(x*9.));
            c=select(ink,vec3f(.42,.075,.046),r<.51);
            if (r>.43 && r<.56) || crack<.079 {c=amber;}
            if crack<.04 || (r>.45 && r<.52 && v.y<0.) {c=bone;}
        }
    }else if shape==45. {
        // Expanding fork of flame with negative space between the jets.
        let bend=x+.08*sin(10.*h+11.*age+seed);
        let core=abs(bend)+.4*h-.384;
        let fan=abs(abs(bend)-.83*h)+.37*h-.21-.085*t;
        let crown=min(core,fan)+.077*step(.43,h)*sin(14.*h+age*9.);
        let rim=max(crown,h-.95+.066*sin(x*9.));
        if rim>0. {discard;}
        if rim< -.028 {c=vec3f(1.,.124,.017);}
        if rim< -.079 {c=amber;}
        if rim< -.126 {c=vec3f(1.,.84,.13);}
        if rim< -.19 {c=bone;}
    }else if shape==46. {
        // Forked lightning. The stepped spine stays attached to the strike.
        let n=h*8.;
        let k=floor(n);
        let bend=mix(hash(vec2f(k,seed)),hash(vec2f(k+1.,seed)),fract(n))-.5;
        let offset=(.07+.73*h)*bend;
        let fork=abs(abs(x)-h*.93)+h*.25-.19;
        let bolt=abs(x-offset)-(.23-.15*h)*(1.-age*.64);
        let d=min(fork,bolt);
        if d>0. {discard;}
        if d< -.026 {c=violet;}
        if d< -.056 {c=vec3f(1.,.7,1.);}
        if d< -.073 {c=vec3f(1.);}
    }else{
        // A hollow cut gem with an animated bevel and a suspended shard.
        let gem=abs(x)*.81+abs(h-.39)*1.35-.73;
        let notch=abs(x)*.98+abs(h-.42)*1.66-.38;
        let shard=abs(x)*1.2+abs(h-.42)*2.1;
        if gem>0. || (notch<0. && shard>.205) {discard;}
        if gem< -.043 {c=select(vec3f(.299,.031,.646),violet,x>0.);}
        if gem< -.139 && x>0. {c=vec3f(.145,.023,.275);}
        if (gem< -.057 && gem> -.113) || abs(notch)<.048 || shard<.137 {c=vec3f(1.,.83,1.);}
        if abs(h-age)<.043 && gem< -.051 {c=vec3f(1.);}
    }
    return vec4f(c,1.);
}
