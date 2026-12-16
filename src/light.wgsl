// Direct light is tested at the height of the receiver, including on a
// moving creature, tree canopy, wall or the upper of two stacked routes.
@group(1) @binding(12) var visibility: texture_2d<f32>;
const TOWARDS_SHADOW=vec2f(.78,.54);
fn surveyTexel(uv:vec2f)->vec2f {
    return (uv+vec2f(560.,200.))*(f32(textureDimensions(visibility).x)/1120.)-.5;
}
fn lightDepth(i:vec2i)->f32 {
    return dot(textureLoad(visibility,i,0).rg,vec2f(256.,1.)*(255./192.))-96.;
}
fn lightAt(pos:vec3f,n:vec3f)->f32 {
    let slope=abs(n.z-dot(n.xy,TOWARDS_SHADOW));
    let normal=select(vec3f(0.),n,dot(n,vec3f(-.78,-.54,1.))>0.);
    let p=pos+normal*.23;
    let uv=surveyTexel(p.xy+TOWARDS_SHADOW*p.z);
    let bias=.22+.44*(1.-min(1.,slope));
    if game.quality.x<.5 {
        return 1.-smoothstep(bias,bias+.58,lightDepth(vec2i(round(uv)))-p.z);
    }
    let ij=vec2i(floor(uv));
    let uvw=fract(uv);
    // Gather the packed high and low bytes separately. WGSL starts
    // at the lower left of the footprint. Reorder to horizontal pairs
    // before filtering the four comparisons, never the packed depths.
    let centre=vec2f(ij+vec2i(1))/vec2f(textureDimensions(visibility));
    let hi=textureGather(0,visibility,linear_sampler,centre).wzxy;
    let lo=textureGather(1,visibility,linear_sampler,centre).wzxy;
    let delta=hi*(256.*255./192.)+lo*(255./192.)-96.-p.z;
    let light=vec4f(1.)-smoothstep(vec4f(bias),vec4f(bias+.58),delta);
    return mix(mix(light.x,light.y,uvw.x),mix(light.z,light.w,uvw.x),uvw.y);
}

fn daylight(o:Painted,n:vec3f,band:f32,base:vec3f)->vec3f {
    let pos=o.world;
    let id=o.info.x;
    let model=o.info.y;
    let water=model==30. && o.params.x==3.;
    let creature=(model>=0. && model<14.) || model==60.;
    let leaf=model==23. || model==157. || model==158. || (model>=42. && model<=47.) || (model>=90. && model<=97.);
    let glow=(model>=102. && (id== -5. || id== -7.)) || (model!=21. && o.color.g>.87 && o.color.b>.87 && o.color.r<.68);
    if glow || (creature && o.color.r>.94 && o.color.g<.44) || (model==95. && o.color.g>.61 && o.color.b>.67) || model==31. || model==55. || (model==30. && !water) || model==99. || model==100. ||
        (model==145. && id== -2.) || max(abs(pos.x),abs(pos.y-360.))>499.9 { return base; }
    let l=lightAt(pos,select(n,vec3f(0.,0.,1.),leaf));
    let exposure=.18+.82*smoothstep(.055,.964,l);
    let dusk=smoothstep(390.,693.,pos.y);
    // In shade the light comes from open sky and the surrounding rock.
    // Faces already on the dark cel plate retain reflected light.
    let fill=mix(vec3f(.34,.46,.652),vec3f(.431,.34,.654),dusk);
    let shade=mix(vec3f(.817,.796,.947),fill,select(band,.89,leaf));
    let weight=select(select(1.,.61,water),.36,creature);
    let bounce=vec3f(.019,.021,.033)*(1.-exposure)*(.5+.5*abs(n.z));
    var rgb=mix(base,base*mix(shade,vec3f(1.),exposure)+bounce,weight);
    if !creature {
        let projection=(pos.xy+pos.z*TOWARDS_SHADOW)*.013+vec2f(-.012,.004)*game.clock.x;
        let dapple=plate(inkWash(projection),.643,.073);
        rgb*=mix(vec3f(1.034,1.006,.979),vec3f(.74,.83,.972),dapple*(.31+.69*exposure));
        rgb*=mix(vec3f(1.),mix(vec3f(.763,.787,1.13),vec3f(1.115,.882,.846),band),dusk);
    }
    let range=1.-smoothstep(84.,151.,length(pos-eye()));
    if game.quality.x>.5 && range>0. {rgb+=bounceLight(pos,n,rgb)*range;}
    return rgb;
}

// A tile is four metres on a side. The light list is static and only
// nearby cells are visited, regardless of the number of houses in town.
@group(1) @binding(13) var lamplight: texture_2d<f32>;
fn bounceLight(pos:vec3f,n:vec3f,base:vec3f)->vec3f {
    let tile=floor((pos.xy+vec2f(512.,152.))*.25);
    let count=i32(textureDimensions(lamplight).x/256u);
    let key=vec2i(tile)*vec2i(count,1);
    let center=tile*4.-vec2f(510.,150.);
    var energy=vec3f(0.);
    for(var i=0;i<count;i++){
        let lamp=round(textureLoad(lamplight,key+vec2i(i,0),0)*255.);
        if lamp.w<.5 {break;}
        let v=vec3f(center+(lamp.xy-128.)*(1./12.),lamp.z*.5-40.)-pos;
        let r=array<f32,5>(8.,5.,6.,6.,4.)[u32(lamp.w)-1u];
        let d2=dot(v,v);
        if d2>=r*r {continue;}
        var pigment=array<vec3f,5>(
            vec3f(1.28,.285,.027),vec3f(.54,.278,.085),vec3f(.058,.62,.75),
            vec3f(.451,.174,.7),vec3f(.046,.286,.397)
        )[u32(lamp.w)-1u];
        let direct=dot(n,v)*inverseSqrt(d2+.001);
        if lamp.w==1. {
            let t=game.clock.x*6.5+lamp.z;
            pigment*=.96+.061*sin(t)+.045*sin(2.76*t);
        }
        let falloff=1.-d2/(r*r);
        let celMask=.17+.49*plate(direct,.09,.054)+.34*plate(direct,.562,.041);
        energy+=pigment*(falloff*falloff)*celMask;
    }
    return energy*(.402+base*.61);
}
