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
    // Seed a moving source by socket and particle index. Seeding from its
    // world position would reshuffle the plume on every step.
    let key=select(p.at.xyz,vec3f(37.,p.params.x*11.8,kind),kind==5. || kind==6.);
    let seed=hash(key.xy);
    let r=hash(key.yz+phase*111.);
    let q=hash(key.zx+phase*51.2);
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
    } else if kind==5. {
        // Breathing fireboxes. Ash curls into a short, wind-bent wake.
        age=fract(t*1.13+phase+seed);
        let h=p.size.x;
        let heat=p.size.z;
        let drift=vec2f(.16,.06)-p.params.yz*(.34*p.params.w);
        let eddy=vec2f(r-.5,q-.5)*.106+.024*vec2f(sin(t*6.+age*7.),0.);
        pos+=vec3f(eddy*age+drift*age*age,age*(.37+.24*heat))*h;
        radius=vec2f(.93,1.14)*h*(.031+age*(.074+.041*r));
        color=mix(vec3f(.129,.106,.174),vec3f(.586,.51,.553),age);
        let fire=1.-smoothstep(.03,.15+.26*heat,age);
        color=mix(color,vec3f(1.,.286+.47*fire,.063),fire);
        a*=smoothstep(0.,.06,age)*(1.-smoothstep(.13,.95,age))*(.61+.33*heat);
    } else if kind==6. {
        // Embers spiral into the King's core in the plane of his chest.
        // Leave the black centre and the floor telegraphs unobstructed.
        age=fract(t*.84+phase);
        let theta=phase*53.71+age*(2.87+age*3.8)+t*.61;
        let ring=p.size.x*(.046+(.14+.126*p.size.z)*(1.-age)*(1.-age));
        let d=vec2f(cos(theta),sin(theta))*ring;
        pos+=vec3f(p.params.z*(-d.x),p.params.y*d.x,d.y)+vec3f(p.params.yz,0.)*(r-.15)*.49;
        radius=vec2f(.0032,.0094)*p.size.x*(.51+q)*(1.+.42*p.size.z);
        color=mix(vec3f(.76,.31,1.),vec3f(1.,.26,.04),p.params.w)+.51*age;
        a*=smoothstep(0.,.23,age)*(1.-smoothstep(.74,1.,age))*(.61+.39*p.size.z);
    } else if kind==7. {
        // Slivers of condensation spiral out of the rim. Keep the
        // centre clear and let them disappear before passing the eye.
        age=fract(t*1.26+phase+seed);
        let theta=phase*43.9823+seed*5.12-age*1.21;
        let ring=p.size.x*(1.+age*.35);
        pos+=vec3f(vec2f(cos(theta),sin(theta))*ring,age*(3.72+q));
        radius=vec2f(.028,.233+.207*q)*(.85+.36*r);
        color=mix(vec3f(.214,.956,1.),vec3f(.926,1.,1.),r);
        a*=.765*smoothstep(.04,.18,age)*(1.-smoothstep(.53,1.,age));
    } else {
        radius=vec2f(p.size.x);
        color=vec3f(.341,.91,1.);
        a*=.47+.13*sin(2.*t+seed*19.);
    }
    let view=camera(pos);
    // Suppress billboards at the near plane in a fast fly-through.
    a*=smoothstep(.5,2.8,view.y);
    let uv=corner*2.-1.;
    var tilt=select(q*5.8+age*1.02,.36*r-.46,kind>=2.);
    if kind==7. {tilt=.133*sin(phase*43.9823+seed*5.12-age*1.21-game.eye.z);}
    if kind==6. {tilt=3.14159-phase*53.71-age*(2.87+age*3.8)-t*.61;}
    let offset=rotate(uv*radius,tilt);
    return Plume(clip(view+vec3f(offset.x,0.,offset.y)),uv,vec4f(kind,a,age,q),color);
}
@fragment fn vapor(o:Plume)->@location(0) vec4f {
    let d=length(o.uv);
    let k=o.state.x;
    var density=0.;
    var hue=o.pigment;
    if k<=2. || k==5. {
        let uv=o.uv+o.state.w*17.+vec2f(.15,-.42)*o.state.z;
        let detail=inkWash(uv*2.8)-.5+.42*(inkWash(uv*8.25)-.5);
        let edge=1.-d+.591*detail;
        density=(.17*smoothstep(.025,.061,edge)+.67*smoothstep(.02,.741,edge)+.16*plate(edge,.47,.055))*(1.-smoothstep(.78,1.,d));
        let rim=plate(o.uv.y-o.uv.x+detail*1.33,.674,.08);
        hue+=select(vec3f(.021,.037,.053),vec3f(.209,.128,.069),k==1.)*rim;
    } else if k==3. || k==6. || k==7. {
        density=1.-smoothstep(.68,1.,abs(o.uv.x)+abs(o.uv.y));
    } else {
        density=max(0.,1.-d);
        density*=density;
    }
    return vec4f(hue,o.state.y*density);
}
