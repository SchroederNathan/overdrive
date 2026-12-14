// High-instance plants have no mechanical joints or ink hull pass.
// Both tree ranges share the same wind, root height and canopy lighting.
@vertex fn grow(raw:KitVertex)->Painted{
    let v=decodeKit(raw);
    let t=atlas[exact_record(v.instance).word0];
    let model=t.size.w;
    let scale=t.size.xyz;
    let id=v.pos.w;
    let tm=game.clock.x;
    var p=v.pos.xyz;
    var n=v.norm.xyz;
    var o:Painted;
    o.local=p;
    o.info=vec3f(id,model,v.hull.w);
    o.params=t.params;
    o.border=v.hull.xyz;
    o.color=unpack(v.norm.w);
    if model>=90. && model<=97. {
        let tree=model<=93.;
        let breeze=tm*1.77+t.at.y*.29+t.at.x*.14;
        let gust=sin(breeze+p.z*.92)+.32*sin(breeze*2.5+p.x);
        if tree && id< -2. {
            // Drop leaf fronds and bark grooves before the canopy
            // switches to its common outer silhouette.
            o.params.w=min(t.params.w,-smoothstep(56.,82.,distance(t.at.xy,eye().xy)));
        }
        if tree {
            // Wind bends the trunk first, with extra flutter at the
            // outer leaves. Pendants swing more slowly than the fans.
            let arc=smoothstep(.72,4.8,p.z);
            p.x+=.108*arc*gust;
            p.y+=.035*arc*sin(.83*breeze-.58*p.z);
            if id== -3. || id== -6. {p.z+=.029*sin(3.8*breeze+5.7*p.x+3.*p.y);}
            if id== -4. && model!=93. {p.x+=.071*sin(.98*breeze+p.x+.74*p.z);}
        } else if id== -2. {
            p.x+=.093*gust*max(p.z,0.);
            p.z+=.035*gust*abs(p.y);
        }
    }
    if model==38. {
        // The stems sit across the rock bevel. Only the hanging
        // tips can sway, even on a deep, wide shelf.
        let hanging=max(0.,-p.z-.12);
        p.y-=hanging*.047*sin(tm*1.33+t.at.x+p.z)/scale.y;
    }
    if model==23. {p.x+=.035*p.z*sin(tm*2.+t.at.y+p.z);}
    if model>=42. && model<=47. {
        let bend=select(.15,.016,model==45.);
        let wave=sin(dot(t.at.xy+p.xy,vec2f(.92,.44))+tm*2.1)+.39*sin(t.at.y*3.1-tm*3.);
        p.x+=bend*wave*max(0.,p.z);
        p.y+=bend*.37*wave*max(0.,p.z);
    }
    p*=scale;
    p=t.at.xyz+vec3f(rotate(p.xy,-t.at.w),p.z);
    n=n/max(scale,vec3f(.01));
    n=vec3f(rotate(n.xy,-t.at.w),n.z);
    if model==94. || model==95. || (model>=42. && model<=47. && model!=45.) {
        p.z+=dot(t.params.yz,p.xy-t.at.xy);
        n=vec3f(n.xy-n.z*t.params.yz,n.z);
    }
    o.world=p;
    o.normal=normalize(n);
    o.clip=clip(camera(p));
    return o;
}

@fragment fn garden(o:Painted)->@location(0) vec4f{
    return leafColor(o,brushAt(o),0.);
}
@fragment fn fronds(o:Painted)->@location(0) vec4f{
    let b=brushAt(o);
    if faded(o) {discard;}
    var spray=0.;
    if o.info.y>=90. && o.info.y<=93. && o.info.x== -6. {
        let rosette=textureSampleLevel(leaves,linear_sampler,o.border.xy,0.);
        if rosette.a<.49 {discard;}
        spray=rosette.r;
    }
    return leafColor(o,b,spray);
}

fn leafColor(o:Painted,b:Brush,spray:f32)->vec4f{
    let n=b.n;let l=b.l;let band=b.band;
    let lx=b.lx;let ly=b.ly;
    let c=o.color;let id=o.info.x;let model=o.info.y;
    let pos=o.world;let tm=game.clock.x;
    let dist=length(pos-eye());
    var rgb=c*mix(vec3f(.43,.387,.559),vec3f(1.16,1.09,.988),band)+vec3f(.021,.029,.069)*(1.-band);
    if model==38. && c.g>c.r {
        // Translucent leaves catch sun on both sides of the fold. Grade
        // towards the tips in shade below the shelf.
        let rim=plate(o.local.z+.17*abs(l),-.33,.039);
        let light=.63+.22*plate(abs(l),.51,.037)+.24*rim;
        rgb=c*light*mix(vec3f(.83,.95,1.19),vec3f(1.06,1.02,.88),rim);
    }else if model==23. || (model>=42. && model<=47.) {
        let variation=fract(o.params.x);
        let tree=model==45.;
        let leaf=c.g>c.r*.95;
        if leaf || model==43. {
            // Thin leaves are lit through both faces. Break up the root and
            // tip bands per clump so the meadow doesn't form horizontal stripes.
            let h=o.local.z*select(2.78,.267,tree)+.27*(variation-.5)+.13*abs(l);
            let tip=plate(h,.795,.027);
            let root=.64*plate(h,.32,.037)+.36*tip;
            let light=.643+.19*plate(abs(l),.29,.023)+.167*plate(abs(l),.725,.02);
            rgb=c*light*(.77+.255*variation)*mix(vec3f(.39,.487,.482),vec3f(1.38,1.32,1.08),root);
            rgb+=vec3f(.095,.075,.016)*tip;
            if o.params.x>=2. {
                let tint=select(vec3f(1.32,.813,.6),vec3f(.879,.719,1.317),o.params.x>=3.);
                rgb=mix(rgb,rgb*tint,.85);
            }
            if model==42. || model==46. {
                let gold=inkWash(pos.xy*.174+.38);
                let dry=plate(gold,.646,.044);
                rgb*=mix(vec3f(.941,.974,1.034),vec3f(1.216,.89,.873),dry);
            }
            if model==43. && c.r>.8 {rgb=c*1.07;}
            if tree {rgb*=1.+.92*paperAt(o.local.xy*.36).a;}
        } else {
            rgb*=.94+paperAt(vec2f(o.local.x+o.local.y,o.local.z*.28)*.36).r*1.32;
        }
    }else if model>=90. && model<=97. {
        let canopy=model<=93.;
        let leaf=(id<= -2. && id>= -4.) || id== -6. || !canopy;
        let tilt=vec2f(.38,.45);
        let grad=mat2x2f(lx.xz+tilt*lx.y,ly.xz+tilt*ly.y);
        let brush=maskAt(pigments,o.local.xz+tilt*o.local.y,vec2f(.49),grad);
        if leaf {
            let height=select(o.local.z*1.45,(o.local.z-1.94)*.451,canopy);
            let tuft=inkWash((o.local.xy+.54*o.local.z)*3.71);
            let facing=select(abs(l)*.779,l,id== -2. && canopy);
            let lit=plate(facing+.37*height+.23*tuft,.618,.046);
            let warm=fract(o.params.x)-.5;
            let wash=mix(vec3f(.752,.68,.838),vec3f(1.067,1.09,.964),lit);
            rgb=c*wash*(.949+.142*warm+.41*brush.a+.122*tuft);
            rgb*=vec3f(1.+warm*.21,1.+warm*.09,1.-warm*.256);
            rgb+=vec3f(.073,.052,.018)*plate(height,.94,.058)*lit;
            if canopy && id== -6. {
                let edge=mix(spray,.69,smoothstep(12.,61.,dist));
                rgb*=.289+1.13*edge;
            } else if canopy && id== -2. {
                let sprays=textureSampleGrad(leaves,surface_sampler,leavesPlane(o.local),leavesPlane(lx),leavesPlane(ly)).g;
                rgb*=1.+(sprays-.542)*(.837-.741*smoothstep(11.,54.,dist));
            }
            if model==93. && id== -4. && c.r>c.g {
                // Ink the waxy shoulder using the fig's rounded hull.
                let view=normalize(eye()-pos);
                let skin=normalize(o.border+.23*n);
                let glint=dot(skin,normalize(view+vec3f(-.54,-.31,.734)));
                let close=1.-smoothstep(4.,15.,dist);
                let rim=1.-plate(abs(dot(view,skin)),.19,.064);
                rgb=c*(.913+.42*band+brush.g*.347)+vec3f(.144,.067,.038);
                rgb+=close*vec3f(.667,.672,.476)*(plate(glint,.957,.009)+.28*plate(glint,.874,.011));
                rgb*=1.-.56*rim*close;
            }
            if model==95. && c.g>.61 && c.b>.67 {
                rgb=c*(1.13+.092*sin(3.14*tm+pos.x))+vec3f(.037,.144,.263);
            } else if model==91. && c.b>.95 {rgb=c*1.14;}
        }else{
            let rings=vec2f((o.local.x+.926*o.local.y)*2.12,o.local.z*.468);
            let bark=textureSampleLevel(leaves,wrap_sampler,rings*vec2f(.353,.56)+brush.rr*.14,0.).b;
            let vein=plate(bark,.62,.021);
            rgb*=.86+.22*plate(o.local.z,.46,.124)+.48*brush.r+(1.16*(bark-.5)+.088*vein)*(1.-smoothstep(13.,45.,dist));
            if model==93. && o.local.z<.67 {rgb=mix(rgb,vec3f(.208,.317,.087),.582*plate(brush.a+.28*n.z,.191,.034));}
        }
    }
    return finishSurface(o,b,rgb);
}
