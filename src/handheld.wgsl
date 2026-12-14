@group(1) @binding(11) var handheldAtlas: texture_2d<f32>;
@fragment fn label(o:Overlay)->@location(0) vec4f {
    let sprite=u32(o.paint.z);
    let k=select(sprite,32u,sprite==131u);
    let ordinary=printLabel(o);
    if (k<24u || k>=32u) && sprite!=131u {return ordinary;}
    let mark=k==24u;
    let base=vec2f(f32(max(k,25u)-25u)*128.,224.);
    let uv=select(base+o.uv*128.,o.uv*vec2f(1024.,224.),mark);
    let texel=textureSampleLevel(handheldAtlas,linear_sampler,uv/vec2f(1024.,352.),0.);
    return vec4f(texel.rgb*unpack(o.paint.x),texel.a*o.paint.y);
}
