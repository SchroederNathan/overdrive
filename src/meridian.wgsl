// Inlaid stonework at Titan Gate. Coordinates in the relief are measured in
// panel widths. The same eclipse appears in the sky above the Hollow Court.
fn meridian(o:Painted,n:vec3f,band:f32,d:f32)->vec3f {
    let q=o.local;
    let top=q.z>=1.0199 && n.z>.99;
    let wall=select(q.x* -sign(q.y),q.y*sign(q.x),abs(q.x)>abs(q.y));
    let uv=select(vec2f(wall,q.z),q.xy,top);
    let metres=uv*o.params.xy;
    let ratio=o.params.y/o.params.x;
    let seed=fract(o.params.z);
    let main=o.params.z>=4.;
    let aa=clamp(1.36*d/(game.lens.z*exact_globals.viewport.y*o.params.x),.00056,.03);
    let fine=1.-smoothstep(.004,.014,aa);
    let wear=paperAt(metres*vec2f(.079,.124)+seed);
    let varnish=finishAt(metres*vec2f(.17,.31));
    let wash=inkWash(metres*vec2f(.91,.147)+seed);
    let rim=1.-plate(dot(n,normalize(eye()-o.world)),.37,.081);
    let gold=mix(vec3f(.556,.335,.222),vec3f(1.016,.702,.341),band)+vec3f(.211,.13,.044)*rim;
    let patina=plate(wash+varnish.g*.27,.678,.042);
    let gilt=mix(gold,vec3f(.193,.415,.404),.36*patina)*(1.+.62*varnish.g*fine);
    let coal=vec3f(.064,.057,.129);
    let stone=mix(vec3f(.174,.153,.26),vec3f(.432,.343,.413),band);
    let tile=stone*(.87+.192*plate(wash,.489,.038)+.1*seed);
    let glass=vec3f(.245,1.164,1.46);
    let tooth=1.+(1.46*wear.r+.54*wear.b+.29*varnish.b)*fine;
    if top {
        // Broken corner keys point inwards from all four edges. Keep the
        // centre quiet so the brink and shadows stay legible while landing.
        let a=abs(q.xy);
        let u=min(a.x,a.y);
        let v=max(a.x,a.y);
        let bevel=max(v,(u+v+.086)*.5);
        let corner=max(v,(u+v+.067)*.5);
        let key=max(abs(corner-.311),.071-u);
        let cut=min(u,abs(bevel-.424));
        var cap=tile*1.08*(1.-.54*(1.-plate(cut,.005,aa))*fine);
        cap=mix(cap,coal,1.-plate(key,.049,aa));
        cap=mix(cap,gilt,1.-plate(key,.035,aa));
        cap=mix(cap,coal,1.-plate(abs(key-.021),.003,aa));
        cap=mix(cap,coal,plate(bevel,.437,aa));
        cap=mix(cap,gilt,1.-plate(abs(bevel-.455),.006,aa));
        return cap*tooth;
    }
    let x=abs(wall);
    let z=q.z;
    let course=min(z-.145,.875-z);
    let corner=plate(x,.408,aa);
    if course<0. {
        let center=select(.088,.928,z>.5);
        let mid=abs(z-center);
        let lat=mid*ratio;
        let ledge=abs(z-select(.043,.973,z>.5))*ratio;
        let thickness=min(.041*ratio,.124);
        let edge=min(mid/.04,1.);
        var collar=mix(tile,coal,.52*edge+.24*corner);
        if mid<.041 && ratio>.35 {
            // Copper chevrons and a glazed dial set into each collar.
            let pitch=max(.074,thickness*1.29);
            let chevron=abs(fract((x-lat)/pitch+.5)-.5)*pitch;
            let line=min(chevron,lat);
            let frame=min(abs(lat-thickness*.81),abs(x-.39));
            let carved=min(line,frame);
            collar=mix(collar,gilt,1.-plate(carved,.007,aa));
            let r=length(vec2f(wall,lat));
            collar=mix(collar,coal,1.-plate(r,thickness*.96,aa));
            collar=mix(collar,gilt,1.-plate(abs(r-thickness*.872),.007,aa));
            collar=mix(collar,glass,1.-plate(abs(r-thickness*.612),.008,aa));
        }
        collar=mix(collar,gilt,1.-plate(ledge,.0045*ratio,aa));
        return collar*tooth;
    }
    if !main && ratio<.94 {
        // Lintels and the short courses at the dams have horizontal joints.
        let seam=abs(fract(metres.x*.511+.5)-.5);
        let groove=1.-plate(abs(z-.51)*ratio,.018,aa);
        let back=tile*(1.-.48*(1.-plate(seam,.012,.006))*fine);
        return mix(back,gilt,groove)*tooth;
    }
    let y=course*ratio;
    let flute=plate(x,.287,aa)*plate(y+x,.521,aa);
    let reed=abs(fract(x*27.)-.5);
    let line=min(abs(x-.288),abs(y+x-.521)+max(0.,.29-x));
    let row=fract(metres.y*.491+.3*seed);
    let split=min(min(row,1.-row)*2./o.params.x,line);
    let dark=1.-plate(split,.004,aa);
    var body=tile*(1.-.61*dark*fine+.132*rim);
    body=mix(body,coal*(1.+fine*.86*plate(reed,.261,.077)),flute);
    body=mix(body,coal,corner*.55);
    body=mix(body,gilt,1.-plate(abs(x-.389),.006,aa));
    body=mix(body,coal,1.-plate(x,.173,aa));
    body=mix(body,gilt,1.-plate(abs(x-.1425),.021,aa));
    body=mix(body,gold*1.48,1.-plate(abs(x-.155),.004,aa));
    body*=tooth;
    let flow=plate(sin(metres.y*1.92-game.clock.x*1.96+seed*7.),.907,.068);
    body+=glass*(.148+.085*flow)*(1.-plate(x,.087,.048));
    body=mix(body,glass*(.821+.252*flow),1.-plate(x,.031,aa));
    body+=vec3f(.35,.19,.113)*(1.-plate(abs(x-.024),.003,aa));
    let bit=select(2u,1u,q.y<0.);
    let socket=abs(q.y)>abs(q.x) && (u32(o.params.z)&bit)!=0u;
    // The full sun is a waymark for a landing on a bridge or an arch.
    if (u32(o.params.z)&8u)!=0u && !socket {
        let size=min(1.,.742*ratio);
        let p=vec2f(wall,(z-.6936)*ratio)/size;
        let r=length(p);
        let sun=length(p-vec2f(.052,.029));
        let v=abs(p.y-.461*p.x);
        let jump=max(abs(p.x)-.314,v-.026);
        let edge=min(r-.217,jump);
        body=mix(body,coal,1.-plate(edge,.014,aa));
        body=mix(body,gilt,1.-plate(abs(r-.189),.021,aa));
        body=mix(body,gilt*.791,1.-plate(r,.168,aa));
        body=mix(body,coal,1.-plate(sun,.167,aa));
        body=mix(body,tile*.712*tooth,1.-plate(sun,.154,aa));
        body=mix(body,gold*1.14,1.-plate(abs(r-.202),.003,aa));
        body=mix(body,gilt,1.-plate(jump,-.006,aa));
        let highlight=max(abs(p.x)-.301,abs(p.y-.461*p.x-.013)-.004);
        body=mix(body,vec3f(1.31,.989,.581),1.-plate(highlight,0.,aa));
    }
    if main && seed>.257 && !socket {
        // Chased tulip tips rise from the glass of older wayside shafts.
        let arch=max(x-.282,abs(x*1.67-y+.142)-.009);
        let outer=max(.175-x,arch);
        body=mix(body,gilt,1.-plate(outer,0.,aa));
    }
    return body;
}
