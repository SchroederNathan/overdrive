// The same warped road coordinates and elevations used by world.rs.
// Main tracks meet at crossings. Narrow trails cut both diagonals and
// curl around a pair of hub rings and a broken outer rim.
fn trail(survey:vec2f)->f32 {
    let u=survey.x;
    let v=survey.y;
    let track=abs(fract(vec2f(u,v)/96.+.5)-.5)*96.;
    let diagonal=abs(fract(vec2f(u-v+96.,u+v-96.)/vec2f(288.,384.)+.5)-.5)*vec2f(288.,384.);
    let radius=length(vec2f(u,v-360.));
    let rings=abs(fract((radius-109.)/163.+.5)-.5)*163.;
    let dirt=min(track.x,track.y)-1.79;
    let fork=min(diagonal.x,diagonal.y)*.70710678-1.07;
    return min(min(dirt,fork),rings-1.43);
}
fn district(p:vec2f)->vec2f {
    let h=p.y+34.*sin(.016*p.x)+13.*sin(.041*p.x);
    return smoothstep(vec2f(342.,574.),vec2f(414.,650.),vec2f(h));
}

// Bare planks, chipped paint, stone courses and a smooth periodic octave.
@group(1) @binding(9) var glaze: texture_2d<f32>;
@group(1) @binding(10) var wrap_sampler: sampler;
fn finishAt(uv:vec2f)->vec4f{
    return textureSampleLevel(glaze,wrap_sampler,uv,0.)-.502;
}
fn inkWash(p:vec2f)->f32{
    return textureSampleLevel(glaze,wrap_sampler,p*(1./16.),0.).a;
}
// Broad strata for the far sandstone and longer vertical fissures on
// granite. Fade the pen work first so it never shimmers on the skyline.
fn valleyPaint(o:Painted,n:vec3f,band:f32,dist:f32)->vec3f{
    let p=o.world;
    let ground=o.info.x==0.;
    let granite=o.info.y==100.;
    let wall=1.-plate(abs(n.z),.72,.13);
    let uv=select(p.xy,vec2f(select(p.x,p.y,abs(n.x)>.73),p.z),wall>.5);
    let dusk=smoothstep(430.,656.,p.y);
    let shade=vec3f(.446,.384,.542);
    let sunlight=vec3f(1.16,1.083,.964);
    var color=o.color;
    if ground {
        let stone=mix(vec3f(.802,.437,.259),vec3f(.43,.314,.527),dusk);
        color=mix(stone,vec3f(.976,.738,.485),.55*plate(n.z,.82,.054));
    }
    let relief=1.-smoothstep(155.,375.,dist);
    if relief>0. {
        let warp=inkWash(uv*.065);
        let fault=inkWash(uv*vec2f(.78,.117));
        let strata=fract(.142*p.z+.58*warp+.19*fault);
        let edge=1.-plate(strata,.052,.035);
        let lip=plate(strata,.936,.036);
        let split=1.-plate(abs(fault-.482),.018,.015);
        let shine=plate(fault,.565,.025);
        let grain=finishAt(uv*vec2f(.041,.069)+.06*warp).r;
        let scratches=paperAt(uv*.049);
        let wash=plate(warp+.18*fault,.654,.031)-.5;
        let bedding=wall*select(1.,.34,granite)*(.172*lip-.48*edge);
        let seam=wall*select(.53,.94,granite)*(.092*shine-.41*split);
        let hatch=grain*.57+scratches.b*.72+scratches.r*.76;
        color*=1.+relief*(bedding+seam+.194*wash+hatch*(1.-smoothstep(90.,220.,dist)));
    }
    let base=1.-smoothstep(-13.,21.,p.z);
    let mist=mix(vec3f(.831,.717,.665),vec3f(.709,.414,.593),dusk);
    return mix(color*mix(shade,sunlight,band),mist,.63*base);
}
fn metalwork(o:Painted,base:vec3f,n:vec3f,band:f32,dist:f32)->vec3f{
    let model=o.info.y;
    let q=o.local;
    let uv=vec2f(q.x+.57*q.y,q.z+.68*q.y);
    let wear=finishAt(uv*.27);
    let stain=paperAt(uv*.34);
    let fine=1.-smoothstep(24.,78.,dist);
    let wood=o.color.r>o.color.g*1.29 && o.color.g>o.color.b*1.26 && o.color.r<.82;
    let patina=select(wear.g,wear.r,wood);
    let tint=vec3f(.995,.763,.455);
    let gleam=plate(dot(n,normalize(normalize(eye()-o.world)+vec3f(-.566,-.392,.726))),.961,.011);
    var color=base*(1.+(.57*patina+.68*stain.b+.25*stain.r)*fine);
    color+=tint*gleam*select(.19,.06,wood);
    if model==74. && q.z> -4.7 {
        // Stitched gores follow the fabric on the courier's curved envelope.
        let seam=abs(fract(q.x*.41)-.5);
        color*=.96+.09*plate(n.z,.1,.041)-.23*(1.-plate(seam,.011,.005));
    }
    if model==84. || model==98. {
        let gem=plate(o.color.b,.69,.05);
        color+=gem*o.color*(.27+.16*sin(game.clock.x*1.65+q.z*1.7));
    }
    if o.color.g>.83 && o.color.b>.81 && o.color.r<.65 {
        color=o.color*1.15+vec3f(.14,.045,0.);
    }
    return color*(.89+.11*plate(q.z,.32,.09)+.036*band);
}

// Local coordinates keep masonry courses horizontal even where a house
// sits across a steep hill. The large fields change colour house by house.
fn facade(o:Painted,n:vec3f,band:f32,d:f32)->vec3f {
    let kind=o.info.y;
    let q=o.local;
    let surface=o.info.x;
    let city=floor((kind-102.)*.25);
    let uv=select(vec2f(q.x+q.y,q.z),q.xy,abs(n.z)>.72);
    let grime=finishAt(uv*vec2f(.21,.162));
    let print=paperAt(uv*.325);
    let fine=1.-smoothstep(17.,89.,d);
    let pane=o.color.r<.2 && o.color.g>o.color.r*1.6;
    let wood=o.color.r>.3 && o.color.r<.71 && o.color.r>o.color.g*1.42;
    let oxide=city==2. && o.color.r>.43 && o.color.g<.55;
    let plaster=city<2. && o.color.r>.75 && o.color.b>.48;
    var albedo=o.color;
    let seed=o.params.x;
    if surface== -3. && o.color.g<.58 && seed>.58 {
        albedo=select(vec3f(.058,.52,.53),vec3f(.87,.29,.13),o.color.g>o.color.r);
    }
    if plaster {
        albedo*=mix(vec3f(.85,.61,.51),vec3f(1.11,1.14,1.17),seed);
    }
    // Repaint the cloth, plaster and enamel independently so neighbours
    // read as a row of different trades even when the floor plan matches.
    let cool=o.color.g>o.color.r*1.41 && o.color.b>.28;
    let red=o.color.r>.59 && o.color.g<.39 && o.color.b<.27;
    if city==0. && cool && seed<.35 {albedo=albedo.gbr*vec3f(1.27,.782,.871);}
    if city==1. && (red || cool) && seed<.48 {
        albedo=select(vec3f(.787,.275,.16),vec3f(.054,.416,.446),red);
    }
    if city==2. && !oxide && o.color.b>.28 && o.color.r<.6 {
        albedo=mix(albedo,albedo.bgr*vec3f(1.48,.92,.53),plate(seed,.49,.012)*.77);
    }
    if city==3. && o.color.b>.28 && o.color.r<.55 {
        albedo=mix(albedo,albedo.brg*vec3f(1.28,.867,1.63),plate(seed,.61,.044)*.84);
    }
    let scraps=(.61*print.b+.32*print.r+select(.61*grime.g,.71*grime.r,wood))*fine;
    let dry=smoothstep(-.29,1.34,q.z+grime.g*.91);
    var shadow=vec3f(.472,.407,.526);
    var rgb=albedo*mix(shadow,vec3f(1.135,1.09,1.024),band)+vec3f(.024,.036,.059)*(1.-band);
    rgb*=.86+.14*dry+scraps;
    if oxide || plaster || city==3. {
        let freq=select(vec2f(.69,1.35),vec2f(1.084,2.29),oxide);
        let row=uv*freq+grime.g*.033;
        let cuts=abs(fract(row+vec2f(floor(row.y)*.5,0.))-.5);
        let joint=plate(max(cuts.x,cuts.y),.453,.028);
        let reveal=select(.9,plate(grime.g,.029,.024),plaster);
        rgb*=1.-joint*fine*reveal*select(.157,.32,oxide);
    }
    let v=normalize(eye()-o.world);
    let spec=plate(dot(n,normalize(v+vec3f(-.566,-.392,.726))),.934,.012);
    if !wood && !plaster && surface!= -3. {
        rgb+=vec3f(1.,.82,.494)*spec*.217;
    }
    if pane {
        let rim=plate(1.-abs(dot(v,n)),.715,.051);
        rgb+=vec3f(.106,.306,.383)*rim*.58;
    }
    if surface== -5. {
        let flicker=sin(game.clock.x*2.11+q.z*1.73+seed*13.);
        rgb=albedo*(1.27+.1*flicker);
        if (kind==110. || kind==111.) && q.z<1.86 && abs(q.x)<2.1 {
            let x=fract(q.x/1.41+.5)-.5;
            let fire=inkWash(vec2f(7.25*q.x,2.79*q.z-game.clock.x*3.71));
            let jet=inkWash(vec2f(11.4*q.x+fire,4.3*q.z-game.clock.x*5.6));
            let heat=.65*fire+.36*jet-.387*q.z-.73*abs(x);
            rgb=mix(vec3f(.372,.047,.031),vec3f(1.,.253,.024),plate(heat,-.212,.072));
            rgb=mix(rgb,vec3f(1.,.683,.075),plate(heat,.035,.053));
            rgb=mix(rgb,vec3f(1.,.975,.677),plate(heat,.29,.033));
        }
    }
    if surface== -7. {
        rgb=albedo*(1.2+.27*plate(sin(q.z*4.+game.clock.x*12.+q.x),.27,.07));
    }
    return rgb;
}
