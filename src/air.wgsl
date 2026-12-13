// One camera-facing piece of a plume. Every offset is evaluated from run
// time so Build stops the wind too. No emission history to replay or save.
struct Plume {
    @builtin(position) clip:vec4f,
    @location(0) uv:vec2f,
    @location(1) @interpolate(flat) state:vec4f,
    @location(2) @interpolate(flat) pigment:vec3f,
}
@vertex fn plume(@location(0) corner:vec2f, @builtin(instance_index) i:u32)->Plume{
    let p=atlas[exact_record(i).word0];
    let t=game.clock.x;
    let kind=p.size.w;
    let phase=p.at.w;
    let seed=hash(p.at.xy);
    let r=hash(p.at.yz+phase*111.);
    let q=hash(p.at.zx+phase*51.2);
    var pos=p.at.xyz;
    var age=0.;
    var radius=vec2f(1.);
    var color=vec3f(1.);
    var a=p.size.y;
    if kind==1. {
        // The exhaust is hot at the flue. The wind catches the upper
        // billows, which roll out into much paler broken blue-grey ash.
        age=fract(t*(.109+.036*seed)+phase+seed);
        let curl=age*age;
        pos+=vec3f(13.*curl+(q-.5)*age*4.,-3.9*curl+(r-.5)*age*3.,19.*age);
        pos.x+=.68*sin(age*12.+seed*5.+t*1.2)*age;
        radius=vec2f(1.,1.06)*(.95+age*(3.3+2.4*r));
        color=mix(vec3f(.238,.193,.243),vec3f(.586,.53,.573),age);
        color=mix(color,vec3f(.95,.41,.117),.44*(1.-smoothstep(.01,.12,age)));
        color=fog(color,pos,length(pos-eye()));
        a*=.546*smoothstep(0.,.046,age)*(1.-smoothstep(.21,.99,age));
    } else if kind==2. {
        age=fract(t*(.34+.13*seed)+phase+seed);
        pos+=vec3f(p.size.x*(r-.5)+age*(q*3.-.8),-.35-age*(1.22+r*1.8),.23+age*(1.15+q*1.32));
        radius=vec2f(1.43,1.)*(.87+age*1.42);
        color=mix(vec3f(.685,.951,1.),vec3f(.981,1.,.945),r);
        a*=.407*smoothstep(0.,.19,age)*(1.-smoothstep(.3,1.,age));
    } else if kind==3. {
        age=fract(t*(.386+.474*q)+phase+seed);
        pos+=vec3f((r-.5)*p.size.x+age*.54+.16*sin(t*3.+r*11.),(q-.5)*.76,age*(2.5+r*1.6));
        radius=vec2f(.031,.065)*(.77+.79*q);
        color=mix(vec3f(1.,.977,.502),vec3f(1.,.185,.016),age);
        a*=smoothstep(.01,.075,age)*(1.-smoothstep(.42,1.,age));
    } else {
        radius=vec2f(p.size.x);
        color=vec3f(.341,.91,1.);
        a*=.47+.13*sin(2.*t+seed*19.);
    }
    let view=camera(pos);
    // Suppress billboards at the near plane in a fast fly-through.
    a*=smoothstep(.5,2.8,view.y);
    let uv=corner*2.-1.;
    let offset=rotate(uv*radius,select(q*5.8+age*1.02,.36*r-.46,kind>=2.));
    return Plume(clip(view+vec3f(offset.x,0.,offset.y)),uv,vec4f(kind,a,age,q),color);
}
@fragment fn vapor(o:Plume)->@location(0) vec4f {
    let d=length(o.uv);
    let k=o.state.x;
    var density=0.;
    var hue=o.pigment;
    if k<=2. {
        let uv=o.uv+o.state.w*17.+vec2f(.15,-.42)*o.state.z;
        let detail=inkWash(uv*2.8)-.5+.42*(inkWash(uv*8.25)-.5);
        let edge=1.-d+.591*detail;
        density=(.17*smoothstep(.025,.061,edge)+.67*smoothstep(.02,.741,edge)+.16*plate(edge,.47,.055))*(1.-smoothstep(.78,1.,d));
        let rim=plate(o.uv.y-o.uv.x+detail*1.33,.674,.08);
        hue+=select(vec3f(.021,.037,.053),vec3f(.209,.128,.069),k==1.)*rim;
    } else if k==3. {
        density=1.-smoothstep(.68,1.,abs(o.uv.x)+abs(o.uv.y));
    } else {
        density=max(0.,1.-d);
        density*=density;
    }
    return vec4f(hue,o.state.y*density);
}
