// Positions are in metres except for the hand rig, in camera-space centimetres.
const SPARK_JOINT = 38u;
struct Frame {
    eye: vec4f, clock: vec4f, motion: vec4f, action: vec4f,
    lens: vec4f, condition: vec4f, status: vec4f, reserved: vec4f,
    joints: array<vec4f,114>,
}
struct Item { at:vec4f, size:vec4f, params:vec4f }
@group(1) @binding(1) var<storage,read> game: Frame;
@group(1) @binding(2) var<storage,read> atlas: array<Item>;
@group(1) @binding(3) var letters: texture_2d<f32>;
@group(1) @binding(5) var linear_sampler: sampler;
@group(1) @binding(4) var shade_map: texture_2d<f32>;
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
    @location(3) @interpolate(flat) info: vec4f,
    @location(4) local: vec3f,
    @location(5) @interpolate(flat) params:vec4f,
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
    let lower=smoothstep(0.,5.,min(game.reserved.y,11.-game.reserved.y));
    let speed=smoothstep(6.,17.,game.condition.y);
    return vec3f(.29*sin(tm*1.84)+1.23*sin(step)*walk-2.1*game.motion.x,
                 .23*cos(tm*1.5),
                 .258*sin(tm*2.31)+.72*cos(2.*step)*walk-1.53*game.motion.y-45.*lower-2.8*speed);
}
@vertex fn project(v:Vertex)->Painted{return transform(v,false);}
@vertex fn expand(v:Vertex)->Painted{return transform(v,true);}
fn transform(v:Vertex,line:bool)->Painted{
    var o:Painted;
    var id=v.pos.w;var p=v.pos.xyz;var n=v.norm.xyz;
    var color=unpack(v.norm.w);var model=-1.;
    let tm=game.clock.x;
    o.local=p;
    if id<0.{
        let t=atlas[exact_record(v.instance).word0];
        model=t.size.w;
        o.params=t.params;
        let scale=t.size.xyz;
        if model>=32.&&model<35.{
            id=1.;
            if line {p+=v.hull.xyz*.102;}
        }else if model==31.{
            let d=scale-t.at.xyz;
            let forward=normalize(d+vec3f(0.,0.,.0001));
            let ax=normalize(cross(forward,select(vec3f(0.,0.,1.),vec3f(1.,0.,0.),abs(forward.z)>.98)));
            let side=cross(forward,ax);
            p=t.at.xyz+d*(p.y+.5)+(ax*p.x+side*p.z)*t.params.x;
            color=unpack(t.params.y);
        }else{
            if line{
                let thickness=clamp(length(t.at.xyz-eye())*.00155,.008,.095);
                p+=v.hull.xyz*thickness/max(scale,vec3f(.01));
            }
            if model<14. {
                let phase=tm*9.+t.at.x*.64;
                if id== -2. || id== -3. {
                    let swing=sin(phase)*select(.27,-.27,id== -3.);
                    let origin=vec2f(0.,select(.49,.76,p.z>.55));
                    p=vec3f(p.x,origin+rotate(p.yz-origin,swing));
                    n=vec3f(n.x,rotate(n.yz,swing));
                }
                if id== -4. {
                    let hub=sign(p.xy)*vec2f(.67,.56)/.55;
                    p=vec3f(hub+rotate(p.xy-hub,tm*28.),p.z);
                }
                if model==4. {p=vec3f(p.x,vec2f(0.,.5)+rotate(p.yz-vec2f(0.,.5),-tm*6.));}
                if model==0. || model==1. || model==7. {p.z+=sin(phase*.36)*.066;}
                if t.params.y>0. && color.r>.85 {color=mix(color,vec3f(1.,.14,.035),.55+.35*sin(tm*30.));}
                p.y-=t.params.x*.007;
            }
            if model==37.&&id== -4. {
                p=vec3f(rotate(p.xz-vec2f(0.,13.),tm*.74)+vec2f(0.,13.),p.y).xzy;
            }
            if model==38. {p.y+=p.z*.057*sin(tm*1.33+t.at.x+p.z);}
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
            p*=scale;
            p=t.at.xyz+vec3f(rotate(p.xy,-t.at.w),p.z);
            n=n/max(scale,vec3f(.01));
            n=normalize(vec3f(rotate(n.xy,-t.at.w),n.z));
            if model==30.&&t.params.x==3. {
                p.z+=.024*sin(p.x*2.+tm*3.)+.016*sin(p.y*3.-tm*2.);
            }
        }
    }
    if id>0.{
        let joint=(u32(id)-1u)*3u;
        if line&&model<0. {p+=v.hull.xyz*v.hull.w*1.17;}
        if game.lens.w>0. && model<0. && id<=3. && color.r>.8 && color.g>.44 && color.b<.45 {
            color=array<vec3f,4>(color,vec3f(.08,.78,.9),vec3f(.98,.25,.11),vec3f(.64,.29,.98))[u32(game.lens.w)];
        }
        p=bone(joint,vec4f(p,1.))+shift();
        n=normalize(bone(joint,vec4f(n,0.)));
        o.clip=vec4f(p.x*1.98/aspect(),p.z*1.98,.48*p.y+1.95,p.y);
    }else{
        o.clip=clip(camera(p));
    }
    o.info=vec4f(id,model,v.hull.w,length(p-eye()));
    o.world=p;o.color=color;o.normal=n;
    return o;
}
@fragment fn outline(o:Painted,@builtin(front_facing) face:bool)->@location(0) vec4f{
    if face||o.info.z==0. {discard;}
    return vec4f(.049,.058,.092,1.);
}
@fragment fn shadow(o:Painted)->@location(0) vec4f{
    let p=o.local.xz-vec2f(0.,.5);
    return vec4f(.084,.049,.106,.51*(1.-smoothstep(.09,.48,length(p))));
}
// Optical depth along the camera ray through an exponential height field.
fn fog(col:vec3f,pos:vec3f,dist:f32)->vec3f{
    let dz=(pos.z-game.lens.x)*.013;
    let avg=select((1.-exp(-dz))/select(dz,1.,abs(dz)<.001),1.,abs(dz)<.001);
    let density=.0052*exp(-.009*(game.lens.x-12.))*avg;
    let air=1.-exp(-density*max(0.,dist-11.));
    let horizon=mix(vec3f(1.,.825,.644),vec3f(.594,.82,.933),smoothstep(34.,230.,dist));
    return mix(col,horizon,air*.97);
}
@fragment fn paint(o:Painted)->@location(0) vec4f{
    var n=normalize(o.normal);
    let c=o.color;let id=o.info.x;let model=o.info.y;
    let pos=o.world;let tm=game.clock.x;
    if id>0. && dot(pos,n)>0. { n=-n; }
    let l=dot(n,normalize(vec3f(-.78,-.54,1.)));
    let grain=hash(o.clip.xy)-.5;
    var rgb=c;
    if id>0. {
        let view=normalize(-pos);
        let rim=pow(1.-clamp(abs(dot(view,n)),0.,1.),3.);
        let band=.26*smoothstep(-.44,-.38,l)+.51*smoothstep(.10,.14,l)+.23*smoothstep(.58,.62,l);
        rgb=c*mix(vec3f(.6,.5,.55),vec3f(1.1,1.08,1.06),band)+vec3f(.025,.034,.06)*(1.-band);
        let halfSun=normalize(view+vec3f(-.58,-.44,.82));
        let high=dot(halfSun,n);
        rgb+=vec3f(.98,.95,.84)*(select(.07,.26,id<4.)*smoothstep(.958,.972,high)+.22*rim*max(0.,l+.18));
        if id==1. && abs(o.local.x)>3.35 && abs(o.local.x)<3.62 {
            if hash(floor(o.local.yz*9.))>.989 {rgb*=.78;}
        }
        rgb+=vec3f(.81,.43,.12)*max(0.,1.-game.clock.y/3.)*smoothstep(6.,22.,o.local.y);
        if id==1. && c.r>.9 && c.b>.74 {rgb=mix(rgb,c,.75);}
        if id==f32(SPARK_JOINT)||c.g>.79&&c.b>.82&&c.r<.72 {rgb=c;}
        return vec4f(rgb+grain*.015,1.);
    }
    let band=.33*smoothstep(-.23,-.19,l)+.48*smoothstep(.12,.15,l)+.19*smoothstep(.58,.62,l);
    rgb=c*mix(vec3f(.54,.49,.58),vec3f(1.13,1.07,.983),band)+vec3f(.019,.036,.072)*(1.-band);
    if id==0. {
        let uv=pos.xy;
        let strata=noise(uv*.26)+noise(uv*1.37)*.32;
        let stripe=noise(uv*vec2f(3.7,.85));
        let region=smoothstep(606.,690.,pos.y);
        let sand=mix(vec3f(.96,.674,.393),vec3f(.65,.504,.427),smoothstep(364.,438.,pos.y));
        rgb=mix(sand,vec3f(.4,.358,.4),region)*(.874+.19*strata);
        let rich=step(.82,strata);
        rgb=mix(rgb,vec3f(.59,.628,.212),rich*.34*(1.-smoothstep(245.,427.,pos.y)));
        rgb+=vec3f(.079,.07,.053)*step(.76,stripe);
        rgb*=.83+.25*l;
        rgb*=1.-.21*step(.928,hash(floor(uv*vec2f(9.,16.))))*(1.-smoothstep(9.,30.,o.info.w));
        let shade=textureSampleLevel(shade_map,linear_sampler,(uv+vec2f(500.,140.))*.001,0.).r;
        rgb*=mix(vec3f(.56,.61,.76),vec3f(1.),smoothstep(.41,1.,shade));
    }else if model<14. {
        let charging=o.params.y>0.;
        if c.r>.94 && c.g<.44 {rgb=select(vec3f(1.,.29,.063),vec3f(1.,.86,.49),charging);}
        if o.params.z>0. {rgb=mix(rgb,vec3f(.25,.85,1.),.46);}
        if o.params.w>0. {rgb+=vec3f(.3,.075,0.);}
        rgb=mix(rgb,vec3f(1.,.862,.526),min(o.params.x*.066,.44));
    }else if model==18.||model==25.||model==26.{
        let uv=vec2f(pos.x+pos.y,pos.z);
        let rock=noise(uv*vec2f(.36,.71));
        let line=fract(pos.z*.41+.2*rock+.028*pos.x);
        rgb*=.88+.16*rock+step(.96,line)*.095-.18*(1.-step(.036,line));
        rgb=mix(rgb,rgb*vec3f(.54,.69,.99),smoothstep(600.,710.,pos.y));
        if model==18. && o.local.z>.94&&pos.y<371. {rgb=mix(rgb,vec3f(.49,.64,.18),.84*step(.964+.029*rock,o.local.z));}
    }else if model==19. || model==20. {
        let uv=vec2f(pos.x+pos.y,pos.z);
        let weather=noise(uv*vec2f(3.8,.4));
        let scratches=step(.793,noise(uv*vec2f(2.1,21.)));
        let grime=1.-smoothstep(.06,.46,o.local.z+.13*weather);
        rgb*=.94+weather*.077;
        rgb=mix(rgb,vec3f(.344,.161,.081),grime*.48);
        rgb+=vec3f(.16,.119,.081)*scratches*step(.61,weather);
        if model==19. && o.local.z>.22 && o.local.z<.23 {rgb*=.35;}
    }else if model==30.{
        let water=o.params.x;
        let uv=pos.xy;
        if water>=6. {
            let d=length(o.local.xz-vec2f(0.,.5));
            let wave=fract(tm*1.1)*.49;
            if abs(d-.493)>.0017 && abs(d-wave)>.002 {discard;}
            rgb=select(vec3f(.34,.96,1.),vec3f(1.,.49,.063),water==7.);
            if water==8. {rgb=vec3f(.83,.58,1.);}
        }else if water==5. {
            let d=length(o.local.xz-vec2f(0.,.5));
            if abs(d-.46)>.016&&abs(d-fract(tm*2.)*.44)>.012 {discard;}
            rgb=vec3f(1.,.22,.056);
        }else if water==3. {
            let u=noise(uv*vec2f(1.39,3.4)+vec2f(.33,-.72)*tm);
            let v=noise(uv*.52-tm*.33);
            let streak=smoothstep(.92,.96,u+.32*v);
            rgb=mix(vec3f(.016,.499,.638),vec3f(.06,.843,.854),v*.85+u*.3);
            let moving=length(eye().xy-uv);
            let ripple=sin(moving*13.-tm*7.5+u*1.15);
            let wake=game.status.w*(1.-smoothstep(.2,2.9,moving))*smoothstep(.8,.93,ripple);
            let grazing=pow(1.-abs(normalize(eye()-pos).z),3.);
            rgb=mix(rgb,vec3f(.42,.82,.96),grazing*.51);
            rgb=mix(rgb,vec3f(.835,.998,1.),max(wake,streak*.86));
        }else{
            let flow=vec2f(pos.x*2.8,pos.z*.33+tm*4.7);
            let foam=noise(flow)+.28*noise(flow*2.1);
            if water==2. && o.local.z>foam {discard;}
            if water==1. && abs(o.local.x)>.457+foam*.046 {discard;}
            rgb=mix(vec3f(.28,.814,.916),vec3f(.92,1.,1.),smoothstep(.48,.68,foam));
            if water==1. {
                rgb=mix(rgb,vec3f(.29,.687,.86),.65*smoothstep(.35,.46,abs(o.local.x)));
                rgb+=vec3f(.16,.11,.05)*step(.69,noise(vec2f(pos.x*6.,pos.z*.19+2.*tm)));
            }
            if water==2.{rgb=vec3f(.85,1.,1.);}
        }
    }else if model==31. || (c.g>.84 && c.b>.9 && c.r<.65) {
        rgb=c;
    }
    return vec4f(fog(rgb,pos,o.info.w)+grain*.022,1.);
}
