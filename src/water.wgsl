// Trace against the upper envelope of the same geometry used for sunlight.
// Stop at the first column on the reflected ray. The overhead survey sees
// off-screen cliffs, canopies and roofs but has no moving actor silhouettes.
fn reservoirRay(origin:vec3f,direction:vec3f,sky:vec3f)->vec3f {
    var t=.85;
    var last=0.;
    let ray=vec3f(direction.xy,max(.024,direction.z));
    let start=surveyTexel(origin.xy);
    let stride=ray.xy*(f32(textureDimensions(visibility).x)/1120.);
    for(var i=0u;i<30u;i++){
        let coord=start+stride*t;
        let sample=textureLoad(visibility,vec2i(round(coord)),0);
        let alt=sample.b*255.-64.;
        if alt>origin.z+ray.z*t+.46 {
            // Refine the crossing at grazing angles, including the lip of a fall.
            var hit=sample;
            for(var j=0u;j<3u;j++){
                let mid=(t+last)*.5;
                let test=textureLoad(visibility,vec2i(round(start+stride*mid)),0);
                if test.b*255.-64.>origin.z+ray.z*mid+.46 {
                    t=mid;hit=test;
                }else{last=mid;}
            }
            let code=u32(hit.a*255.+.5);
            let p=origin+ray*t;
            if code==0u {
                let streak=inkWash(vec2f(p.x*4.,p.z*.98+game.clock.x*3.6));
                return mix(vec3f(.34,.706,.765),vec3f(.949,.989,.906),plate(streak,.46,.114));
            }
            let color=vec3f(f32(code>>5u)/7.,f32((code>>2u)&7u)/7.,f32(code&3u)/3.);
            let layer=inkWash(p.xy*.56+p.z*.24);
            let light=.52+.27*plate(layer,.52,.118);
            let bounced=color*vec3f(.915,1.,1.14)*light+vec3f(.058,.093,.128);
            return mix(bounced,sky,.63*smoothstep(23.,109.,t));
        }
        last=t;
        t+=.59+f32(i)*.171;
    }
    return sky;
}

fn playerWake(moving:f32)->f32 {
    let speed=smoothstep(.15,14.,game.condition.y);
    return game.status.w*(.15+.85*speed)*(1.-smoothstep(.91,2.31+2.66*speed,moving));
}

fn poolSurface(pos:vec3f,d:f32,tm:f32)->vec3f {
    let p=pos.xy;
    let bath=textureSampleLevel(shade_map,linear_sampler,(p+vec2f(500.,140.))*.001,0.);
    let depth=bath.g;
    let spray=1.-smoothstep(.04,.83,bath.b);
    let eyeRay=normalize(eye()-pos);
    let broad=inkWash(p*.61+tm*vec2f(.08,.196));
    let front=inkWash(p*vec2f(1.37,6.31)+tm*vec2f(-.31,1.26)+.83*broad);
    let ripple=inkWash(p*vec2f(2.93,13.78)+tm*vec2f(.48,2.16)+front*1.13);
    let grain=inkWash(p*vec2f(16.3,37.1)+tm*vec2f(-1.27,4.6));
    let moving=length(eye().xy-p);
    let wake=playerWake(moving);
    let rings=sin(moving*12.1-tm*7.9+1.46*ripple);
    let near=1.-smoothstep(10.,61.,d);
    let foam=front*.67+ripple*.33;
    let chop=.016+.028*near+.132*spray+.075*wake+.012*abs(rings);
    let normal=normalize(vec3f((broad-.5)+(grain-.5)*.42,(foam-.5)*1.97+.27*rings*wake,1./chop));
    let reflected=reflect(-eyeRay,normal);
    let angle=clamp(dot(eyeRay,normal),0.,1.);
    let fresnel=.124+.767*pow(1.-angle,3.4);
    let dusk=smoothstep(422.,673.,p.y);
    let clouds=inkWash(reflected.xy*2.61+tm*.019);
    let horizon=mix(vec3f(.976,.919,.759),vec3f(.58,.81,.982),plate(clouds,.39,.12));
    let sky=mix(mix(horizon,vec3f(.174,.589,.935),smoothstep(.15,.91,reflected.z)),
         mix(vec3f(.984,.654,.541),vec3f(.508,.398,.849),reflected.z),dusk);
    var mirror=sky;
    let weight=(1.-smoothstep(61.,103.,d))*smoothstep(.139,.219,fresnel);
    if weight>.001 {
        mirror=mix(sky,reservoirRay(pos,reflected,sky),weight);
    }
    // The two moving caustic networks have different frequencies. Keep
    // their shared glints fine, quieter and greener below the waterfall.
    let caustic=abs(inkWash(p*3.65+vec2f(-.6,.17)*tm+front*.3)-inkWash(p*2.81+vec2f(.55,.88)*tm));
    let caustics=1.-plate(caustic,.043,.026);
    let sand=vec3f(.522,.834,.641)*(.811+.24*broad);
    let clear=vec3f(.027,.598,.547)+vec3f(.073,.112,.054)*plate(broad,.53,.088);
    let deep=vec3f(.014,.268,.346);
    let pigment=mix(clear,deep,smoothstep(.41,1.46,depth+.38*(broad-.5)));
    var rgb=mix(sand,pigment,smoothstep(.014,.39,depth));
    // Follow the refracted view ray across the shallow bed. The parallax
    // vanishes at the bank and the stone relief fades in deeper water.
    let bottom=(1.-smoothstep(.16,.78,depth))*smoothstep(.12,.61,angle)
        *(1.-smoothstep(8.,21.,d));
    if bottom>.001 {
        let ray=refract(-eyeRay,normal,.751);
        let travel=min(depth/max(.39,-ray.z),1.36);
        let bed=p+ray.xy*travel+vec2f(front-.5,ripple-.5)*(.038+.13*depth);
        let stones=textureSampleLevel(prints,wrap_sampler,bed*vec2f(.32,.338),0.).a;
        let mineral=mix(vec3f(.538,.701,.544),vec3f(.277,.634,.651),broad);
        let gravel=mineral*(.47+1.05*stones)+vec3f(.184,.115,.045)*plate(stones,.74,.048);
        rgb=mix(rgb,gravel,bottom*(.518+.261*plate(broad,.51,.12)));
    }
    rgb+=near*(caustics*vec3f(.083,.14,.089)+.083*(ripple-.45))*(1.-depth*.73);
    rgb=mix(rgb,mirror,fresnel*(1.-spray*.46));
    let sun=max(0.,dot(reflected,normalize(vec3f(-.78,-.54,1.))));
    rgb+=vec3f(1.,.871,.544)*(.36*pow(sun,55.)+.84*plate(sun,.996,.0018));
    // Ragged contact foam, a second thin wake left on the retreating
    // bank, and a handful of fractured strokes catching direct light.
    let shore=depth+.09*(grain-.5)+.13*(ripple-.5)+.041*sin(tm*2.6+2.1*front);
    let offset=abs(shore-.153-.046*sin(tm*2.13+front*3.7));
    let broken=(1.-plate(offset,.017,.013))*plate(foam,.466,.055);
    let churn=spray+.47*(ripple-.5)+.52*(grain-.5);
    let splash=max(1.-plate(shore,.048,.021),plate(churn,.61,.057));
    let spec=plate(front*.381+.37*ripple+.249*grain,.777,.031)*near;
    let lip=max(broken,max(splash,spec*.92));
    rgb=mix(rgb,vec3f(.698,.937,.864),.58*plate(churn,.21,.11));
    rgb=mix(rgb,vec3f(.941,.994,.938),max(lip,wake*plate(rings,.8,.066)));
    return rgb;
}

fn fallingWater(p:vec3f,q:vec3f,tm:f32)->vec3f {
    // Droplets accelerate as they fall. Start with a calmer lip, break
    // the sheet into ribbons and pass the lower edge into aerosol.
    let fall=sqrt(max(0.,1.023-q.z));
    let speed=tm*2.47-11.7*fall;
    let warp=.08*sin(p.x*4.2+speed*.61)+.19*inkWash(vec2f(p.x*.93,speed*.56));
    let stream=inkWash(vec2f(p.x*5.21+warp,speed*.57));
    let lace=inkWash(vec2f(16.3*p.x+2.*warp,speed*1.72));
    let foam=inkWash(vec2f(p.x+warp,speed*1.17));
    let thickness=1.-abs(q.x)*2.;
    // While the rails contain the flow the whole width stays wet.
    // Below the bracket the outer edge can shear off into droplets.
    let split=1.-smoothstep(.83,.957,q.z);
    let margin=thickness+mix(.012,-.04+.12*(lace-.5)+.09*warp,split);
    if margin<0. { discard; }
    let mist=1.-smoothstep(.005,.196,q.z);
    let surge=.56*stream+.22*foam+.22*lace+.12*mist+.083*plate(q.z,.94,.039);
    let under=vec3f(.08,.409,.511);
    let milk=vec3f(.868,.961,.923);
    var rgb=mix(under,vec3f(.254,.709,.777),plate(surge,.333,.047));
    rgb=mix(rgb,vec3f(.558,.872,.856),plate(surge,.455,.033));
    rgb=mix(rgb,milk,plate(surge,.588,.044));
    rgb=mix(rgb,vec3f(1.,.994,.958),plate(surge,.716,.019));
    rgb=mix(rgb,vec3f(.768,.934,.906),mist*.71);
    return mix(vec3f(.086,.302,.361),rgb,plate(margin,.011,.01));
}

// Keep the current in metres across both a narrow spill and a broad
// sluice. The last row shares the exact foam pattern of the curtain.
fn weirWater(o:Painted,tm:f32)->vec3f {
    let q=o.local;
    let x=o.world.x;
    let rolled=smoothstep(.004,.399,.086-q.z);
    let along=q.y+min(q.z-.086,0.)*.575+tm*2.93;
    let swell=inkWash(vec2f(x*2.12,along*.97));
    let silk=inkWash(vec2f(x*8.91+.69*swell,along*1.74));
    let bead=inkWash(vec2f(x*25.75,along*9.39)+swell*2.21);
    let churn=.27*smoothstep(.094,.413,q.y)+.18*rolled;
    let rail=smoothstep(.425,.494,abs(q.x));
    let surge=.52*silk+.32*swell+.16*bead+churn+.134*rail;
    var color=mix(vec3f(.024,.322,.436),vec3f(.087,.649,.694),plate(surge,.394,.036));
    color=mix(color,vec3f(.356,.866,.82),plate(surge,.539,.026));
    color=mix(color,vec3f(.918,.993,.94),plate(surge,.694,.042));
    if rolled>0. {
        let curtain=fallingWater(o.world,vec3f(q.xy,1.),tm);
        return mix(color,curtain,rolled);
    }
    return color;
}


// Each flower sits on a fan of notched leaves. The narrow dark shapes
// underneath pick up both the leaf shadow and a broken sky reflection.
fn waterlinePaint(o:Painted,base:vec3f,n:vec3f,l:f32,d:f32)->vec3f {
    let p=o.local;
    let id=o.info.x;
    let model=o.info.y;
    let close=1.-smoothstep(6.,22.,d);
    let flecks=paperAt((p.xy+p.z*.45)*1.31)*close;
    let view=normalize(eye()-o.world);
    if model==159. {
        let level=o.world.z-o.params.x;
        let grain=inkWash(o.world.xy*17.+game.clock.x*vec2f(.36,1.84));
        let mark=level+.026*(grain-.49);
        let wet=plate(mark,.05,.02);
        let tip=dot(n,normalize(view+vec3f(-.57,-.43,.73)));
        let glint=plate(tip,.96,.015)*close;
        let vein=1.-plate(abs(p.y*.36-p.x-p.z*.91+.043+.067*flecks.a),.008,.005);
        var rock=base*(.92+.22*wet+flecks.g+flecks.a*.41);
        rock=mix(rock*vec3f(.47,.714,.872),rock,wet);
        rock+=vec3f(.93,.909,.714)*(.32*glint+.208*vein*close);
        return mix(rock,vec3f(.724,.964,.897),.83*(1.-plate(mark,.012,.008)));
    }
    if model==157. && id== -2. {
        let glint=inkWash(o.world.xy*vec2f(13.,21.)+game.clock.x*1.84);
        return vec3f(.063,.338,.339)+vec3f(.238,.363,.349)*plate(glint,.68,.091);
    }
    let dye=array<vec3f,4>(vec3f(1.,1.056,.901),vec3f(.868,1.,1.145),
                             vec3f(1.223,.928,.773),vec3f(1.095,.779,1.373))[u32(o.params.x)];
    let fall=fract(o.params.x);
    let tip=select(p.z*1.03,p.z*7.,model==157.);
    let lit=plate(abs(l)+.546*tip,.719,.054);
    var color=o.color*mix(vec3f(.723,.78,.932),vec3f(1.113,1.134,1.),lit);
    color*=dye*(.964+.151*fall+.46*flecks.a+.267*flecks.r);
    if model==157. {
        if id<= -3. && o.color.r>o.color.g {
            let petal=select(vec3f(1.19,.775,.997),vec3f(1.146,1.019,.782),fall>.41);
            color=mix(color*petal,o.color*1.27,.4*lit);
            color+=vec3f(.181,.097,.042)*plate(tip,.845,.074);
        }else{
            let shine=abs(dot(n,normalize(view+vec3f(-.57,-.43,.73))));
            color+=vec3f(.435,.522,.317)*plate(shine,.979,.009)*close;
        }
    }
    return color;
}
