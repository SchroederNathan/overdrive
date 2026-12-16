// Quantized local metres, finish number and sRGB pigment from the arena mesh library.
@group(1) @binding(19) var azulejo:texture_2d<f32>;
@group(1) @binding(20) var harborHeight:texture_2d<f32>;
@group(1) @binding(21) var harborPrints:texture_2d<f32>;
struct QuayIn {
  @location(0) xy:u32, @location(1) zf:u32, @location(2) paint:u32,
  @builtin(instance_index) instance:u32,
}
struct QuayOut {
  @builtin(position) clip:vec4f,
  @location(0) world:vec3f,
  @location(1) local:vec3f,
  @location(2) @interpolate(flat) rgb:vec3f,
  @location(3) @interpolate(flat) kind:u32,
}
fn qShort(value:u32)->f32 {
    return f32(i32(value<<16u)>>16u)/128.;
}
@vertex fn festival(v:QuayIn)->QuayOut {
    let t=atlas[exact_record(v.instance).word0];
    let k=(v.zf>>16u)&255u;
    let time=game.clock.x;
    var p=vec3f(qShort(v.xy),qShort(v.xy>>16u),qShort(v.zf));
    let local=p;
    switch k {
        case 7u: {
            let wind=time*3.7+p.x*1.72+p.y*.78-p.z*2.7;
            p+=vec3f(.04,.096,.063)*sin(wind);
        }
        case 8u: {
            let wind=time*1.92+t.at.y*.75+t.at.x*1.42+p.y*.85;
            p.x+=.033*sin(wind)*max(.36,p.z-.25);
            p.z+=.041*cos(wind+p.x*1.96);
        }
        case 11u: { p=vec3f(rotate(p.xz,time*.81).x,p.y,rotate(p.xz,time*.81).y); }
        case 21u: { p=vec3f(rotate(p.xy,time*.39),p.z); }
        case 12u: {
            p.y+=43.*sin(time*.126+t.at.x*.45);
            p=vec3f(rotate(p.xz-vec2f(0,4.9),.033*sin(time*1.7)).x,p.y,
                    4.9+rotate(p.xz-vec2f(0,4.9),.033*sin(time*1.7)).y);
        }
        case 14u: {
            if p.z>.11 { p.z=.13+fract(p.z*.72+time*.71)*1.37; }
        }
        case 16u: {
            p.z+=.14*sin(time*7.2+p.x*3.4)+1.7*sin(time*.7);
            p.y+=21.;
            p=vec3f(rotate(p.xy,time*.274),p.z);
        }
        case 27u: {
            let phase=time*1.7+t.at.y;
            let roll=rotate(p.xz,.057*sin(phase));
            p=vec3f(roll.x,p.y,roll.y+.105*cos(phase*.84));
        }
        default: {}
    }
    p=vec3f(rotate(p.xy,t.at.w),p.z)*t.size.x+t.at.xyz;
    return QuayOut(clip(camera(p)),p,local,unpack(f32(v.paint)),v.zf>>16u);
}

fn quaySun(uv:vec2f,z:f32)->f32 {
    let p=textureSampleLevel(harborHeight,linear_sampler,uv,0.).r*21.25;
    return smoothstep(-.12,.08,z-p);
}

fn quayPaint(o:QuayOut)->vec4f {
    let p=o.world;
    let tm=game.clock.x;
    let view=eye()-p;
    let dist=length(view);
    let v=view/max(.01,dist);
    let normal=normalize(cross(dpdx(p),dpdy(p)));
    let n=select(-normal,normal,dot(view,normal)>0.);
    let light=normalize(vec3f(-.78,-.54,1.));
    let dif=dot(light,n);
    let gleam=max(0.,dot(n,normalize(light+v)));
    let up=abs(n.z)>.75;
    let uv=select(vec2f(select(p.y,p.x,abs(n.y)>abs(n.x)),p.z),p.xy,up);
    var grain=vec4f(.5);
    if game.quality.w>.5 {
        grain=textureSampleLevel(pigments,surface_sampler,uv*.31,clamp(log2(max(.01,dist*.25)),0.,5.));
    }
    let pos=p+.078*n;
    let sunUV=(pos.xy+pos.z*vec2f(.78,.54))/96.+.5;
    let texel=vec2f(.43/1536.,.43/1536.);
    let bias=pos.z+.116;
    var lightMask:f32;
    if game.quality.x<.5 {
        lightMask=quaySun(sunUV,bias);
    }else{
        let pair=quaySun(sunUV+texel,bias)+quaySun(sunUV-texel,bias);
        lightMask=.5*pair;
        if game.quality.x>1.5 {
            lightMask=.25*(pair+quaySun(sunUV+vec2f(texel.x,-texel.y),bias)+quaySun(sunUV+vec2f(-texel.x,texel.y),bias));
        }
    }
    let skyUV=pos.xy/96.+.5;
    let high=textureSampleLevel(harborHeight,linear_sampler,skyUV,0.).g*21.25;
    let near=1.-smoothstep(34.,47.,max(abs(p.x),abs(p.y)));
    let sun=mix(1.,lightMask,near);
    let ao=near*smoothstep(.14,1.64,high-pos.z);
    let k=o.kind&255u;
    var paint=o.rgb;
    var spec=0.;
    let edge=clamp(dist*.005,.006,.24);
    let pattern=uv*select(vec2f(1.2,2.2),vec2f(.81,1.14),k==2u);
    let brick=pattern+vec2f(floor(pattern.y)*.5,0.);
    let grid=abs(fract(brick)-.5);
    let seam=smoothstep(.48-edge,.5+edge,max(grid.x,grid.y));
    switch k {
      case 1u,2u: {
        let stone=hash(floor(brick));
        let fine=1.-smoothstep(12.,37.,dist);
        paint*=.995+(stone-.5)*.098-.25*seam*fine+.041*fine*smoothstep(.41,.48,max(grid.x,grid.y));
        paint*=1.-.14*(1.-smoothstep(.06,.61,p.z))*select(1.,0.,up);
        if k==2u {
            let line=abs(abs(p.x)-17.9);
            paint=mix(paint,select(vec3f(.84,.53,.30),vec3f(.49,.72,.74),p.x<0.),.31*(1.-smoothstep(2.2,2.3,line)));
        }
      }
      case 3u: {
        paint=textureSampleLevel(azulejo,surface_sampler,uv*1.75,clamp(log2(max(dist*.33,.65)),0.,6.)).rgb;
        spec=.30;
      }
      case 4u,11u,21u,18u: {
        spec=.82;
        paint*=.87+.24*max(0.,n.z)+.14*max(0.,n.x);
      }
      case 5u: {
        let ray=reflect(-v,n);
        paint=mix(paint*.58,vec3f(.44,.88,1.),smoothstep(-.45,.78,ray.z)*.78);
        paint+=.16*smoothstep(.91,.94,sin(uv.y*2.18-uv.x*.74+ray.y*2.));
        spec=1.1;
      }
      case 6u: {
        paint*=.91+.1*grain.y+.08*sin(uv.y*38.+grain.x);
      }
      case 10u: {
        let ripple=sin(p.x*2.+tm)+sin(p.y*5.-tm*1.6+sin(p.x*1.4));
        let sparkle=smoothstep(1.77,1.94,ripple);
        paint=mix(vec3f(.033,.43,.59),vec3f(.24,.87,.87),.48+.23*ripple)+.59*sparkle;
      }
      case 17u: {
        paint*=.87+.14*sin(uv.x*26.)+.052*floor(fract(uv.y*2.5)*3.);
      }
      case 22u,23u,24u,25u: {
        let id=k-22u;
        let center=vec2f(f32(id&1u),f32(id>>1u))*.5+.25;
        let st=center+o.local.xz*vec2f(.242,-.242);
        paint=textureSampleLevel(harborPrints,linear_sampler,st,clamp(log2(max(dist*.19,.5)),0.,3.)).rgb;
        spec=.09;
      }
      case 26u: {
        let sky=clamp(.5+v.z,.06,.94);
        let stripe=sin((p.z+.45*p.y)*3.74+v.y*2.);
        paint=mix(paint,vec3f(.31,.82,.9),.15+.19*sky+.175*smoothstep(.78,.82,stripe));
        spec=.46;
      }
      default: {}
    }
    let grainScale=.98+.075*grain.x-.052*grain.y;
    let lit=.37+.63*max(0.,dif);
    let ambient=vec3f(.585,.673,.84)+n.z*.069-ao*.13;
    var col=paint*grainScale*(ambient+vec3f(.52,.413,.277)*sun*lit*select(.06,1.,dif>0.));
    col+=spec*sun*pow(gleam,36.)*vec3f(1.,.83,.59);
    col+=spec*.115*pow(max(0.,1.-dot(n,v)),3.);
    if k>=22u && k<=25u { col=mix(col,paint,.34); }
    if k==26u { col=mix(col,paint,.48); }
    if k==9u || k==18u || k==14u || k==15u {
        col=paint*1.12+vec3f(.095,.082,.047)*sin(tm*4.2+p.y*3.8);
    }
    col=mix(col,vec3f(.61,.821,.964),smoothstep(17.,118.,dist)*.83);
    return vec4f(col,1.);
}

@fragment fn porcelain(o:QuayOut)->@location(0) vec4f {
    return quayPaint(o);
}

// The clock, overhead cables and foliage can pass through the lens on a
// swing. Screen-space coverage eases the transition without alpha sorting.
@fragment fn ornament(o:QuayOut)->@location(0) vec4f {
    let color=quayPaint(o);
    let radius=f32(o.kind>>8u)/16.;
    let coverage=smoothstep(radius*.57,radius,distance(o.world,eye()));
    let dither=fract(52.9829189*fract(dot(floor(o.clip.xy),vec2f(.06711056,.00583715))));
    if coverage<=dither { discard; }
    return color;
}
