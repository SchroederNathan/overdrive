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
