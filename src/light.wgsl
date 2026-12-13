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
    let ij=vec2i(floor(uv));
    let uvw=fract(uv);
    // Sampler filtering happens after the four depth comparisons. Linear
    // filtering of packed depth would light a false slope along every wall.
    let delta=vec4f(lightDepth(ij),lightDepth(ij+vec2i(1,0)),
                    lightDepth(ij+vec2i(0,1)),lightDepth(ij+vec2i(1,1)))-p.z;
    let bias=.22+.44*(1.-min(1.,slope));
    let light=vec4f(1.)-smoothstep(vec4f(bias),vec4f(bias+.58),delta);
    return mix(mix(light.x,light.y,uvw.x),mix(light.z,light.w,uvw.x),uvw.y);
}

fn daylight(o:Painted,n:vec3f,band:f32,base:vec3f)->vec3f {
    let pos=o.world;
    let id=o.info.x;
    let model=o.info.y;
    let water=model==30. && o.params.x==3.;
    let creature=(model>=0. && model<14.) || model==60.;
    let leaf=(model>=42. && model<=47.) || (model>=90. && model<=97.);
    let glow=(model>=102. && (id== -5. || id== -7.)) || (o.color.g>.87 && o.color.b>.87 && o.color.r<.68);
    if glow || model==31. || model==55. || (model==30. && !water) || model==99. || model==100. ||
        max(abs(pos.x),abs(pos.y-360.))>499.9 { return base; }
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
    return rgb;
}
