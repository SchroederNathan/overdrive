// The distant sky uses the camera ray so the cloud banks stay on the horizon.
fn cloud(p:vec2f) -> f32 {
    let uv=p*vec2f(1.,3.8);
    let cells=floor(uv);
    let t=smoothstep(vec2f(0.),vec2f(1.),fract(uv));
    return mix(mix(hash(cells),hash(cells+vec2f(1.,0.)),t.x),
        mix(hash(cells+vec2f(0.,1.)),hash(cells+vec2f(1.)),t.x),t.y);
}
@fragment fn sky(@builtin(position) p:vec4f)->@location(0) vec4f {
    let uv=p.xy/exact_globals.viewport;
    let ray=normalize(vec3f((uv.x-.5)*aspect(),.97,.5-uv.y));
    let yz=rotate(ray.yz,game.eye.w);
    let xy=rotate(vec2f(ray.x,yz.x),-game.eye.z);
    let h=clamp(yz.y*1.92,0.,1.);
    let coord=xy/max(.05,yz.y)*1.7+vec2f(game.clock.x*.018,0.);
    let mist=cloud(coord)+.4*cloud(coord*2.7)+.13*cloud(coord*6.5);
    let haze=smoothstep(.88,.905,mist)*.27+smoothstep(.96,.98,mist)*.46;
    var color=mix(vec3f(1.,.933,.77),vec3f(.13,.655,.88),pow(h,.77));
    color=mix(color,vec3f(1.,.985,.91),haze*smoothstep(.04,.18,yz.y));
    return vec4f(color+.013*(hash(p.xy)-.5),1.);
}

struct Spark {
    @builtin(position) clip: vec4f,
    @location(0) color: vec3f,
}
// Each mark has a short-lived radial spray of diamond-shaped chips.
@vertex fn sparks(@location(0) corner:vec2f,@builtin(vertex_index) index:u32,
                  @builtin(instance_index) instance:u32)->Spark {
    let mark=game.marks[exact_record(instance).word0];
    let i=index/6u;
    let seed=vec2f(f32(i),game.action.z);
    let r=hash(seed);
    let t=mark.w;
    let a=6.283185*(f32(i)+r)/18.;
    let axis=vec2f(cos(a),sin(a));
    let d=.21+t*(.074+.18*r);
    let size=max(0.,1.-t/(8.+r*9.));
    let shard=axis*(d+corner.x*(.12+.26*r)*size)+vec2f(-axis.y,axis.x)*corner.y*.035*size;
    let v=camera(mark.xyz+vec3f(shard.x,-.37-.024*t,shard.y-.005*t*t));
    var o:Spark;
    o.clip=vec4f(1.94*v.x/aspect(),1.94*v.z,.055,v.y);
    o.color=select(vec3f(1.,.67,.102),vec3f(1.,1.,.84),r>.48);
    return o;
}
@fragment fn fleck(o:Spark)->@location(0) vec4f {return vec4f(o.color,1.);}

fn digit(uv:vec2f,value:u32)->bool {
    let bits=array<u32,10>(119u,36u,93u,109u,46u,107u,123u,37u,127u,111u);
    let mask=bits[value%10u];
    let p=abs(uv);
    if p.x>10. || p.y>17. || p.x+p.y>24. {return false;}
    if p.y>=10.5 && (mask & select(1u,64u,uv.y>0.))!=0u {return true;}
    if p.y<=3. && (mask & 8u)!=0u {return true;}
    let side=select(2u,4u,uv.x>0.)*select(1u,8u,uv.y>0.);
    return p.x>=3. && (mask & side)!=0u;
}
fn dash(p:vec2f, halfSize:vec2f) -> bool { return all(abs(p)<halfSize); }
const inkColor=vec4f(.057,.077,.108,.94);
const gold=vec4f(1.,.759,.132,1.);
const paper=vec4f(1.,.985,.893,1.);

@fragment fn hud(@builtin(position) p:vec4f)->@location(0) vec4f {
    let screen=exact_globals.viewport;
    let ratio=1080./screen.y;
    let point=(p.xy-screen*.5)*ratio;
    let uv=abs(point);
    let radial=length(uv);
    let age=game.clock.y;
    let hit=game.action.w;
    let kick=max(0.,1.-age/6.);
    let examining=game.action.y>0. || game.reserved.x>0.;
    let reload=game.action.x;
    if !examining && reload==0. && radial<65. {
        let big=max(uv.x,uv.y)-kick*7.;
        let small=min(uv.x,uv.y);
        if (big>6. && big<19. && small<2.5) || radial<3. {
            let core=(small<1.35 && big<18. && big>7.) || radial<1.8;
            return select(inkColor,paper,core);
        }
        let diagonal=abs(uv.x-uv.y);
        let gap=radial-hit*1.5;
        if hit<7. && diagonal<4.7 && gap>15. && gap<30. {
            return select(inkColor,gold,diagonal<2.9 && gap>16. && gap<29.);
        }
    }
    // A single split gauge. The short end records hits, the long end is the live count.
    let at=(p.xy-screen)*ratio+vec2f(174.,75.);
    let q=vec2f(at.x+.178*at.y,at.y);
    if !examining && dash(q,vec2f(133.,42.)) {
        let ammo=u32(game.clock.w);
        let hits=min(u32(game.action.z),999u);
        let accent=select(gold,vec4f(1.,.322,.146,1.),ammo<=5u);
        if dash(q-vec2f(68.,0.),vec2f(58.,39.)) {
            if q.x<17. { return accent; }
            let u=(q-vec2f(70.,0.))/1.57;
            if digit(u+vec2f(11.,0.),ammo/10u) || digit(u-vec2f(12.,0.),ammo) {
                return select(paper,accent,ammo<=5u);
            }
            return inkColor;
        }
        if dash(q-vec2f(-58.,0.),vec2f(63.,39.)) {
            let icon=length(q-vec2f(-95.,-10.));
            if icon<4. || abs(icon-10.)<2. || abs(icon-17.)<1.8 {return gold;}
            let u=(q-vec2f(-37.,-10.))/.85;
            if digit(u+vec2f(24.,0.),hits/100u) || digit(u,hits/10u) || digit(u-vec2f(24.,0.),hits) {
                return select(paper,gold,hit<6.);
            }
            if dash(q-vec2f(-58.,20.),vec2f(51.,7.5)) {
                let bar=(q.x+109.)/4.25;
                let fill=select(f32(ammo),min(24.,24.*reload/72.),reload>0.);
                if fract(bar)<.72 {
                    return select(vec4f(.29,.33,.38,1.),select(accent,vec4f(.31,1.,.98,1.),reload>0.),bar<fill);
                }
            }
            return inkColor;
        }
    }
    // Fast amber spill fades with the pulse. Preserve contrast near the sights.
    let center=bone(0u,vec4f(0.,26.,0.,1.))+shift();
    let flare=point-1069.*vec2f(center.x,-center.z)/max(center.y,1.);
    let glow=max(0.,1.-length(flare)/230.);
    if age<4. && glow>0. {return vec4f(1.,.671,.128,.5*glow*glow*(1.-age/4.));}
    let edge=point/vec2f(540.*aspect(),540.);
    return vec4f(.041,.063,.1,.145*smoothstep(.45,1.95,dot(edge,edge)));
}
