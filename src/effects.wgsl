@vertex fn fullscreen(@location(0) p:vec2f)->@builtin(position) vec4f { return vec4f(p,0.,1.); }
@vertex fn foreground(@location(0) p:vec2f)->@builtin(position) vec4f { return vec4f(p,1.,1.); }

@fragment fn sky(@builtin(position) p:vec4f)->@location(0) vec4f{
    let uv=p.xy/exact_globals.viewport;
    let xz=rotate(vec2f((uv.x-.5)*aspect(),.5-uv.y),-game.lens.y);
    let yz=rotate(vec2f(game.lens.z*.5,xz.y),game.eye.w);
    let ray=normalize(vec3f(rotate(vec2f(xz.x,yz.x),-game.eye.z),yz.y));
    let h=clamp(ray.z*1.35,0.,1.);
    var color=mix(vec3f(.988,.855,.69),vec3f(.088,.565,.887),pow(h,.56));
    let sun=dot(ray,normalize(vec3f(-.78,-.54,1.)));
    let glare=pow(max(sun,0.),8.);
    color=mix(color,vec3f(1.,.947,.751),.19*glare+.20*smoothstep(.981,.982,sun));
    color=mix(color,vec3f(1.,.985,.821),smoothstep(.995,.9954,sun));
    // Trace the silhouette across all four drifting slices. Only the lower
    // slices cast the blue shadow, so the high edges catch the afternoon sun.
    var cover=0.;
    var base=0.;
    if ray.z>.04 {
        let wind=vec2f(game.clock.x*.011,0.);
        for(var i=0u;i<4u;i++){
            let z=f32(i);
            let xy=(eye().xy+ray.xy*(178.+z*17.-eye().z)/ray.z)*.006+wind;
            let q=vec2f(dot(xy,vec2f(.75,.65)),dot(xy,vec2f(-.65,.75)));
            let d=noise(xy)+.35*noise(q*3.7+z*vec2f(.46,.67))+.148*noise(xy*10.+z*.62)-.025*abs(z-1.2);
            cover=max(cover,d);
            base=max(base,d-.12*z);
        }
    }
    let edge=clamp(.65*fwidth(cover),.002,.065);
    let band=clamp(.65*fwidth(base),.003,.075);
    let shadow=smoothstep(.90-band,.90+band,base);
    var cloud=mix(vec3f(1.,.979,.881),vec3f(.746,.862,.962),shadow);
    cloud=mix(cloud,vec3f(.563,.721,.894),smoothstep(1.06-band,1.06+band,base));
    let ink=(1.-smoothstep(.874-edge,.874+edge,cover))*smoothstep(.72,.859,base);
    cloud=mix(cloud,vec3f(.45,.616,.814),ink);
    color=mix(color,cloud+vec3f(.17,.072,.016)*glare,smoothstep(.864-edge,.864+edge,cover)*smoothstep(.04,.24,ray.z));
    return vec4f(color+.012*(hash(p.xy)-.5),1.);
}

struct Spark { @builtin(position) clip:vec4f, @location(0) color:vec3f }
@vertex fn sparks(@location(0) corner:vec2f,@builtin(vertex_index) index:u32,
                  @builtin(instance_index) instance:u32)->Spark {
    let data=atlas[exact_record(instance).word0];
    let mark=data.at;
    let i=index/6u;let r=hash(vec2f(f32(i),mark.x+mark.z));
    let large=data.size.x==2.;
    let wet=data.size.x==3.;
    let t=mark.w;
    let a=6.283185*(f32(i)+r)/28.;
    let axis=vec2f(cos(a),sin(a));
    let k=select(.74,select(1.8,4.,data.size.y>=600.),large);
    let d=.05+t*(.054+.121*r);
    let size=max(0.,1.-t/(select(7.,19.,large)+r*13.));
    let shard=axis*(d+corner.x*(.14+.37*r)*size)+vec2f(-axis.y,axis.x)*corner.y*select(.037,.103,large)*size;
    let view=camera(mark.xyz);
    let delta=vec3f(shard.x,-.18-.012*t,shard.y-.004*t*t)*k;
    var o:Spark;
    o.clip=clip(view+delta);
    o.color=select(vec3f(1.,.607,.086),vec3f(1.,1.,.83),r>.48);
    if large&&r<.3 {o.color=select(vec3f(1.,.242,.06),vec3f(.129,.129,.18),r<.16);}
    if wet||data.size.x==4. {o.color=vec3f(.29,.93,1.);}
    return o;
}
@fragment fn fleck(o:Spark)->@location(0) vec4f {return vec4f(o.color,1.);}

const inkColor=vec4f(.057,.077,.108,.94);
const gold=vec4f(1.,.759,.132,1.);
const paper=vec4f(1.,.985,.893,1.);
@fragment fn hud(@builtin(position) p:vec4f)->@location(0) vec4f {
    let screen=exact_globals.viewport;
    let point=(p.xy-screen*.5)*(1080./screen.y);
    let uv=abs(point);
    let radial=length(uv);
    let age=game.clock.y;let hit=game.action.w;
    let kick=max(0.,1.-age/6.);
    let examining=game.action.y>0. || game.reserved.x>0.;
    if game.status.x==0. && !examining && game.action.x==0. && radial<65. {
        let big=max(uv.x,uv.y)-kick*7.;let small=min(uv.x,uv.y);
        if (big>6. && big<19. && small<2.5) || radial<3. {
            let core=(small<1.35 && big<18. && big>7.) || radial<1.8;
            return select(inkColor,paper,core);
        }
        let diagonal=abs(uv.x-uv.y);let gap=radial-hit*1.5;
        if hit<7. && diagonal<4.7 && gap>15. && gap<30. {
            return select(inkColor,gold,diagonal<2.9 && gap>16. && gap<29.);
        }
    }
    if age<4. {
        let center=bone(0u,vec4f(0.,26.,0.,1.))+shift();
        let glow=max(0.,1.-length(point-1069.*vec2f(center.x,-center.z)/max(center.y,1.))/230.);
        if glow>0. {return vec4f(1.,.671,.128,.5*glow*glow*(1.-age/4.));}
    }
    let edge=point/vec2f(540.*aspect(),540.);
    let shade=smoothstep(.39,1.92,dot(edge,edge));
    let pain=1.-smoothstep(0.,28.,game.condition.x);
    if game.condition.y>11. && shade>.16 {
        let spoke=hash(floor(normalize(point)*445.));
        if spoke>.918 && shade>1.02-(game.condition.y*.032)*spoke {
            return vec4f(1.,.968,.89,.38*shade);
        }
    }
    return vec4f(mix(vec3f(.041,.063,.1),vec3f(1.,.095,.049),pain),(.19+.65*pain)*shade);
}

struct Overlay {
    @builtin(position) clip:vec4f,
    @location(0) uv:vec2f,
    @location(1) @interpolate(flat) paint:vec4f,
}
@vertex fn sprite(@location(0) uv:vec2f,@builtin(instance_index) index:u32)->Overlay{
    let t=atlas[exact_record(index).word0];
    var o:Overlay;
    var xy=t.at.xy+t.at.zw*.5+rotate((uv-.5)*t.at.zw,t.size.w);
    if t.size.z>=32. {xy.x+=(.5-uv.y)*t.at.w*.119;}
    o.clip=vec4f(xy*vec2f(2./(900.*aspect()),-2./900.)+vec2f(-1.,1.),1.,1.);
    o.uv=uv;o.paint=t.size;
    return o;
}
@fragment fn label(o:Overlay)->@location(0) vec4f{
    let pixel=max(fwidth(o.uv),vec2f(.0001));
    let k=u32(o.paint.z);var c=unpack(o.paint.x);var a=o.paint.y;
    let p=o.uv*2.-1.;
    let dist=length(p);
    let taxi=abs(p.x)+abs(p.y);
    if k>=32u {
        let i=k-32u;
        let cell=vec2i(i32(i%16u),i32(i/16u));
        let uv=(vec2f(cell)+o.uv)/vec2f(16.,6.);
        let tap=pixel*.24/vec2f(16.,6.);
        let other=vec2f(tap.x,-tap.y);
        let value=.25*(textureSampleLevel(letters,linear_sampler,uv+tap,0.).a+
                       textureSampleLevel(letters,linear_sampler,uv-tap,0.).a+
                       textureSampleLevel(letters,linear_sampler,uv+other,0.).a+
                       textureSampleLevel(letters,linear_sampler,uv-other,0.).a);
        c=mix(inkColor.rgb,c,smoothstep(.3,.81,value));
        a*=smoothstep(.04,.33,value);
    }else if k==1u {a*=1.-smoothstep(.97,1.,dist);}
    else if k==2u {a*=1.-smoothstep(.97,1.,taxi);}
    else if k==3u {if abs(p.x+p.y*.061)>.939 {discard;}}
    else if k==4u {if dist>1.||dist<.89{discard;}}
    else if k==5u {if dist>.76+.21*cos(12.*atan2(p.y,p.x)){discard;}}
    else if k==6u {if taxi>1.||taxi<.76{discard;}}
    return vec4f(c,a);
}
