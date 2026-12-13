// A north-up print of the same overhead survey used for reflections.
// Raised ink picks out cliffs, roofs and tree crowns. The roads can be
// followed around the hills without reading individual prop symbols.
fn chartHeight(p:vec2f)->f32 {
    let uv=(p+vec2f(560.,200.))/1120.;
    return textureSampleLevel(visibility,linear_sampler,uv,0.).b*255.-64.;
}

fn chartTerrain(uv:vec2f, pixel:vec2f)->vec3f {
    let p=vec2f(-500.,860.)+uv*vec2f(1000.,-1000.);
    let stepMetres=1000.*pixel.x;
    let z=chartHeight(p);
    let arm=stepMetres*vec2f(.91,1.28);
    let sun=chartHeight(p-arm);
    let shade=chartHeight(p+arm);
    let slope=(shade-sun)/stepMetres;
    let h=p.y+34.*sin(.016*p.x)+13.*sin(.041*p.x);
    let green=vec3f(.107,.287,.249);
    let blue=vec3f(.119,.225,.328);
    let ore=vec3f(.349,.179,.139);
    let royal=vec3f(.216,.163,.304);
    let field=select(select(green,blue,h>=150.),select(ore,royal,h>=612.),h>=378.);
    let border=min(min(abs(h-150.),abs(h-378.)),abs(h-612.));
    let paper=vec3f(.86,.916,.812);
    let dark=vec3f(.025,.052,.103);
    let tooth=inkWash(p*.29)-.5;
    // A broad five-metre tint step, with finer contour lines on slopes.
    let contour=abs(fract(z*.1+.5)-.5);
    let line=1.-smoothstep(.01,.095+.026*stepMetres,contour);
    let layer=clamp(floor(z*.2)*.082,-.75,1.48);
    var c=field*(1.045+.155*layer+.105*tooth);
    c+=.037*paper*line*smoothstep(.34,1.55,abs(z-sun)+abs(z-shade));
    c=mix(c,paper,.142*smoothstep(.5,3.,slope));
    c=mix(c,dark,.5*smoothstep(.47,3.5,-slope));
    let edge=1.-smoothstep(2.55-stepMetres*.48,2.55+stepMetres*.52,border);
    c=mix(c,dark,.88*edge);
    let paving=textureSampleLevel(shade_map,linear_sampler,vec2f(uv.x,1.-uv.y),0.);
    let mark=1.-smoothstep(.566,.85,paving.a);
    let u=p.x+13.*sin(.022*p.y)+4.7*sin(.059*p.y)-2.3*sin(.118*p.y)+1.75*sin(.039*(p.x-p.y));
    let v=p.y+12.*sin(.018*p.x)-6.3*sin(.042*p.x)+1.3*sin(.119*p.x)-2.2*sin(.037*(p.x+p.y));
    let axis=vec2f(u,v);
    let roads=abs(fract(axis/96.+.5)-.5)*96.;
    let track=min(roads.x,roads.y);
    let secondary=trail(axis);
    let aa=stepMetres*.65;
    let block=(1.-mark)*select(1.,.17,inCourt(p));
    let branch=1.-smoothstep(-.67-aa,-.67+aa,secondary);
    let pathInk=1.-smoothstep(1.37-aa,1.37+aa,track);
    c=mix(c,paper,block*(.144*branch+.31*pathInk+.09*(1.-paving.r)));
    c=mix(c,dark,mark*.409);
    let grid=abs(fract(uv*10.+.5)-.5)*100.;
    c+=.055*paper*(1.-smoothstep(.0,stepMetres*.9,min(grid.x,grid.y)));
    return c;
}
