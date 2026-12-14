// Positions are in metres except for the hand rig, in camera-space centimetres.
const SPARK_JOINT = 38u;
struct Frame {
    eye: vec4f, clock: vec4f, motion: vec4f, action: vec4f,
    lens: vec4f, condition: vec4f, status: vec4f, reserved: vec4f,
    field: vec4f, drive: vec4f, // charge, ignition, knockout, electric pulse
    titan: vec4f, sweep: vec4f,
    joints: array<vec4f,114>,
}
struct Item { at:vec4f, size:vec4f, params:vec4f }
@group(1) @binding(1) var<storage,read> game: Frame;
@group(1) @binding(2) var<storage,read> atlas: array<Item>;
@group(1) @binding(3) var letters: texture_2d<f32>;
@group(1) @binding(5) var linear_sampler: sampler;
@group(1) @binding(4) var shade_map: texture_2d<f32>;
@group(1) @binding(6) var pigments: texture_2d<f32>;
@group(1) @binding(14) var leaves: texture_2d<f32>;
struct Vertex {
    @location(0) pos: vec4f,
    @location(1) norm: vec4f,
    @location(2) hull: vec4f,
    @builtin(instance_index) instance: u32,
}
// See landscape::model_data. Keep the survey and the original hand rig
// full precision. The Blender kit shares the pose and shading code below.
struct KitVertex {
    @location(0) pos: vec3f,
    @location(1) face: u32,
    @location(2) pigment: u32,
    @location(3) hull: u32,
    @builtin(instance_index) instance: u32,
}
fn decodeKit(v:KitVertex)->Vertex {
    let held=(v.hull>>24u)!=0u;
    let id=(1.+f32(v.pigment>>24u))*select(-1.,1.,held);
    let paint=(v.pigment&255u)*65536u+(v.pigment&65280u)+((v.pigment>>16u)&255u);
    let line=select(select(1.,-1.,(v.face>>24u)!=0u),.088,held);
    return Vertex(vec4f(v.pos,id),vec4f(unpack4x8snorm(v.face).xyz,f32(paint)),
                  vec4f(unpack4x8snorm(v.hull).xyz,line),v.instance);
}
struct Painted {
    @builtin(position) clip: vec4f,
    @location(0) normal: vec3f,
    @location(1) color: vec3f,
    @location(2) world: vec3f,
    @location(3) @interpolate(flat) info: vec3f,
    @location(4) local: vec3f,
    @location(5) @interpolate(flat) params:vec4f,
    @location(6) border:vec3f,
}
fn rotate(p:vec2f,a:f32)->vec2f{
    return vec2f(cos(a)*p.x-sin(a)*p.y,sin(a)*p.x+cos(a)*p.y);
}
fn aspect()->f32 {return exact_globals.viewport.x/exact_globals.viewport.y;}
fn eye()->vec3f{return vec3f(game.eye.xy,game.lens.x);}
fn camera(world:vec3f)->vec3f{
    let d=world-eye();
    let p=rotate(d.xy,game.eye.z);
    let yz=rotate(vec2f(p.y,d.z),-game.eye.w);
    let xz=rotate(vec2f(p.x,yz.y),game.lens.y);
    return vec3f(xz.x,yz.x,xz.y);
}
fn clip(view:vec3f)->vec4f{
    return vec4f(game.lens.z*view.x/aspect(),game.lens.z*view.z,.065,view.y);
}
fn unpack(v:f32)->vec3f{
    let c=u32(v);
    return vec3f(f32(c>>16u),f32((c>>8u)&255u),f32(c&255u))/255.;
}
fn hash(p:vec2f)->f32{
    var f=fract(vec3f(p.xyx)*vec3f(.1031,.103,.0973));
    f+=dot(f,f.yzx+33.33);
    return fract((f.x+f.y)*f.z);
}
fn noise(p:vec2f)->f32{
    let i=floor(p);let u=fract(p);let a=u*u*(3.-2.*u);
    return mix(mix(hash(i),hash(i+vec2f(1.,0.)),a.x),mix(hash(i+vec2f(0.,1.)),hash(i+1.),a.x),a.y);
}
fn bone(i:u32,v:vec4f)->vec3f{
    return vec3f(dot(v,game.joints[i]),dot(v,game.joints[i+1u]),dot(v,game.joints[i+2u]));
}
fn shift()->vec3f{
    let tm=game.clock.x;let step=game.motion.z;let walk=game.motion.w;
    let cinematic=smoothstep(1.,21.,game.reserved.z)*(1.-smoothstep(319.,350.,game.reserved.z));
    let lower=max(cinematic,smoothstep(0.,5.,min(game.reserved.y,11.-game.reserved.y)));
    let fall=select(0.,smoothstep(2.,36.,game.condition.x),game.condition.z==0.);
    let speed=smoothstep(6.,17.,game.condition.y);
    return vec3f(.29*sin(tm*1.84)+1.23*sin(step)*walk-2.1*game.motion.x+26.*fall,
                 .23*cos(tm*1.5),
                 .258*sin(tm*2.31)+.72*cos(2.*step)*walk-1.53*game.motion.y-45.*lower-2.8*speed-114.*fall);
}
@vertex fn projectKit(v:KitVertex)->Painted{return transform(decodeKit(v),false);}
@vertex fn expandKit(v:KitVertex)->Painted{return transform(decodeKit(v),true);}
@vertex fn project(v:Vertex)->Painted{return transform(v,false);}
@vertex fn expand(v:Vertex)->Painted{return transform(v,true);}
fn transform(v:Vertex,line:bool)->Painted{
    var o:Painted;
    var id=v.pos.w;var p=v.pos.xyz;var n=v.norm.xyz;
    var color=unpack(v.norm.w);var model=-1.;
    let tm=game.clock.x;
    o.local=p;
    o.border=v.hull.xyz;
    if id<0.{
        let t=atlas[exact_record(v.instance).word0];
        model=t.size.w;
        o.params=t.params;
        let creature=model<14. || model==60.;
        let scale=select(t.size.xyz,vec3f(t.size.x),creature);
        if model==30. && t.params.x>=30. {
            o.clip=powerPlate(t,p);
            o.info=vec3f(id,model,0.);
            o.normal=vec3f(0.,0.,1.);
            return o;
        }
        if model==31. && t.params.x<0. {
            p=grapple_cable(p,t);
            color=unpack(t.params.y);
        }else if model==31.{
            let d=scale-t.at.xyz;
            let forward=normalize(d+vec3f(0.,0.,.0001));
            let ax=normalize(cross(forward,select(vec3f(0.,0.,1.),vec3f(1.,0.,0.),abs(forward.z)>.98)));
            let side=cross(forward,ax);
            p=t.at.xyz+d*(p.y+.5)+(ax*p.x+side*p.z)*t.params.x;
            color=unpack(t.params.y);
        }else{
            if line{
                // Keep silhouettes legible at gameplay distance without filling
                // the gaps in small, distant fittings and cables.
                let stroke=select(.0029,.0021,model>=14.);
                let thickness=clamp(length(t.at.xyz-eye())*stroke,.006,.115);
                let fullInk=creature || (model>=61. && model<=65.) || model==128. || model==129.;
                let weight=select(1.-smoothstep(84.,112.,length(t.at.xy-game.eye.xy)),1.,fullInk);
                p+=v.hull.xyz*thickness*weight/max(scale,vec3f(.01));
            }
            if creature {
                let pose=creaturePose(p,n,color,id,model,t,tm);
                p=pose.p; n=pose.n; color=pose.color;
                if game.reserved.z>=242. {
                    let rise=smoothstep(242.,select(282.,303.,model==60.),game.reserved.z);
                    p.z-=(1.-rise)*(1.37+2.6/scale.z);
                }
            }
            // The matching pivots live in art/basin.py. Pose before scale so
            // a larger wheel still seats precisely in both bearings.
            if (model==71. || model==77.) && id== -2. {
                let hub=vec2f(0.,select(4.12,9.41,model==77.));
                let spin=tm*select(.54,-.24,model==77.);
                p=vec3f(rotate(p.xz-hub,spin)+hub,p.y).xzy;
                n=vec3f(rotate(n.xz,spin),n.y).xzy;
            }else if model==27. && id== -4. {
                // The two falls meet the trolley on the same stationary
                // X axis. world/grips.rs rotates the grapple about it too.
                let hub=vec2f(0.,21.72);
                p=vec3f(p.x,rotate(p.yz-hub,t.params.y)+hub);
                n=vec3f(n.x,rotate(n.yz,t.params.y));
            }else if model==74. {
                if id<= -2. && id>= -4. {
                    let hub=vec2f((-id-3.)*2.11,-6.471);
                    let spin=tm*select(6.2,-7.1,id== -3.);
                    p=vec3f(rotate(p.xz-hub,spin)+hub,p.y).xzy;
                    n=vec3f(rotate(n.xz,spin),n.y).xzy;
                }else if id== -5. {
                    let loose=max(0.,p.x-(9.36+(p.z+2.)*.93));
                    p.y+=loose*.176*sin(tm*4.+t.at.y-p.x*1.47);
                    p.z+=loose*.056*cos(tm*5.7-p.x*2.);
                }
                // Both cable ends lie on the same axis through the keel.
                let anchor=vec2f(0.,-8.52);
                let sway=t.params.y;
                p=vec3f(p.x,rotate(p.yz-anchor,sway)+anchor);
                n=vec3f(n.x,rotate(n.yz,sway));
                if color.r>.83 && color.g<.26 && color.b<.18 {
                    if t.params.x==1. {color=vec3f(.071,.587,.571);}
                    if t.params.x==2. {color=vec3f(.885,.441,.105);}
                }
            }else if model==75. && id== -2. {
                let pull=max(0.,p.x-1.36);
                p.y+=pull*.164*sin(tm*3.9-p.x+t.at.y);
                p.z+=pull*.093*sin(tm*5.1-p.x*1.7+t.at.y);
            }else if model==130. && id<= -4. {
                // Each cup swings on its own brass ring. The two rows use
                // different axes, and keep the same wind as the awnings.
                let peg=select(2.131,2.671,id== -5.);
                let cup=round(p.x*3.21);
                let swing=.173*sin(3.62*tm+t.at.y+peg*5.+cup*.87)+.059*sin(6.16*tm+cup);
                p=vec3f(p.x,rotate(p.yz-vec2f(0.,peg),swing)+vec2f(0.,peg));
                n=vec3f(n.x,rotate(n.yz,swing));
            }else if model==131. && id== -2. {
                let flow=sin(tm*2.71+t.at.y+1.57*p.x);
                let slack=1.-smoothstep(.04,.87,abs(p.y));
                p.z+=flow*(.017*slack+.011*smoothstep(.89,1.04,abs(p.y)));
                p.y+=.039*flow*(1.-smoothstep(2.27,2.43,p.z));
            }else if model==131. && id== -3. {
                let pivot=vec2f(-.889,2.106);
                let swing=.121*sin(tm*2.71+t.at.y-2.06);
                p=vec3f(p.x,rotate(p.yz-pivot,swing)+pivot);
                n=vec3f(n.x,rotate(n.yz,swing));
            }else if model==128. && id< -1. {
                let angle=tm*select(.26,-.43,id== -3.);
                let heart=vec2f(0.,17.752);
                p=vec3f(rotate(p.xz-heart,angle)+heart,p.y).xzy;
                n=vec3f(rotate(n.xz,angle),n.y).xzy;
                p.z+=.27*sin(tm*1.8+t.at.x);
            }else if model==80. {
                // Interpolate both horizontal and vertical cable distances.
                let run=sin(tm*.19+t.at.x*.063);
                // Seat both roller wheels on the sloping line, leaving
                // the hanging basket upright between its two hangers.
                p.z+=p.x*(t.params.y/t.params.x)*smoothstep(-1.54,-.37,p.z);
                p.x+=run*t.params.x/scale.x;
                p.z+=run*t.params.y/scale.z;
            }else if model==82. && id< -1. {
                let turn=select(.49,-.23,id== -3.)*tm;
                p=vec3f(rotate(p.xy,turn),p.z+.16*sin(1.7*tm+t.at.x+id));
                n=vec3f(rotate(n.xy,turn),n.z);
            }else if model==88. {
                let hem=max(0.,-p.z-1.53*(1.-p.x*p.x/30.25));
                p.y+=.42*hem*sin(tm*4.2-p.x*1.4+t.at.x);
            }else if model==89. {
                // The CPU supplies the actual tangent and roll of this bird.
                // Short volleys on the climb, long glides on the descent.
                let beat=tm*21.6+t.params.x;
                let lift=smoothstep(-.22,.29,t.params.z);
                let effort=smoothstep(.28,1.04,sin(tm*2.13+t.params.x)+.72*lift);
                let side=sign(p.x);
                if id== -2. || id== -3. {
                    if id== -3. {
                        // The outer feathers trail the wrist on the recovery
                        // stroke. Leave the common edge fixed at the fold.
                        let flex=smoothstep(.395,.52,abs(p.x));
                        let lag=-side*flex*(.19+effort*(.14+.42*cos(beat)));
                        let wrist=vec3f(.39*side,.063,.057);
                        let sweep=-side*flex*effort*(.107+.105*cos(beat));
                        let q=p-wrist;
                        p=vec3f(rotate(q.xz,lag),q.y).xzy;
                        p=vec3f(rotate(p.xy,sweep),p.z)+wrist;
                        n=vec3f(rotate(n.xz,lag),n.y).xzy;
                        n=vec3f(rotate(n.xy,sweep),n.z);
                    }
                    let swing=side*(.121+.037*sin(beat*.29)+effort*(.083+.753*sin(beat)));
                    let root=vec2f(.05*side,.023);
                    p=vec3f(rotate(p.xz-root,swing)+root,p.y).xzy;
                    n=vec3f(rotate(n.xz,swing),n.y).xzy;
                }else if id== -4. {
                    let flare=side*(.175*abs(t.params.y)-.073*lift);
                    let droop=.198*t.params.z+.052*sin(beat*.41);
                    let tail=vec3f(0.,-.174,.006);
                    p=vec3f(rotate(p.xy-tail.xy,flare),p.z-tail.z);
                    p=vec3f(p.x,rotate(p.yz,droop))+tail;
                    n=vec3f(rotate(n.xy,flare),n.z);
                    n=vec3f(n.x,rotate(n.yz,droop));
                }
                p=vec3f(rotate(p.xz,t.params.y),p.y).xzy;
                n=vec3f(rotate(n.xz,t.params.y),n.y).xzy;
                p=vec3f(p.x,rotate(p.yz,t.params.z));
                n=vec3f(n.x,rotate(n.yz,t.params.z));
            }else if model>=90. && model<=97. {
                let tree=model<=93.;
                let breeze=tm*1.77+t.at.y*.29+t.at.x*.14;
                let gust=sin(breeze+p.z*.92)+.32*sin(breeze*2.5+p.x);
                if tree && id< -2. {
                    // Drop leaf fronds and bark grooves before the canopy
                    // switches to its common outer silhouette.
                    o.params.w=min(t.params.w,-smoothstep(56.,82.,distance(t.at.xy,eye().xy)));
                }
                if tree {
                    // Wind bends the trunk first, with extra flutter at the
                    // outer leaves. Pendants swing more slowly than the fans.
                    let arc=smoothstep(.72,4.8,p.z);
                    p.x+=.108*arc*gust;
                    p.y+=.035*arc*sin(.83*breeze-.58*p.z);
                    if id== -3. || id== -6. {p.z+=.029*sin(3.8*breeze+5.7*p.x+3.*p.y);}
                    if id== -4. && model!=93. {p.x+=.071*sin(.98*breeze+p.x+.74*p.z);}
                } else if id== -2. {
                    p.x+=.093*gust*max(p.z,0.);
                    p.z+=.035*gust*abs(p.y);
                }
            }else if model==161. {
                let f=p.x;
                let fall=t.params.z*select(1.,1.17,id== -2.);
                p.x=f-.5;
                p.z+=p.x*t.params.y-4.*f*(1.-f)*fall;
                n.x-=n.z*(t.params.y+8.*fall*p.x);
            }else if model==162. || model==163. {
                // Both pivots are at the cable. The glass hangs as one
                // weight. Cloth bends around its cross stitch in the gust.
                let phase=tm*1.71+dot(t.at.xy,vec2f(.15,.27));
                if model==162. {
                    let swing=.077*sin(phase)+.035*sin(phase*.56);
                    p=vec3f(p.x,rotate(p.yz,swing));
                    n=vec3f(n.x,rotate(n.yz,swing));
                }else{
                    let hem=max(-p.z-.05,0.);
                    let sweep=.166*sin(phase)+.105*sin(phase*1.9+hem*3.71);
                    let twist=hem*(.31*sin(phase*1.55)+.136);
                    p=vec3f(rotate(p.xy,twist),p.z);
                    n=vec3f(rotate(n.xy,twist),n.z);
                    p=vec3f(p.x,rotate(p.yz,sweep));
                    n=vec3f(n.x,rotate(n.yz,sweep));
                }
            }else if model==157. {
                // Keep the stem and the folded petal tips attached to the
                // same fan. Only the meniscus stays at the water level.
                let range=distance(eye().xy,t.at.xy);
                let wake=playerWake(range);
                let roll=sin(tm*2.27+t.at.x*1.36+t.at.y*.7);
                let wave=sin(range*12.1-tm*7.9);
                let height=max(.012,p.z);
                if id!= -2. {
                    p.z+=min(height*.37,.005)*roll+.006*wake*wave;
                    p.x+=height*wave*wake*.24;
                }
                p.x+=.021*roll+.057*wake*wave;
                p.y+=.016*sin(tm*1.82+t.at.y+range*.01);
            }else if model==158. {
                let bend=max(p.z,0.);
                let phase=t.at.y*.93+t.at.x*.37+tm*2.04;
                let gust=sin(phase)+.27*sin(phase*2.31+bend);
                p.x+=bend*bend*(.044*gust+.013*sin(phase+p.x*6.));
                p.y+=bend*bend*.025*sin(phase*.79);
            }else if model==101. && id== -2. {
                // The punt is lashed to the pile. Ripples spread away
                // from its chines in the horizontal plane of the pool.
                let swell=.5+.5*sin(2.4*tm+t.at.x+p.x*1.83+p.y);
                p=vec3f(p.xy*(.985+.083*swell),p.z);
                color=mix(vec3f(.202,.797,.866),vec3f(.93,1.,1.),swell);
            }
            if (model==118. || model==119.) && id== -3. {
                p.x+=.0024*sin(2.36*tm+p.z*7.2+t.at.y);
                p.y+=.0035*sin(1.57*tm+p.x*23.+p.z*6.);
            }
            if model>=102. && model<=117. {
                if id== -3. {
                    let flutter=.063*sin(tm*2.8+p.x*2.25+t.at.x)+.028*sin(tm*5.1+p.y*4.);
                    p.z+=flutter;
                    p.y+=flutter*.67;
                }else if id== -4. {
                    let hub=vec2f(0.,16.04);
                    let spin=tm*.424+t.at.y;
                    p=vec3f(hub+rotate(p.xz-hub,spin),p.y).xzy;
                    n=vec3f(rotate(n.xz,spin),n.y).xzy;
                }else if id== -6. || id== -8. {
                    let pump=model==104.;
                    let hub=vec2f(0.,select(8.04,9.36,pump));
                    let swing=select(-tm*select(.19,.01583,id== -8.)+t.at.x,.42*sin(tm*1.83+t.at.y)+.051*sin(tm*13.),pump)*sign(-p.y);
                    p=vec3f(hub+rotate(p.xz-hub,swing),p.y).xzy;
                    n=vec3f(rotate(n.xz,swing),n.y).xzy;
                }else if id== -10. || id== -11. {
                    // Flat relief. Spin the extractor underneath its grille.
                    // Undo the host's orientation for the enamel north point.
                    let angle=select(-tm*2.6+t.at.y,t.at.w,id== -11.);
                    p=vec3f(rotate(p.xy,angle),p.z);
                }
            }
            if model==65. || (model==68. && o.local.y< -.47 && o.local.z>4.8) {
                let hub=vec2f(0.,select(0.,6.57,model==68.));
                let angle=tm*select(t.params.x,1.44,model==68.);
                p=vec3f(rotate(p.xz-hub,angle)+hub,p.y).xzy;
                n=vec3f(rotate(n.xz,angle),n.y).xzy;
            }
            if model==70. && abs(o.local.x)<.72 && o.local.z>1.6 {
                p.z+=.19*sin(tm*1.8+t.at.y);
            }
            if model==59. {
                let gust=t.at.y*.138+t.at.x*.076+tm*1.3;
                if id== -2. {
                    let area=u32(t.params.x);
                    let dye=array<vec3f,4>(vec3f(.969,.223,.133),vec3f(.054,.699,.755),vec3f(1.,.415,.087),vec3f(.671,.217,.721))[area];
                    let stripe=array<vec3f,4>(vec3f(1.,.944,.748),vec3f(1.,.756,.17),vec3f(.181,.337,.472),vec3f(1.,.828,.247))[area];
                    color=select(select(dye,dye*.624,color.r<.79),stripe,color.g>.85);
                    let flap=tm*4.3-p.x*3.18+sin(gust)*.57;
                    let flex=max(0.,p.x-.066);
                    p.y+=flex*.117*sin(flap);
                    p.z+=flex*.047*cos(flap+.92);
                    n=normalize(n+vec3f(.312*flex*cos(flap)*n.y,0.,0.));
                }else if id== -3. {
                    let spin=tm*2.94-.734*cos(gust)+t.at.y;
                    p=vec3f(rotate(p.xy,spin),p.z);
                    n=vec3f(rotate(n.xy,spin),n.z);
                }else if id== -4. {
                    o.params.w=min(t.params.w,-smoothstep(42.,66.,distance(t.at.xy,eye().xy)));
                }
            }
            if model==55. {
                let t0=fract(color.r+tm*(.92+.41*fract(color.r*51.)));
                let arc=fract(color.r*23.);
                p.z+=4.*t0*(1.-t0)*(.38+arc*1.27);
                p.y-=t0*(.32+arc*1.86);
                p.x+=t0*1.4*(fract(color.r*83.)-.5);
                color=vec3f(.86,.992,1.);
            }
            // The turbine, four pressure gauges and bell use the same
            // local bearings as the exported assembly in art/updraft.py.
            if model==137. && id== -2. {
                let spin= -4.8*tm;
                p=vec3f(rotate(p.xy,spin),p.z);
                n=vec3f(rotate(n.xy,spin),n.z);
            }else if (model==137. || model==138.) && id== -3. {
                let axle=select(vec2f(1.76,.301),vec2f(3.04,1.075),model==138.)*vec2f(sign(p.x),1.);
                let swing=.274*sin(tm*4.3+t.at.y+axle.x)+.037*sin(29.*tm);
                p=vec3f(rotate(p.xz-axle,swing)+axle,p.y).xzy;
                n=vec3f(rotate(n.xz,swing),n.y).xzy;
            }else if model==140. && id== -4. {
                let hinge=vec2f(0.,-.473);
                let swing=.192*sin(tm*3.81+t.at.x);
                p=vec3f(rotate(p.xz-hinge,swing)+hinge,p.y).xzy;
                n=vec3f(rotate(n.xz,swing),n.y).xzy;
            }
            if model==155. && id== -3. {
                // Prayer ribbons are sewn to the lower cord.
                let loose=clamp((-p.z-.756)*4.74,0.,1.);
                let wind=sin(t.at.x*.39+p.x*6.3+tm*3.637);
                p.y-=loose*(.034+.075*wind);
                n.z+=n.y*loose*.42*wind;
            }
            // High gates. Each mechanism has a fixed attachment and
            // follows the simulation clock even during a slow fall.
            if model==142. && id== -2. {
                let free=clamp((p.x+3.561)/2.96,0.,1.);
                let phase=tm*6.2-p.x*3.52+t.at.x;
                p.y+=free*(.312*sin(phase)+.28*sin(tm*1.74));
                p.z+=free*.193*cos(phase+.681);
                n.x+=free*.72*cos(phase)*n.y;
            }else if model==142. && id== -3. {
                let pivot=vec2f(4.046,0.);
                let turn=tm*3.27+.41*sin(tm*1.67+t.at.y);
                p=vec3f(rotate(p.xy-pivot,turn)+pivot,p.z);
                n=vec3f(rotate(n.xy,turn),n.z);
            }else if model==143. && id== -3. {
                let pivot=vec2f(0.,12.34);
                let spin=tm*.446+.512*sin(tm*1.42+t.at.x);
                p=vec3f(p.x,rotate(p.yz-pivot,spin)+pivot);
                n=vec3f(n.x,rotate(n.yz,spin));
            }else if model==144. && id== -2. {
                let free=clamp((6.29-p.z)*.25,0.,1.);
                let phase=tm*2.84+p.z*2.52+p.x*.8;
                p.y+=sign(p.y)*free*(.272+.211*sin(phase));
                n.z+=abs(n.y)*free*.43*cos(phase);
            }else if model==144. && id== -3. {
                let bell=vec2f(sign(p.x)*5.841,10.031);
                let sway=.093*sin(tm*2.89+sign(p.x)*1.58);
                p=vec3f(rotate(p.xz-bell,sway)+bell,p.y).xzy;
                n=vec3f(rotate(n.xz,sway),n.y).xzy;
            }
            if model==134. && id== -4. {
                let hub=vec2f(-.344,1.607);
                let spin=tm*(2.21+fract(t.params.x*.73)*2.63)+t.at.y;
                p=vec3f(rotate(p.xz-hub,spin)+hub,p.y).xzy;
                n=vec3f(rotate(n.xz,spin),n.y).xzy;
            }
            if model==132. && id== -6. {
                let axle=vec2f(-1.412,3.815);
                let swing=.146*sin(tm*2.07+t.at.y)*(.72+.28*sin(tm*.57+t.at.x));
                p=vec3f(rotate(p.xz-axle,swing)+axle,p.y).xzy;
                n=vec3f(rotate(n.xz,swing),n.y).xzy;
            }
            if model==37.&&id== -4. {
                p=vec3f(rotate(p.xz-vec2f(0.,13.),tm*.74)+vec2f(0.,13.),p.y).xzy;
            }
            if model==36. && id< -1. {
                // The switchboard uses one instance for the case, letters,
                // arrow and up to three seven-segment digits (art/frontier.py).
                let part=u32(-id-1.);
                if part<=21u {
                    let m=u32(abs(t.params.x));
                    let place=(part-1u)/7u;
                    let digit=(m/array<u32,3>(1u,10u,100u)[place])%10u;
                    let mask=array<u32,10>(63u,6u,91u,79u,102u,109u,125u,7u,127u,111u)[digit];
                    if (mask & (1u<<((part-1u)%7u)))==0u {color=vec3f(.153,.198,.26);}
                    if m<100u {
                        if place==2u {p.x=0.;}else{p.y=p.y*1.36+.333;}
                    }
                }else if part==22u && t.params.x<0. {
                    p=vec3f(p.x,-4.47-p.y,-p.z);
                    n=vec3f(n.x,-n.y,-n.z);
                }else if part==24u {
                    let h=t.at.y+34.*sin(.016*t.at.x)+13.*sin(.041*t.at.x);
                    if h<150. {color=vec3f(.119,.71,.706);}
                    if h>=378. {color=vec3f(.871,.325,.114);}
                    if h>=612. {color=vec3f(.489,.373,.82);}
                }
            }
            if model==18. || (model>=48. && model<=50.) {
                o.params.y=scale.z;
            }
            if model==19. {
                // Paint in metres across the whole face. Using the rib's
                // own normals would break the print at every bevel.
                let side=abs(p.x)>abs(p.y);
                let across=select(-p.x*scale.x*sign(p.y),p.y*scale.y*sign(p.x),side);
                o.local=vec3f(across,p.z*scale.z,p.z);
                let inward=select(p.y,p.x,side);
                let mural=((t.params.z<0.)==side) && inward*t.params.y>0.;
                o.params.y=select(0.,abs(t.params.y),mural);
                o.params.z=abs(t.params.z);
            }
            if model==21. {
                // Physical panel width and height keep circles round even on
                // very tall landings and very shallow Court lintels.
                let width=select(scale.x,scale.y,abs(n.x)>.7);
                o.params=vec4f(width,select(scale.z,scale.y,n.z>.99),t.params.x,t.params.w);
            }
            if model==38. {
                // The stems sit across the rock bevel. Only the hanging
                // tips can sway, even on a deep, wide shelf.
                let hanging=max(0.,-p.z-.12);
                p.y-=hanging*.047*sin(tm*1.33+t.at.x+p.z)/scale.y;
            }
            if model==14. {
                if t.params.x<0. {color*=.44;}
                if color.r>.85&&color.g>.6&&color.b<.25 {
                    if t.params.x==0. {color=vec3f(.275,.65,.79);}
                    if t.params.x==2. {color=vec3f(.79,.415,1.);}
                }
            }
            if model==16. && t.params.x==1. {
                p=vec3f(rotate(p.xz,tm*.48),p.y).xzy;
                p.z+=.14*sin(tm*1.4+t.at.y);
            }
            if model==22.||model==23. {p.x+=.035*p.z*sin(tm*2.+t.at.y+p.z);}
            if model==30.&&t.params.x>=3. {
                p=vec3f(p.x,p.z-.5,0.);
                n=vec3f(0.,0.,1.);
            }
            if model>=42. && model<=47. {
                let bend=select(.15,.016,model==45.);
                let wave=sin(dot(t.at.xy+p.xy,vec2f(.92,.44))+tm*2.1)+.39*sin(t.at.y*3.1-tm*3.);
                p.x+=bend*wave*max(0.,p.z);
                p.y+=bend*.37*wave*max(0.,p.z);
            }
            p*=scale;
            p=t.at.xyz+vec3f(rotate(p.xy,-t.at.w),p.z);
            n=n/max(scale,vec3f(.01));
            n=vec3f(rotate(n.xy,-t.at.w),n.z);
            if model==157. && id== -2. {
                p=vec3f(p.xy+TOWARDS_SHADOW*.024,p.z);
            }
            if model==15. || model==24. || model==35. || (model>=118. && model<=121.) || (model>=51. && model<=53.) || model==88. || model==94. || model==95. || model==135. || model==136. || (model>=152. && model<=156.) || model==158. || model==159. || (model>=42. && model<=47. && model!=45.) || (model==30. && (t.params.x==4. || t.params.x==5. || t.params.x==9. || t.params.x==10.)) {
                p.z+=dot(t.params.yz,p.xy-t.at.xy);
                n=vec3f(n.xy-n.z*t.params.yz,n.z);
            }
            n=normalize(n);
        }
    }
    if id>0.{
        let joint=(u32(id)-1u)*3u;
        if line&&model<0. {p+=v.hull.xyz*v.hull.w*1.17;}
        p=bone(joint,vec4f(p,1.))+shift();
        n=normalize(bone(joint,vec4f(n,0.)));
        o.clip=vec4f(p.x*1.98/aspect(),p.z*1.98,.48*p.y+1.95,p.y);
    }else{
        o.clip=clip(camera(p));
    }
    o.info=vec3f(id,model,v.hull.w);
    o.world=p;o.color=color;o.normal=n;
    return o;
}
// A warm scanning edge resolves each silhouette from its feet upward.
// Use the same rest-space pattern for the ink hull and the paint pass.
fn arrival(o:Painted)->f32{
    let cell=floor(o.local*24.);
    let stipple=hash(cell.xy+cell.z*vec2f(17.,7.));
    let stagger=fract(o.info.y*.618)*3.;
    return (game.action.z-stagger)/15.-o.local.z+.12*(stipple-.5);
}
// Interleaved gradient noise gives the solid and its ink the same coverage.
// Screen coordinates stay fixed between frames and never animate the mesh.
fn faded(o:Painted)->bool {
    var fade=-o.params.w;
    // Keep the solid trunk as a landmark. Ease away leaves and hanging
    // fruit as they pass the lens during a slide, mantle or swing.
    if o.info.y==158. || (o.info.y>=90. && o.info.y<=93. && o.info.x< -1. && o.info.x!= -5.) {
        fade=max(fade,1.-smoothstep(.38,.73,distance(o.world,eye())));
    }
    if fade<=0. || o.info.y<14. || o.info.y==30. || o.info.y==31. || o.info.y==60. {return false;}
    let dither=fract(52.9829189*fract(dot(floor(o.clip.xy),vec2f(.06711056,.00583715))));
    return dither < fade;
}
@fragment fn outline(o:Painted,@builtin(front_facing) face:bool)->@location(0) vec4f{
    if face||o.info.z<=0.||faded(o) {discard;}
    if game.action.z<24. && o.info.y>=0. && o.info.y<14. && arrival(o)<.045 {discard;}
    let tone=vec3f(.049,.058,.092);
    if o.info.x>0. {return vec4f(tone,1.);}
    return vec4f(scatter(tone,o.world,length(o.world-eye()),o.clip.xy),1.);
}
// Short transitions soften the edges of a printed colour plate. Keep the
// pigment and fog separate so neither gets posterised along with the light.
fn plate(value:f32,edge:f32,width:f32)->f32{
    return smoothstep(edge-width,edge+width,value);
}
// Keep the indigo in shaded ink while giving the sunlit paint a warmer lift.
fn printColor(c:vec3f)->vec3f {
    let y=dot(c,vec3f(.299,.587,.114));
    let pigment=mix(vec3f(y),c,1.062);
    let tint=mix(vec3f(-.012,-.009,.004),vec3f(.017,.012,.004),smoothstep(.15,.74,y));
    return pigment+tint+game.reserved.w*vec3f(.025,.009,.022)*(1.-y);
}
fn cel(light:f32,width:f32)->f32{
    return .29*plate(light,-.24,width)+.50*plate(light,.135,width)+.21*plate(light,.61,width);
}
@fragment fn shadow(o:Painted)->@location(0) vec4f{
    let p=o.local.xz-vec2f(0.,.5);
    if o.params.x==10. {
        let q=p*vec2f(2.56,1.96);
        let shoe=min(length(vec2f(abs(q.x)-.864,q.y)),length(q-vec2f(0.,.612)));
        let d=min(shoe-.149,length(q)-.312);
        return vec4f(.054,.036,.087,.29*(1.-smoothstep(.013,.19,d))+.281*(1.-smoothstep(.01,.063,d)));
    }
    if o.params.x==11. {
        let q=p*vec2f(4.56,2.64);
        let canopy=length(abs(q-vec2f(0.,.018))-vec2f(1.848,.879));
        let bench=length(abs(q+vec2f(0.,.1665))-vec2f(1.149,.5425));
        let body=length(max(abs(q+vec2f(0.,.1665))-vec2f(1.09,.52),vec2f(0.)));
        let a=.46*(1.-smoothstep(.072,.243,min(canopy,bench)));
        return vec4f(.059,.039,.103,a+.21*(1.-smoothstep(.0,.48,body)));
    }
    if o.params.x==9. {
        let leaf=noise(o.world.xy*2.6)+.38*noise(o.world.xy*7.);
        let shape=length(p)+.081*sin(p.x*23.+p.y*17.)+.08*leaf;
        return vec4f(.066,.078,.119,(1.-plate(shape,.405,.024))*(.16+.31*plate(leaf,.57,.049)));
    }
    let d=length(p);
    let opacity=select(1.,o.params.w,o.params.w>0.);
    return vec4f(.067,.043,.113,opacity*(.29*(1.-plate(d,.335,.026))+.21*(1.-plate(d,.206,.044))));
}
// Optical depth along the camera ray through an exponential height field.
fn fog(col:vec3f,pos:vec3f,dist:f32)->vec3f{
    let dz=(pos.z-game.lens.x)*.013;
    let avg=select((1.-exp(-dz))/select(dz,1.,abs(dz)<.001),1.,abs(dz)<.001);
    let density=.00351*exp(-.009*(game.lens.x-12.))*avg;
    let air=1.-exp(-density*max(0.,dist-11.));
    let horizon=mix(vec3f(.852,.741,.647),vec3f(.527,.696,.841),smoothstep(12.,194.,dist));
    if game.reserved.w>.5 {
        let haze=mix(vec3f(.554,.182,.185),vec3f(.25,.27,.469),smoothstep(15.,68.,pos.z));
        return mix(col,haze,air*.77);
    }
    let dusk=smoothstep(422.,678.,game.eye.y);
    let sunset=mix(vec3f(.981,.617,.429),vec3f(.558,.412,.76),smoothstep(24.,127.,pos.z));
    let haze=mix(horizon,sunset,dusk*.84);
    let bank=smoothstep(54.,147.,dist)*(1.-smoothstep(3.,53.,pos.z));
    return mix(col,haze,min(.966,air+.079*bank));
}

// The same sun map that shades the roofs can tell which stretches of
// valley air between the camera and receiver are in shadow. Interleave
// the steps over neighbouring pixels, with no history buffer or ghosting.
fn scatter(col:vec3f,pos:vec3f,dist:f32,pixel:vec2f)->vec3f {
    let base=fog(col,pos,dist);
    if game.reserved.w>.5 || dist<3. || dist>352. || eye().z>133. {return base;}
    let reach=min(103.,dist);
    let ray=(pos-eye())/dist;
    let start=surveyTexel(eye().xy+eye().z*TOWARDS_SHADOW);
    let stride=(ray.xy+ray.z*TOWARDS_SHADOW)*(f32(textureDimensions(visibility).x)/1120.);
    let jitter=fract(52.9829189*fract(dot(pixel,vec2f(.06711056,.00583715))));
    let step=reach/8.;
    var direct=0.;
    for(var i=0u;i<8u;i++){
        let t=step*(jitter+f32(i));
        let height=lightDepth(vec2i(round(start+stride*t)));
        direct+=smoothstep(-.61,.82,eye().z+ray.z*t-height);
    }
    let toward=max(0.,dot(ray,normalize(vec3f(-.78,-.54,1.))));
    let glare=pow(toward,6.);
    let thick=smoothstep(3.,76.,reach)*(1.-smoothstep(139.,352.,dist))*(1.-smoothstep(52.,133.,eye().z));
    let dusk=smoothstep(433.,658.,eye().y);
    let warmth=mix(vec3f(1.,.707,.351),vec3f(1.,.327,.143),dusk);
    let lit=direct*.125;
    let dust=warmth*(lit-.49)*(.118+.248*glare);
    let cool=vec3f(.032,.057,.116)*(1.-lit);
    return base+thick*(dust+cool);
}
// Four periodic channels store cracks, loose gravel, pen strokes and leaf litter.
fn paperAt(uv:vec2f)->vec4f {
    return textureSampleLevel(pigments,wrap_sampler,uv,0.)-.502;
}
// Evaluate derivatives before the material branches and cutouts. Preserving
// both directions lets a grazing road keep detail across the path while
// the many stones along its length filter down to a continuous wash.
@group(1) @binding(18) var surface_sampler: sampler;
fn maskAt(tex:texture_2d<f32>,uv:vec2f,frequency:vec2f,grad:mat2x2f)->vec4f{
    return textureSampleGrad(tex,surface_sampler,uv*frequency,grad[0]*frequency,grad[1]*frequency)-.502;
}
fn rockPlane(p:vec3f,n:vec3f)->vec2f{
    return select(vec2f(select(p.x,p.y,abs(n.x)>abs(n.y)),p.z),p.xy,abs(n.z)>.72);
}
fn tinPlane(p:vec3f,n:vec3f)->vec2f{
    return select(vec2f(p.x+p.y,p.z),p.xy,abs(n.z)>.72);
}
fn leavesPlane(p:vec3f)->vec2f{
    return p.xy*.754+vec2f(.297,-.654)*p.z;
}
// Hand-scale paint. A second, tighter impression of the ink plates keeps
// flakes sharp at the end of a climb. Cut the lines back before a moving
// pixel covers a whole stroke. All coordinates are in surface metres.
fn closeInk(uv:vec2f,grad:mat2x2f,base:vec3f,stone:bool,wood:bool)->vec3f{
    let pixel=max(length(grad[0]),length(grad[1]));
    if pixel>=.008 {return base;}
    let close=1.-smoothstep(.002,.008,pixel);
    let fine=1.-smoothstep(.0009,.0032,pixel);
    let tooth=maskAt(pigments,uv,vec2f(1.69,1.78),grad);
    let wash=inkWash(uv*vec2f(10.23,15.71));
    let chips=maskAt(glaze,uv+vec2f(.009,.004)*wash,vec2f(1.86,3.73),grad);
    let dry=plate(wash+.64*tooth.b,.621,.048);
    let dust=.067*(wash-.5)+.43*tooth.g+.51*tooth.b;
    let h=dot(uv,vec2f(137.,-71.))+.52*wash;
    let hatch=inkCoverage(abs(fract(h)-.5)-.098,min(.46,101.*pixel));
    var color=base*(1.+dust*close-.155*dry*fine*hatch);
    if stone {
        // The dark seam and pale broken rim on split limestone.
        color*=1.+close*(.972*tooth.r+.267*chips.r);
        color+=vec3f(.087,.064,.037)*dry*plate(tooth.g,.074,.036)*close;
    }else if wood {
        color*=1.+close*(.84*chips.r+.281*tooth.r);
    }else{
        // A nick through enamel leaves a shadow above the exposed lip.
        let pit=plate(-chips.g+.18*tooth.b,.102,.052);
        let glint=plate(chips.g,.128,.074);
        let wear=.12+.88*plate(.94*wash+.48*tooth.r,.623,.134);
        let grind=maskAt(pigments,uv,vec2f(.41,2.91),grad).b;
        color*=1.+close*(.56*grind-.274*pit*wear);
        color+=vec3f(.157,.135,.109)*glint*close*wear;
    }
    return color;
}
// Compute derivatives before diverging on material or coverage.
struct Brush {
    n:vec3f, l:f32, band:f32, width:f32, pixel:vec3f,
    dx:vec3f, dy:vec3f, lx:vec3f, ly:vec3f,
}
fn brushAt(o:Painted)->Brush {
    var n=normalize(o.normal);
    let id=o.info.x;
    let pos=o.world;
    if id>0. && dot(pos,n)>0. { n=-n; }
    let l=dot(n,normalize(vec3f(-.78,-.54,1.)));
    let width=clamp(.58*fwidth(l),.008,.075);
    let pixel=max(fwidth(o.border),vec3f(.0001));
    let dx=dpdx(pos);let dy=dpdy(pos);
    let lx=dpdx(o.local);let ly=dpdy(o.local);
    let band=cel(l,width);
    return Brush(n,l,band,width,pixel,dx,dy,lx,ly);
}

// Keep the whole opaque call tree free of discard so the GPU can reject
// hidden surfaces before shading them. Only cutouts pay for coverage.
@fragment fn paint(o:Painted)->@location(0) vec4f{
    return pigment(o,brushAt(o));
}
@fragment fn cutout(o:Painted)->@location(0) vec4f{
    let brush=brushAt(o);
    if faded(o) {discard;}
    let model=o.info.y;
    if model==30. {
        if o.params.x>=30. {return powerPaint(o);}
        return finishSurface(o,brush,waterAndMarks(o));
    }
    if model==145. && o.info.x== -2. {
        return finishSurface(o,brush,weirWater(o,game.clock.x));
    }
    if model>=90. && model<=93. && o.info.x== -6. {
        if textureSampleLevel(leaves,linear_sampler,o.border.xy,0.).a<.49 {discard;}
    }
    if (model<14. || model==60.) && game.action.z<24. && arrival(o)<0. {discard;}
    return pigment(o,brush);
}
fn waterAndMarks(o:Painted)->vec3f{
    let tm=game.clock.x;
    let pos=o.world;
    let dist=length(pos-eye());
    var rgb=o.color;
    let water=o.params.x;
    if water==5. {
        // A broken yellow outline can still track the runner. Once
        // committed, the inner stroke reaches the centre on contact.
        let rel=o.local.xz-vec2f(0.,.5);
        let d=length(rel);
        let tick=o.params.w;
        let tracking=tick>36.;
        let lane=fract(atan2(rel.y,rel.x+.0001)*2.54648+tm*.48);
        let perimeter=abs(d-.46)<.018 && (!tracking || lane>.42);
        let sweep=!tracking && abs(d-.414*tick/36.)<.014;
        if !perimeter && !sweep {discard;}
        rgb=select(vec3f(1.,.122,.061),vec3f(1.,.749,.081),tracking);
        if sweep || (!tracking && lane>.76) {rgb=vec3f(1.,.985,.736);}
    }else if water==3. {
        rgb=poolSurface(pos,dist,tm);
    }else if water==1. {
        rgb=fallingWater(pos,o.local,tm);
    }else{
        let flow=vec2f(pos.x*2.8,pos.z*.33+tm*4.7);
        let foam=noise(flow)+.28*noise(flow*2.1)+.081*noise(flow*5.);
        let height=foam-o.local.z;
        if height<0. {discard;}
        rgb=mix(vec3f(.09,.472,.665),vec3f(.98,1.,.976),plate(height,.031,.014));
        rgb=mix(rgb,vec3f(.53,.913,.974),plate(height,.25,.022));
    }
    return rgb;
}

fn pigment(o:Painted,b:Brush)->vec4f{
    let n=b.n;let l=b.l;let width=b.width;let band=b.band;
    let dx=b.dx;let dy=b.dy;let lx=b.lx;let ly=b.ly;
    let c=o.color;let id=o.info.x;let model=o.info.y;
    let pos=o.world;let tm=game.clock.x;
    var rgb=c;
    if id>0. {
        let grain=hash(o.clip.xy)-.5;
        let view=normalize(-pos);
        let rim=(1.-plate(abs(dot(view,n)),.24,.039))*plate(l,.03,.032);
        rgb=c*mix(vec3f(.51,.405,.493),vec3f(1.11,1.075,1.035),band)+vec3f(.028,.038,.078)*(1.-band);
        let halfSun=normalize(view+vec3f(-.58,-.44,.82));
        let high=dot(halfSun,n);
        rgb+=vec3f(.98,.95,.84)*(select(.075,.28,id<4.)*plate(high,.964,.005)+.18*rim);
        if id==1. && abs(o.local.x)>3.35 && abs(o.local.x)<3.62 {
            if hash(floor(o.local.yz*9.))>.989 {rgb*=.78;}
        }
        if id==1.&&c.r>.9 && c.b>.74 {rgb=mix(rgb,c,.75);}
        if id==f32(SPARK_JOINT)||(c.g>.79&&c.b>.82&&c.r<.72) {rgb=c;}
        rgb=gearPaint(o,rgb);
        if game.drive.x>0. {
            // A narrow gold glint travels from the cuffs to the front of
            // the rig. Use the posed mesh so it also follows a glove cast.
            let gleam=fract(dot(pos,vec3f(.004,.008,.006))-tm*.95);
            let line=1.-smoothstep(.007,.026,abs(gleam-.5));
            let edge=1.-smoothstep(.16,.34,abs(dot(view,n)));
            let energy=vec3f(.035,.76,.99)*edge*(.46+.42*game.drive.w);
            rgb+=game.drive.x*(energy+vec3f(1.,.71,.28)*line*(.32+.18*band));
        }
        return vec4f(printColor(rgb)+grain*.015,1.);
    }
    let dist=length(pos-eye());
    rgb=c*mix(vec3f(.43,.387,.559),vec3f(1.16,1.09,.988),band)+vec3f(.021,.029,.069)*(1.-band);
    if model==99. || model==100. || (model>=122. && model<=127.) || (id==0. && max(abs(pos.x),abs(pos.y-360.))>500.) {
        rgb=valleyPaint(o,n,band,dist);
    }else if id==0. && inCourt(pos.xy) {
        rgb=courtFloor(pos.xy);
    }else if id==0. {
        let uv=pos.xy;
        let grad=mat2x2f(dx.xy,dy.xy);
        let h=o.border.z;
        let reach=smoothstep(113.,195.,h);
        let dry=smoothstep(333.,403.,h);
        let gate=smoothstep(574.,649.,h);
        let lightMap=textureSampleLevel(shade_map,linear_sampler,(uv+vec2f(500.,140.))*.001,0.);
        let patches=inkWash(uv*.32)*.68+.32*inkWash(uv*1.61);
        let flecks=maskAt(glaze,uv,vec2f(5.8/16.),grad).a+.502;
        let fine=1.-smoothstep(9.,39.,dist);
        let stamp=maskAt(pigments,uv,vec2f(.218,.17),grad);
        let brush=maskAt(pigments,uv+vec2f(.28,.33)/.104,vec2f(.104),grad);
        // Wide flowing colour masses stay legible from the cables above.
        let broad=inkWash(uv*.036);
        let wash=.46*plate(patches,.38,.035)+.37*plate(patches,.565,.025)+.17*plate(patches,.71,.024);
        let pasture=mix(vec3f(.16,.403,.237),vec3f(.68,.795,.24),.56*wash+.44*broad);
        let alpine=mix(vec3f(.183,.41,.356),vec3f(.779,.813,.476),.42*wash+.58*broad);
        let ochre=mix(vec3f(.553,.266,.135),vec3f(.919,.685,.229),.57*wash+.43*broad);
        let heather=mix(vec3f(.178,.197,.322),vec3f(.601,.396,.674),.45*wash+.55*broad);
        let turf=mix(mix(pasture,alpine,reach),mix(ochre,heather,gate),dry);
        let earth=mix(mix(vec3f(.895,.641,.398),vec3f(.737,.352,.18),dry),vec3f(.513,.411,.505),gate);
        let trailEdge=trail(o.border.xy);
        let border=trailEdge+1.2*(patches-.5)+.34*(flecks-.5)+stamp.a*.7;
        let paving=1.-lightMap.r;
        let street=plate(paving+.29*(patches-.5)+stamp.b,.32,.123);
        let court=plate(paving+.18*(patches-.5),.756,.069);
        let grass=(1.-street)*plate(border,.045,.112)*plate(patches+.31*broad,.22+dry*.28,.055);
        let tracks=abs(trailEdge+.81+.23*(patches-.5));
        let rut=(1.-plate(tracks,.119,.045))*plate(flecks,.205,.094);
        let ridge=1.-plate(abs(tracks-.167),.041,.017);
        let edge=(1.-plate(abs(border+.075),.053,.036))*plate(flecks,.4,.053);
        let tone=.876+.191*wash+.052*plate(flecks,.74,.025)-.156*rut+(.094*ridge-.30*edge)*fine;
        let surface=stamp.g*.96+stamp.b*.76+brush.g*.78;
        let detail=mix(surface,stamp.a*.67+brush.a*.68,grass);
        let courses=maskAt(glaze,uv,vec2f(.215),grad).b;
        let worn=plate(lightMap.a+.12*stamp.g,.927,.054);
        let stoneRoad=max(court,(1.-grass)*plate(broad+.24*patches,.665,.046)*worn);
        let slope=.62*band+.38*plate(l,.786,width);
        let light=mix(vec3f(.461,.496,.676),vec3f(1.235,1.18,1.054),slope);
        let wet=(1.-plate(lightMap.g,.055,.025))*plate(lightMap.g,.001,.001);
        let blocks=mix(mix(vec3f(.733,.598,.463),vec3f(.58,.476,.417),dry),vec3f(.424,.361,.521),gate);
        let road=mix(earth,mix(earth*.72+vec3f(.167,.15,.175),blocks,court),stoneRoad);
        let tiles=uv*vec2f(.64,1.36)+stamp.a*.043+patches*.031;
        let grout=abs(fract(tiles+vec2f(floor(tiles.y)*.5,0.))-.5);
        let mortar=plate(max(grout.x,grout.y),.457,.027);
        let paver=hash(floor(tiles+vec2f(floor(tiles.y)*.5,0.)))-.5;
        let stones=(paver*.144-.288*mortar+.079*plate(grout.y,.37,.018))*court*fine;
        rgb=mix(road,turf,grass)*light*(tone+detail*fine+courses*1.26*stoneRoad*fine+stones);
        rgb*=mix(vec3f(.79,.87,1.),vec3f(1.),lightMap.a)*lightMap.a*(1.-.31*wet);
        rgb=closeInk(uv,grad,rgb,true,false);
    }else if model==36. {
        if id== -25. {
            let chip=finishAt(o.local.yz*vec2f(.32,.46)).g;
            rgb=rgb*(1.+chip*.61);
        }else if id< -1. && o.local.x< -.176 {
            rgb=c;
        }
    }else if model==38. && c.g>c.r {
        // Translucent leaves catch sun on both sides of the fold. Grade
        // towards the tips in shade below the shelf.
        let rim=plate(o.local.z+.17*abs(l),-.33,.039);
        let light=.63+.22*plate(abs(l),.51,.037)+.24*rim;
        rgb=c*light*mix(vec3f(.83,.95,1.19),vec3f(1.06,1.02,.88),rim);
    }else if model==23. || (model>=42. && model<=47.) {
        let variation=fract(o.params.x);
        let tree=model==45.;
        let leaf=c.g>c.r*.95;
        if leaf || model==43. {
            // Thin leaves are lit through both faces. Break up the root and
            // tip bands per clump so the meadow doesn't form horizontal stripes.
            let h=o.local.z*select(2.78,.267,tree)+.27*(variation-.5)+.13*abs(l);
            let tip=plate(h,.795,.027);
            let root=.64*plate(h,.32,.037)+.36*tip;
            let light=.643+.19*plate(abs(l),.29,.023)+.167*plate(abs(l),.725,.02);
            rgb=c*light*(.77+.255*variation)*mix(vec3f(.39,.487,.482),vec3f(1.38,1.32,1.08),root);
            rgb+=vec3f(.095,.075,.016)*tip;
            if o.params.x>=2. {
                let tint=select(vec3f(1.32,.813,.6),vec3f(.879,.719,1.317),o.params.x>=3.);
                rgb=mix(rgb,rgb*tint,.85);
            }
            if model==42. || model==46. {
                let gold=inkWash(pos.xy*.174+.38);
                let dry=plate(gold,.646,.044);
                rgb*=mix(vec3f(.941,.974,1.034),vec3f(1.216,.89,.873),dry);
            }
            if model==43. && c.r>.8 {rgb=c*1.07;}
            if tree {rgb*=1.+.92*paperAt(o.local.xy*.36).a;}
        } else {
            rgb*=.94+paperAt(vec2f(o.local.x+o.local.y,o.local.z*.28)*.36).r*1.32;
        }
    }else if model>=90. && model<=97. {
        let canopy=model<=93.;
        let leaf=(id<= -2. && id>= -4.) || id== -6. || !canopy;
        let tilt=vec2f(.38,.45);
        let grad=mat2x2f(lx.xz+tilt*lx.y,ly.xz+tilt*ly.y);
        let brush=maskAt(pigments,o.local.xz+tilt*o.local.y,vec2f(.49),grad);
        if leaf {
            let height=select(o.local.z*1.45,(o.local.z-1.94)*.451,canopy);
            let tuft=inkWash((o.local.xy+.54*o.local.z)*3.71);
            let facing=select(abs(l)*.779,l,id== -2. && canopy);
            let lit=plate(facing+.37*height+.23*tuft,.618,.046);
            let warm=fract(o.params.x)-.5;
            let wash=mix(vec3f(.752,.68,.838),vec3f(1.067,1.09,.964),lit);
            rgb=c*wash*(.949+.142*warm+.41*brush.a+.122*tuft);
            rgb*=vec3f(1.+warm*.21,1.+warm*.09,1.-warm*.256);
            rgb+=vec3f(.073,.052,.018)*plate(height,.94,.058)*lit;
            if canopy && id== -6. {
                let rosette=textureSampleLevel(leaves,linear_sampler,o.border.xy,0.);
                let edge=mix(rosette.r,.69,smoothstep(12.,61.,dist));
                rgb*=.289+1.13*edge;
            } else if canopy && id== -2. {
                let sprays=textureSampleGrad(leaves,surface_sampler,leavesPlane(o.local),leavesPlane(lx),leavesPlane(ly)).g;
                rgb*=1.+(sprays-.542)*(.837-.741*smoothstep(11.,54.,dist));
            }
            if model==93. && id== -4. && c.r>c.g {
                // Ink the waxy shoulder using the fig's rounded hull.
                let view=normalize(eye()-pos);
                let skin=normalize(o.border+.23*n);
                let glint=dot(skin,normalize(view+vec3f(-.54,-.31,.734)));
                let close=1.-smoothstep(4.,15.,dist);
                let rim=1.-plate(abs(dot(view,skin)),.19,.064);
                rgb=c*(.913+.42*band+brush.g*.347)+vec3f(.144,.067,.038);
                rgb+=close*vec3f(.667,.672,.476)*(plate(glint,.957,.009)+.28*plate(glint,.874,.011));
                rgb*=1.-.56*rim*close;
            }
            if model==95. && c.g>.61 && c.b>.67 {
                rgb=c*(1.13+.092*sin(3.14*tm+pos.x))+vec3f(.037,.144,.263);
            } else if model==91. && c.b>.95 {rgb=c*1.14;}
        }else{
            let rings=vec2f((o.local.x+.926*o.local.y)*2.12,o.local.z*.468);
            let bark=textureSampleLevel(leaves,wrap_sampler,rings*vec2f(.353,.56)+brush.rr*.14,0.).b;
            let vein=plate(bark,.62,.021);
            rgb*=.86+.22*plate(o.local.z,.46,.124)+.48*brush.r+(1.16*(bark-.5)+.088*vein)*(1.-smoothstep(13.,45.,dist));
            if model==93. && o.local.z<.67 {rgb=mix(rgb,vec3f(.208,.317,.087),.582*plate(brush.a+.28*n.z,.191,.034));}
        }
    }else if (model>=61. && model<=66.) || model==128. || model==129. {
        rgb=enamel(o,rgb);
    }else if model==52. && (c.r>.89 || c.g>.94) {
        rgb=c*1.13;
    }else if model<14. || model==60. {
        let charging=o.params.y>0.;
        let view=normalize(eye()-pos);
        let edge=1.-plate(abs(dot(view,n)),.237,.035);
        let gloss=dot(n,normalize(view+vec3f(-.56,-.39,.717)));
        // Map pen marks in rest space so the varnish moves with each limb.
        let tool=select(1.63,3.86,model>=12.);
        let uv=vec2f(o.local.x+.476*o.local.y,o.local.z-.654*o.local.y)*tool;
        let wear=finishAt(uv);
        let rub=paperAt(uv*.58);
        let close=1.-smoothstep(7.,29.,dist/tool);
        let enamel=smoothstep(.172,.53,max(c.r,max(c.g,c.b)));
        let glint=plate(gloss+.042*wear.g,.965,.007);
        let stripe=plate(gloss,.792,.016);
        let chip=plate(wear.g+.417*rub.b,.119,.026);
        rgb*=1.+close*(.957*wear.g+.364*rub.r+.226*wear.r);
        rgb+=enamel*vec3f(.191,.125,.063)*close*chip;
        rgb+=vec3f(.418,.383,.29)*glint+vec3f(.122,.102,.067)*stripe;
        rgb+=vec3f(.26,.213,.161)*edge*plate(l,.19,.03);
        rgb+=vec3f(.014,.053,.107)*(1.-band)*edge;
        if c.r>.94 && c.g<.44 {
            let lens=plate(1.-abs(dot(n,view)),.51,.065);
            rgb=select(vec3f(1.,.387,.088),vec3f(1.,.876,.533),charging);
            rgb+=vec3f(.118,.166,.112)*(1.-lens);
        }
        if model==60. {
            let phase=o.params.y;
            let rage=f32((u32(o.params.x)>>21u)&1u);
            let violet=mix(vec3f(.72,.29,1.),vec3f(1.,.21,.068),rage);
            if c.r<.05 && c.g<.04 {
                // Event horizon. The accretion band flows with the
                // chest plate, even when the King turns or bows.
                let radial=o.local.xz-vec2f(0.,.579);
                let r=length(radial);
                let a=atan2(radial.y,radial.x);
                let pulse=sin(4.*a+tm*3.27+123.*r);
                let iris=.072-.018*phase+.0024*pulse;
                let slit=1.-plate(abs(r-iris),.0021,.0016);
                let path=plate(r,iris,.0015);
                let light=plate(pulse,.73,.081);
                rgb=vec3f(.019,.007,.059)+violet*(.45+.41*light)*path+slit*vec3f(.92,.82,1.);
            }else if c.b>.96 && c.g>.54 {
                rgb=violet*1.29+vec3f(.22,.151,.16)+.217*phase;
            }else if c.b>.39 && c.b>c.g*1.47 {
                rgb+=violet*(.106+.29*edge+.188*phase);
            }
        }
        if o.params.z>0. {rgb=mix(rgb,vec3f(.25,.85,1.),.46);}
        if o.params.w>0. {rgb+=vec3f(.3,.075,0.);}
        rgb=mix(rgb,vec3f(1.,.862,.526),min(f32(u32(o.params.x)&15u)*.066,.44));
        if game.action.z<24. {
            let sweep=arrival(o);
            let flare=mix(vec3f(1.,.33,.028),vec3f(1.,.97,.69),1.-smoothstep(.02,.085,sweep));
            rgb=mix(flare,rgb,smoothstep(.08,.23,sweep));
        }
    }else if model==18. || model==25. || model==26. || model==56. || (model>=48. && model<=51.) || model==24. {
        let uv=rockPlane(pos,n);
        let grad=mat2x2f(rockPlane(dx,n),rockPlane(dy,n));
        let rock=inkWash(uv*vec2f(.36,.71));
        let trace=maskAt(pigments,uv+rock*.029/vec2f(.112,.17),vec2f(.112,.17),grad);
        let stroke=maskAt(pigments,uv,vec2f(.278),grad);
        let near=1.-smoothstep(18.,69.,dist);
        let fault=inkWash(uv*vec2f(.068,.154));
        let split=fract(pos.z*.316+.43*fault+.16*rock+.013*pos.x+.012*pos.y+.024*stroke.a);
        let cut=1.-smoothstep(.012,.039,split);
        let lip=smoothstep(.94,.991,split);
        let slab=model>=48.||model==18.||model==24.;
        if slab {
            let chalk=mix(vec3f(.736,.618,.497),vec3f(.991,.882,.693),smoothstep(.66,.97,c.r));
            let belt=district(pos.xy);
            let height=pos.y+34.*sin(.016*pos.x)+13.*sin(.041*pos.x);
            let upper=plate(height,147.,36.);
            let banding=plate(fault+.23*rock,.652,.03);
            let marl=mix(vec3f(.761,.389,.23),vec3f(.957,.664,.366),banding);
            let shell=mix(mix(vec3f(.814,.55,.351),chalk,.42+.51*banding),chalk,upper);
            let crystal=mix(vec3f(.322,.287,.478),vec3f(.642,.517,.658),banding);
            let base=mix(mix(shell,marl,belt.x),crystal,belt.y);
            let grainLines=maskAt(glaze,uv,vec2f(.071,.181),grad).r;
            rgb=base*mix(vec3f(.354,.312,.453),vec3f(1.123,1.06,.958),band)*(1.+grainLines*.23*near);
            rgb*=.897+.096*plate(rock,.338,.024)+.079*plate(rock,.721,.03);
            if model>=48. && model<=50. {
                rgb=reefFace(o,n,band,dist,uv,rock,trace,belt,rgb,base);
            }
        }
        let grit=inkWash(uv*vec2f(2.87,5.13));
        let broken=plate(fault+.16*grit,.515,.06);
        rgb*=1.+(.145*lip-.45*cut)*(.25+.75*broken)*(1.-abs(n.z))*(1.-smoothstep(72.,193.,dist));
        rgb*=1.+.087*(plate(grit,.56,.035)-.5);
        let vein=paperAt(uv*vec2f(.043,.081)+.026*vec2f(rock,grit)).r;
        rgb*=1.+vein*1.23*(1.-smoothstep(39.,108.,dist));
        rgb*=1.+(trace.r*1.39+stroke.b*.87+stroke.a*.17)*near;
        if !slab {rgb*=mix(vec3f(1.),vec3f(.54,.69,.99),district(pos.xy).y);}
        if model==18. || (model>=48. && model<=50.) {
            rgb=reefCap(o,n,band,dist,uv,rock,stroke,rgb);
        }else if model==51. && pos.y<371. {
            let tendril=plate(inkWash(vec2f(uv.x*1.23,pos.z*.18)),.626,.069);
            let bank=o.local.z+.069*(rock-.48)+stroke.a*.153+.14*tendril;
            let moss=plate(bank,.923,.009);
            let tips=plate(bank,.974,.024);
            let color=mix(vec3f(.153,.272,.126),vec3f(.531,.683,.241),tips);
            let leaf=.47+.51*band+.19*plate(rock,.5,.024)+trace.a;
            rgb=mix(rgb,color*leaf,moss*.95);
        }
        rgb=closeInk(uv,grad,rgb,true,false);
    }else if model==21. {
        rgb=meridian(o,n,band,dist);
    }else if model==27. {
        rgb=derrick(o,rgb,n,band,dist);
    }else if model==28. || model==87. {
        rgb=pressurePlant(o,rgb,n,band,dist);
    }else if model==29. {
        rgb=lookout(o,rgb,n,band,dist);
    }else if model==130. && (id== -2. || id== -3.) {
        rgb=fountainWater(o,n);
    }else if model>=118. && model<=121. {
        rgb=bridgePaint(o,n,band,dist);
    }else if model>=102. && model<=117. {
        rgb=facade(o,n,band,dist);
        if id!= -5. && id!= -7. {
            let wood=c.r>.3 && c.r<.71 && c.r>c.g*1.42;
            let stone=(c.r>.75 && c.b>.48) || id<= -9.;
            let grad=mat2x2f(tinPlane(lx,n),tinPlane(ly,n));
            rgb=closeInk(tinPlane(o.local,n),grad,rgb,stone,wood);
        }
    }else if model>=132. && model<=134. {
        rgb=freightPaint(o,rgb,n,band,dist);
    }else if model==135. || model==136. {
        rgb=inlay(o,rgb,n,dist);
    }else if model>=160. && model<=163. {
        rgb=relayPaint(o,rgb,n,band,dist);
    }else if model>=157. && model<=159. {
        rgb=waterlinePaint(o,rgb,n,l,dist);
    }else if model>=152. && model<=156. {
        rgb=signPaint(o,rgb,n,band,dist);
    }else if model>=145. && model<=151. {
        rgb=sluicePaint(o,rgb,n,band,dist);
    }else if model>=141. && model<=144. {
        rgb=headgate(o,rgb,n,band,dist);
    }else if model>=137. && model<=140. {
        if id== -5. {
            // One vertical wave crosses all the couplings, even on the
            // tallest dam. The three arrows at the base lead the eye up.
            let pulse=smoothstep(.27,.94,cos(pos.z*1.21-tm*6.3));
            rgb=mix(vec3f(.079,.689,.782),vec3f(.697,1.312,1.49),pulse);
        }else{
            rgb=metalwork(o,rgb,n,band,dist);
        }
    }else if model==101. && id== -2. {
        rgb=c;
    }else if model==59. && id== -2. {
        let weave=paperAt(o.local.xz*vec2f(.53,.782));
        let fold=.728+.274*plate(abs(l),.427,.046)+.104*plate(abs(l),.77,.027);
        rgb=c*(fold+.632*weave.b)+vec3f(.081,.042,.02);
    }else if model==89. {
        // Sky fill through the thin, pale undersides of the flight feathers.
        let vane=select(0.,1.,id< -1.);
        let light=plate(l,.045,.042);
        rgb=c*mix(vec3f(.634,.679,.817),vec3f(1.19,1.087,.968),light);
        rgb+=vane*vec3f(.048,.072,.133)*(1.-light);
    }else if model==59. || (model>=71. && model<=88.) || model==98. || model==101. || model==130. || model==131. {
        rgb=metalwork(o,rgb,n,band,dist);
        if model==85. || model==86. {
            let wood=model==85. && c.r>.51 && c.r<.81 && c.g<.53;
            let grad=mat2x2f(rockPlane(dx,n),rockPlane(dy,n));
            let uv=rockPlane(pos,n);
            if wood && abs(n.z)<.72 {
                rgb=closeInk(uv.yx,mat2x2f(grad[0].yx,grad[1].yx),rgb,false,true);
            }else{
                rgb=closeInk(uv,grad,rgb,false,wood);
            }
            if model==85. && dist<7. {
                rgb=shutters(o.local,c,rgb,max(length(lx),length(ly)),dist);
            }
        }
    }else if model==19. || model==20. || model==35. || model==53. || model==54. || model==57. || model==58. {
        let uv=tinPlane(pos,n);
        let grad=mat2x2f(tinPlane(dx,n),tinPlane(dy,n));
        let print=maskAt(pigments,uv,vec2f(.309,.286),grad);
        let broad=.18+.82*smoothstep(.42,2.4,dist);
        rgb*=1.+(print.b*1.13+print.r*.35)*(1.-smoothstep(9.,40.,dist))*broad;
        let weather=inkWash(uv*vec2f(3.8,.4));
        let scratches=plate(noise(uv*vec2f(2.1,21.)),.793,.024);
        let platePaint=maskAt(glaze,uv,vec2f(.137,.189),grad);
        let yard=floor(o.params.x);
        let detail=1.-smoothstep(24.,64.,dist);
        let wood=model==35. || model==53. || model==54.;
        let paint=select(platePaint.g,platePaint.r,wood);
        if model==19. && c.g>.32 && c.b>.45 {
            let baseColor=array<vec3f,4>(vec3f(.213,.618,.64),vec3f(.222,.397,.641),vec3f(.698,.264,.141),vec3f(.378,.303,.524))[u32(yard)%4u];
            let patched=fract(o.params.x);
            let wall=mix(baseColor,vec3f(.893,.769,.547),.076+.61*step(.59,patched));
            let worn=plate(weather+platePaint.g,.858,.036);
            let horizontal=abs(o.local.z-.675);
            let rail=1.-plate(horizontal,.046,.004);
            let pinstripe=1.-plate(abs(horizontal-.073),.009,.003);
            let dash=plate(fract((uv.x+uv.y)*.63),.58,.014);
            let trim=mix(vec3f(.97,.732,.234),vec3f(.089,.126,.213),dash*.78);
            // Stop both stripes at the mural's sides. Keep the heavy
            // chevrons on the remaining bays and beside the entrances.
            let gap=plate(abs(o.local.x)+.056*platePaint.g,o.params.y+.093,.015);
            let panel=select(wall,mix(baseColor,wall,.32),o.params.y>0.);
            let hazard=select(1.,gap,o.params.y>0.);
            let enamel=mix(panel,trim,hazard*(rail*.97+pinstripe*.78));
            let siding=mix(enamel,vec3f(.67,.486,.365),worn*.52);
            rgb=siding*mix(vec3f(.525,.509,.697),vec3f(1.1,1.054,.928),band);
            if c.r<.42 && abs(n.z)<.65 {rgb*=.74;}
            if abs(n.z)<.7 {
                rgb=tinPrint(o,rgb,weather,platePaint.g,band,dist);
            }
        }
        rgb*=1.+paint*.81*detail*broad;
        let grime=1.-plate(o.local.z+.13*weather,.246,.029);
        rgb*=.924+.106*plate(weather,.53,.031);
        rgb=mix(rgb,vec3f(.344,.161,.081),grime*.48);
        rgb+=vec3f(.16,.119,.081)*scratches*plate(weather,.61,.03)*broad;
        rgb=closeInk(uv,grad,rgb,false,wood);
        if model==19. && o.local.z>.22 && o.local.z<.23 {rgb*=.35;}
    }else if model==55. || model==31. || (c.g>.84 && c.b>.9 && c.r<.65) {
        rgb=c;
    }
    return finishSurface(o,b,rgb);
}

fn finishSurface(o:Painted,b:Brush,base:vec3f)->vec4f{
    let n=b.n;let pixel=b.pixel;let band=b.band;
    let id=o.info.x;let model=o.info.y;let pos=o.world;
    let dist=length(pos-eye());
    let grain=hash(o.clip.xy)-.5;
    var rgb=base;
    let deck=model==135. || model==136. || model==137. || (model>=102. && model<=121.) || (model>=145. && model<=151.) || model==24. || model==28. || model==29. || model==87. || model==35. || model==56. || (model>=19. && model<=21.) || (model>=48. && model<=50.);
    if game.reserved.w<.5 {rgb=daylight(o,n,band,rgb);}
    if game.titan.w!=0. && (id==0. || (model==30. && o.params.x==3.) || (deck && n.z>.7)) {
        rgb=titanFloor(pos,rgb);
    }
    if game.field.w>0. {
        if id==0. || (model==30. && o.params.x==3.) || (n.z>.7 && deck) {
            rgb=groundField(o,rgb);
        }else if model>=14. && model!=30. && model!=31. && model!=60. {
            rgb=fieldLight(o,rgb);
        }
    }
    if o.info.z<0. && !(model==157. && id== -2.) {
        // Only exposed edges approach zero. Cap the stroke to a fraction of
        // each triangle so even a narrow blade still has a coloured centre.
        let d=o.border/min(pixel,vec3f(.154));
        let ink=1.-smoothstep(.22,1.18,min(d.x,min(d.y,d.z)));
        let weight=select(.79,.48,model==42.)*(1.-smoothstep(9.,42.,dist));
        rgb=mix(rgb,vec3f(.043,.057,.081),weight*ink);
    }
    return vec4f(printColor(scatter(rgb,pos,dist,o.clip.xy))+grain*.018,1.);
}
