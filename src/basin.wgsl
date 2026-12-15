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
// The grain runs along the length of each sleeper, through the split end.
// Dust catches in the peg holes and fills the downhill side of the facing.
fn inlay(o:Painted,base:vec3f,n:vec3f,d:f32)->vec3f {
    let p=o.local;
    let region=u32(o.params.x);
    let seed=fract(o.params.x);
    let tint=array<vec3f,4>(vec3f(1.12,1.05,.932),vec3f(.952,1.05,1.09),vec3f(1.067,.924,.863),vec3f(.895,.872,1.21))[region];
    let pick=finishAt(p.xy*vec2f(.21,.86)+seed);
    let dust=paperAt(o.world.xy*.197);
    let near=1.-smoothstep(6.,24.,d);
    if o.info.y==136. {
        let seam=plate(abs(p.z-.12*p.y+.045*dust.a-.063),.009,.005);
        let chips=.58*pick.b+.81*dust.b+.47*dust.g;
        return base*tint*(.941+.175*seed+near*(chips-.36*(1.-seam)))*smoothstep(-.082,.085,p.z);
    }
    if o.info.x== -2. {return base;}
    let rim=plate(abs(p.y)+.031*pick.g,.112,.012);
    let cuts=plate(abs(p.x)-.28*pick.r,1.017,.023);
    let seat=1.-smoothstep(.062,.127,length(vec2f(abs(p.x)-.916,p.y)));
    let rough=mix(1.42*pick.r,.43*pick.g+.23*dust.a,cuts);
    let scuff=.16*plate(abs(p.x)+.061*pick.b,.84,.08);
    let wear=rough+.54*dust.b-.32*rim-.31*seat+scuff;
    let sunken=plate(.79*abs(p.x)+.59*pick.a+.27*dust.g,.944+.24*seed,.069);
    let ironwood=base*tint*(.807+.316*seed+near*wear);
    return mix(ironwood,ironwood*.766+vec3f(.22,.169,.11),sunken)*(.63+.37*plate(n.z,.66,.041));
}

// Wind-scoured south-west faces expose slate. The snow collects on shelves
// and runs farther down the sheltered flutes. The broadest strokes survive
// the approach from the far end of the caldera.
fn snowLine(p:vec3f,n:vec3f,color:vec3f,dist:f32,ice:f32)->vec3f {
    let east=p.x+.737*p.y;
    let across=vec2f(east-.27*p.z,p.z);
    let weather=inkWash(across*vec2f(.021,.015));
    let ribsUV=across*vec2f(.348,.086)+vec2f(1.56*weather,.12*weather);
    let fine=1.-smoothstep(219.,639.,dist);
    let slots=inkWash(ribsUV*vec2f(3.47,2.7));
    let flutes=inkWash(ribsUV)+fine*(slots-.5)*.371;
    let lee=clamp(dot(n,vec3f(.47,.29,.86)),-1.,1.);
    let drift=44.*weather+41.*flutes+37.*lee;
    let altitude=p.z+drift;
    let snow=plate(altitude,196.-19.*ice,1.4+.013*dist);
    let line=plate(altitude,189.-19.*ice,1.4+.013*dist)-snow;
    let tint=mix(vec3f(.617,.724,.847),vec3f(1.,.954,.874),plate(lee+.53*flutes,.314,.058));
    let fracture=1.-plate(abs(flutes-.448),.031,.021+.000071*dist);
    let rock=color*mix(vec3f(.653,.682,.804),vec3f(1.08,.981,.936),plate(weather+.46*flutes,.711,.043));
    let cleavage=.201*plate(flutes,.673,.034);
    let ribs=rock*(1.+(cleavage-.467*fracture)*(1.-smoothstep(327.,704.,dist)));
    return mix(ribs,tint,.91*snow)+line*vec3f(.074,.181,.212);
}

// Broad strata for the far sandstone and longer vertical fissures on
// granite. Fade the pen work first so it never shimmers on the skyline.
fn valleyPaint(o:Painted,n:vec3f,band:f32,dist:f32)->vec3f{
    let p=o.world;
    let ground=o.info.x==0.;
    let granite=o.info.y==100. || o.info.y==125. || o.info.y==123. || o.info.y==127.;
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
    if o.info.x== -2. {
        let burnish=dot(n,normalize(normalize(eye()-p)+vec3f(-.566,-.392,.726)));
        let gold=plate(color.r-color.b,.16,.012);
        let scuffs=inkWash(p.xz*.12+p.y*.065);
        let glint=(.14+.32*gold)*plate(burnish,.968,.016)*plate(scuffs,.47,.033);
        return color*mix(shade,sunlight,band)*(.77+.29*scuffs)+vec3f(1.,.739,.35)*glint;
    }
    // Long seams stay legible through the next range. Fine chips and the
    // hatching vanish first so a fast grapple never sets the cliff buzzing.
    let relief=1.-smoothstep(286.,738.,dist);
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
        let fine=1.-smoothstep(138.,333.,dist);
        let bedding=wall*select(1.,.34,granite)*(.172*lip-.48*edge)*fine;
        let seam=wall*select(.53,.94,granite)*(.092*shine-.41*split)*fine;
        let hatch=grain*.57+scratches.b*.72+scratches.r*.76;
        let face=inkWash(uv*vec2f(.027,.0085));
        let ledge=fract(p.z*.047+.31*face+.008*uv.x);
        let cut=1.-plate(ledge,.059,.029);
        let divide=1.-plate(abs(face-.437),.022,.011);
        let vein=wall*select(.265*cut+.154*divide,.32*divide,granite);
        color*=1.+relief*(bedding+seam-vein+.194*wash+hatch*(1.-smoothstep(90.,220.,dist)));
    }
    let base=1.-smoothstep(-12.,41.,p.z);
    let mist=mix(vec3f(.831,.717,.665),vec3f(.709,.414,.593),dusk);
    if o.info.y==125. || o.info.y==100. || (o.info.y==123. && p.y>595.) {
        let alpine=select(1.,smoothstep(595.,786.,p.y),o.info.y==123.);
        let stone=mix(color,vec3f(.486,.438,.577),.65*alpine*step(.062,color.g-color.b));
        color=mix(color,snowLine(p,n,stone,dist,alpine),alpine);
    }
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
    let broad=select(1.,.18+.82*smoothstep(.42,2.4,dist),model==85. || model==86.);
    var color=base*(1.+(.57*patina+.68*stain.b+.25*stain.r)*fine*broad);
    color+=tint*gleam*select(.19,.06,wood);
    if model==74. && q.z> -4.55 && o.info.x== -1. {
        // A pair of stitch lines around each lashing and a gently worn
        // panel down the length of the envelope. Catch the lower bounce.
        let seam=abs(fract(q.x*.4+.5)-.5);
        let turn=atan2(q.z,q.y);
        let cloth=abs(fract(turn*3.183099+.5)-.5);
        let cross=1.-plate(abs(seam-.064),.012,.009);
        let tick=plate(fract(turn*17.507),.609,.062);
        let shade=1.-plate(cloth,.021,.014);
        color*=.93+.125*plate(n.z,.1,.041)-(.23*cross*(.66+.53*tick)+.145*shade)*fine;
        color+=vec3f(.093,.042,.017)*(1.-band);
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

// Nine cedar boards sit behind a steel cap and the painted awning. Keep
// the fasteners in the board frame even where the wall changes height.
fn shutters(p:vec3f,c:vec3f,base:vec3f,pixel:f32,dist:f32)->vec3f{
    let falloff=1.-smoothstep(2.,7.,dist);
    let edge=max(.0007,.68*pixel);
    let board=fract(p.x/.486+.5)-.5;
    let plank=abs(board)*.486;
    let fastener=vec2f(plank-.167,p.z-2.813);
    var rgb=base;
    if c.r>.51 && c.r<.81 && c.g<.53 {
        let reveal=inkCoverage(.224-plank,edge);
        rgb*=1.-.28*reveal-.36*smoothstep(2.81,2.874,p.z);
        let head=fastener*vec2f(sign(board),1.);
        let lip=inkCoverage(length(head-vec2f(-.001,.002))-.009,edge);
        let nick=inkCoverage(abs(head.y+.39*head.x)-.0015,edge);
        let shine=inkCoverage(length(head-vec2f(-.004,.005))-.003,edge);
        rgb=mix(rgb,vec3f(.061,.08,.114),inkCoverage(length(head)-.012,edge));
        rgb+=vec3f(.33,.287,.244)*lip*(1.-.92*nick+.97*shine);
    }else if p.z>2.864 {
        let line=abs(p.z-2.908);
        rgb*=1.-.36*inkCoverage(line-.003,edge);
        rgb+=vec3f(.097,.081,.065)*inkCoverage(abs(p.z-2.903)-.0016,edge);
    }
    return mix(base,rgb,falloff);
}

// See render/signs.rs. Clamp each footprint inside its cell, including
// the smallest reduction. No neighbouring sign can leak through the rim.
fn signMask(index:u32,uv:vec2f,level:u32)->f32 {
    let atlasSize=vec2f(768.,336.);
    if level==0u {
        let cell=vec2f(f32(index%2u),f32((index%14u)/2u));
        let size=vec2f(384.,48.);
        let pixel=cell*size+clamp(uv*size,vec2f(.5),size-.5);
        let taps=textureSampleLevel(letters,linear_sampler,pixel/atlasSize,0.);
        return select(taps.r,taps.g,index>=14u);
    }
    let cell=vec2f(f32(index%4u),f32(index/4u))*vec2f(192.,48.);
    let offset=array<vec2f,3>(vec2f(0.),vec2f(0.,24.),vec2f(96.,24.))[level-1u];
    let size=vec2f(384.,48.)/f32(1u<<level);
    let pixel=cell+offset+clamp(uv*size,vec2f(.5),size-.5);
    return textureSampleLevel(letters,linear_sampler,pixel/atlasSize,0.).b;
}

fn signPaint(o:Painted,base:vec3f,n:vec3f,band:f32,dist:f32)->vec3f {
    if o.info.x== -4. {return o.color*1.28;}
    let metal=metalwork(o,base,n,band,dist);
    if o.info.x!= -2. {return metal;}
    let index=u32(o.params.x);
    let p=o.local;
    let uv=vec2f(.5+((p.x-.662)-.085*p.z)/5.22,.5-p.z/.888);
    // Estimate the letter's projected size on the plate. Blend adjacent
    // reductions to keep diagonal strokes stable during a swing.
    let view=abs(dot(n,normalize(o.world-eye())));
    let footprint=139.*dist/(game.lens.z*exact_globals.viewport.y*max(.31,view));
    let lod=clamp(log2(max(1.,footprint)),0.,3.);
    let lo=min(2u,u32(lod));
    let ink=mix(signMask(index,uv,lo),signMask(index,uv,lo+1u),lod-f32(lo));
    let falloff=1.-smoothstep(9.,21.,footprint);
    let lettersPaint=mix(vec3f(1.,.917,.708),vec3f(.758,1.078,1.14),select(0.,1.,o.info.y==155.));
    let light=1.-smoothstep(.06,.72,abs(p.x-.662)-p.z*.75);
    let tint=metal*.74+vec3f(.082,.049,.024)*light;
    return mix(tint,lettersPaint*(1.06+.112*band),ink*falloff);
}

// Darker damp courses at the foot of the masonry. Fold the ink on
// fabric and retain the stronger highlights on the brass and enamel.
fn headgate(o:Painted,base:vec3f,n:vec3f,band:f32,dist:f32)->vec3f {
    let model=o.info.y;
    let id=o.info.x;
    let p=o.local;
    if id== -5. {
        let rim=1.-abs(dot(n,normalize(o.world-eye())));
        return o.color*(.97+.18*cos(game.clock.x*2.19+p.z*1.627))+.33*rim;
    }
    let raw=metalwork(o,base,n,band,dist);
    let near=1.-smoothstep(22.,87.,dist);
    let uv=select(vec2f(p.x+.52*p.y,p.z),p.xy,abs(n.z)>.684);
    if id== -2. {
        let fold=plate(sin(p.z*6.21+p.x*8.77),.27,.08);
        return raw*(.932+.112*fold+.662*near*paperAt(uv*.68).b);
    }
    let stone=(model==141. && o.color.r>.51 && o.color.b>.33 && o.color.g>o.color.b) ||
        (model==142. && p.z<6.12 && o.color.r>.49) || (model==144. && o.color.r<.454);
    if stone {
        let grain=inkWash(uv*3.32);
        let tool=finishAt(uv*vec2f(.33,.49));
        let crack=plate(grain+.236*tool.b,.86,.061);
        let edge=1.-smoothstep(.47,1.75,p.z+.45*grain);
        return base*(1.06+near*(.871*tool.b+.153*grain-.204*crack))*(1.-edge*.321);
    }
    return raw;
}

// Limestone, slate, firebrick and basalt paving surrounds a burnished
// bronze badge. Scour marks run along the stream towards the edge.
fn sluicePaint(o:Painted,base:vec3f,n:vec3f,band:f32,dist:f32)->vec3f {
    let q=o.local;
    let model=o.info.y;
    let raw=metalwork(o,base,n,band,dist);
    let fine=1.-smoothstep(14.,51.,dist);
    if model==147. && o.color.r>.59 && o.color.b>.44 {
        let stone=array<vec3f,4>(vec3f(1.,1.01,.97),vec3f(.759,.93,1.18),
            vec3f(.974,.645,.583),vec3f(.491,.49,.72))[u32(o.params.x)%4u];
        let p=o.world.xy;
        let grain=inkWash(p*vec2f(4.63,2.74));
        let scuff=finishAt(p*vec2f(.53,.43)).b;
        let water=plate(inkWash(p*vec2f(2.64,.41))-.071*(q.y+4.),.468,.05);
        let etched=plate(grain+.41*scuff,.83,.052);
        let shade=mix(vec3f(1.),vec3f(.59,.74,.841),water);
        return raw*stone*shade*(1.+fine*(1.31*scuff+.19*(grain-.5)-.198*etched));
    }
    if model>=148. {
        let glint=plate(cos(3.96*q.y-1.62*q.x+game.clock.x*1.88),.964,.019);
        return raw+o.color*(.171+.181*glint*fine);
    }
    return raw*(1.+fine*.41*paperAt(o.world.xy*vec2f(.92,.267)).a);
}

// Wrap the two rolled jackets in circumferential courses. The same local
// angle carries the seams, scale trails, strap bolts and crown warning tape.
fn pressurePlant(o:Painted,base:vec3f,n:vec3f,band:f32,d:f32)->vec3f {
    let q=o.local;
    let tank=o.info.y==87.;
    let part=o.info.x;
    let angle=atan2(q.y,q.x+.00001)*.15915494;
    let fine=1.-smoothstep(15.,48.,d);
    let turn=angle*12.;
    let pulse=.5+.5*sin(game.clock.x*1.91+o.world.y*.017);
    if part== -3. {
        if tank {
            let waterline=5.947+.29*pulse+.047*sin(q.x*18.+game.clock.x*3.17);
            let wet=1.-plate(q.z,waterline,.019);
            let mark=1.-plate(abs(fract(q.z*4.)-.5),.078,.027);
            let glint=plate(dot(n,normalize(eye()-o.world)),.891,.016);
            let fill=mix(vec3f(.184,.313,.401),vec3f(.068,.814,.953),wet);
            return fill*(.719+.281*band-.46*fine*mark)+vec3f(.53,.791,.809)*(.61*glint+1.-plate(abs(q.z-waterline),.06,.014));
        }
        let row=q.z*6.02;
        let hole=fract(vec2f(angle*52.+.5*floor(row),row))-.5;
        let lattice=plate(length(hole),.33,.038);
        let flame=plate(inkWash(vec2f(angle*8.,q.z-game.clock.x*1.79)),.53,.071);
        let glow=mix(vec3f(1.32,.424,.068),vec3f(1.49,.993,.396),pulse*.46+flame*.38);
        return mix(glow,vec3f(.21,.123,.157),mix(.36,lattice,fine));
    }
    var body=metalwork(o,base,n,band,d);
    if part== -1. {return body;}
    let vertical=vec2f(angle*8.,q.z*.092);
    let stain=inkWash(vertical*vec2f(3.,1.31));
    let scratch=paperAt(vertical);
    if part== -2. {
        let height=select((q.z-3.87)/2.73,(q.z-2.797)/1.352,tank);
        let panel=abs(fract(vec2f(angle*6.,height)+.5)-.5);
        let line=1.-plate(min(panel.x,panel.y),.007,.004);
        let bolt=length(vec2f((panel.x-.039)*1.72,(fract(q.z*3.21)-.5)*.333));
        if tank {
            // Deposit below the retaining bands. Short white runs widen
            // into a shallow tide mark and leave rust on the lowest course.
            let fall=1.-fract(height+.007);
            let run=plate(stain+scratch.g*.168,.641+.517*fall,.043);
            let salt=plate(stain+.22*scratch.r,.289+3.46*fall,.076);
            body=mix(body,vec3f(.709,.81,.775)*(.69+.31*band),.69*max(run,salt)*fine);
        }else if q.z>14.84 {
            let stripe=plate(abs(q.z-17.03)+.109*scratch.g,.762,.034);
            body=mix(vec3f(.827,.253,.165),vec3f(.992,.898,.737),stripe)*(.61+.39*band);
        }
        let verdigris=plate(stain+scratch.b*.44,.763,.032);
        body=mix(body,vec3f(.192,.421,.405),.513*verdigris*fine);
        body*=1.+(.54*scratch.g-.67*line-.69*(1.-plate(bolt,.039,.009))+.952*(1.-plate(bolt,.019,.006)))*fine;
    }else if part== -4. {
        let h=select(3.88,2.797,tank);
        let z=select(min(min(abs(q.z-h),abs(q.z-14.822)),min(abs(q.z-19.2),abs(q.z-21.023))),abs(fract((q.z-h)/1.352+.5)-.5)*1.352,tank);
        let rivet=length(vec2f((fract(turn*2.)-.5)*.488,z));
        body*=1.35+fine*(1.56*(1.-plate(rivet,.046,.013))-.713*(1.-plate(rivet,.076,.011)));
    }else if tank {
        let seam=1.-plate(abs(fract(angle*16.+.5)-.5),.017,.008);
        let ring=1.-plate(abs(length(q.xy)-.69),.031,.013);
        body*=1.23+fine*(scratch.a*.63-.58*select(seam,ring,n.z>.93));
    }else if n.z>.83 {
        let bars=abs(fract(q.xy*vec2f(2.71,5.01))-.5);
        let grate=plate(max(bars.x,bars.y),.398,.034);
        let heat=mix(vec3f(.212,.115,.156),vec3f(.707,.246,.087),pulse);
        let iron=vec3f(.484,.394,.376)*(.94+scratch.g);
        body=mix(body,mix(heat,iron,grate),1.-plate(length(q.xy),1.312,.026));
    }else{
        let stripe=plate(fract(turn*2.-q.z*.58),.471,.033);
        body=mix(vec3f(.112,.078,.146),vec3f(1.,.701,.217),stripe)*(.51+.49*band);
    }
    return body*(.947+.136*stain);
}

// The relay windows cant outwards. Their painted instrument bench slides
// behind the mullions while the glass reflects cliffs outside the view.
fn lookout(o:Painted,base:vec3f,n:vec3f,band:f32,d:f32)->vec3f {
    let q=o.local;
    if o.info.x== -3. {
        let pulse=plate(sin(game.clock.x*4.12-q.z*1.31),.413,.16);
        return o.color*(.576+.937*pulse)+vec3f(.196,.149,.101)*pulse;
    }
    let horizontal=n.z>.92;
    let uv=select(vec2f(q.x+q.y,q.z),q.xy,horizontal);
    let wear=finishAt(uv*vec2f(.201,.357));
    let brush=paperAt(uv*.28);
    let fine=1.-smoothstep(14.,53.,d);
    if o.info.x== -2. {
        let view=normalize(eye()-o.world);
        let ray=reflect(-view,n);
        let dusk=smoothstep(392.,702.,o.world.y);
        let sky=mix(vec3f(.391,.748,.967),vec3f(.991,.553,.372),dusk);
        var image=sky*(.427+.573*plate(ray.z,.08,.052));
        if d<56. && ray.z>-.176 {
            image=mix(image,reservoirRay(o.world+n*.16,ray,sky),fine);
        }
        let slant=dot(view,vec3f(-n.y,n.x,0.));
        let bench=uv-vec2f(slant,view.z)*.51-vec2f(0.,select(0.,19.23,o.info.y==27.));
        let cell=abs(fract(bench*vec2f(1.,1.71))-.5);
        let screen=(1.-plate(max(cell.x,cell.y),.347,.028))*(1.-plate(bench.y,2.01,.031));
        let desk=mix(vec3f(.044,.106,.142),vec3f(.085,.291,.337),screen*fine);
        let fresnel=1.-abs(dot(view,n));
        let flash=plate(cos(uv.x*2.63-uv.y*1.72+slant*1.65),.856,.028);
        let reflection=mix(desk,image,.343+.331*fresnel+select(.0,.168,horizontal));
        return reflection*(.879+.16*band+.428*wear.g*fine)+vec3f(.128,.194,.186)*flash;
    }
    var paint=metalwork(o,base,n,band,d);
    if horizontal && abs(q.z-3.125)<.002 {
        let seams=abs(fract(uv*vec2f(.502,.642)+.029*wear.g)-.5);
        let line=plate(max(seams.x,seams.y),.482,.009);
        let rivet=length(seams-.438);
        paint*=1.46+fine*(.61*wear.g-.81*line+.79*(1.-plate(rivet,.028,.013)));
    }
    let rust=plate(inkWash(uv*vec2f(4.42,.63))+.32*brush.g-.229*uv.y,.703,.042);
    return mix(paint,vec3f(.361,.228,.202),rust*fine*.537);
}

// Both the station and crane windows catch the same sky and cliff faces.
// The grit is in local metres so paint chips follow the suspended block.
fn derrick(o:Painted,base:vec3f,n:vec3f,band:f32,d:f32)->vec3f {
    if o.info.x== -2. {return lookout(o,base,n,band,d);}
    let q=o.local;
    let uv=select(vec2f(q.x+q.y,q.z),q.xy,abs(n.z)>.82);
    let fine=1.-smoothstep(24.,81.,d);
    let brush=paperAt(uv*.38);
    let dent=finishAt(uv*vec2f(.513,.356));
    let yellow=o.color.r>.71 && o.color.g>o.color.b*1.46;
    let scar=inkWash(uv*vec2f(6.42,2.81)+.16*brush.b);
    let pits=plate(scar+.724*dent.g+.51*brush.g,.789,.038);
    let sun=vec3f(-.545,-.384,.741);
    let flash=plate(dot(n,normalize(sun+normalize(eye()-o.world))),.949,.016);
    var surface=base;
    if yellow {
        let trim=mix(vec3f(.097,.086,.138),vec3f(.243,.203,.268),band);
        if o.info.x== -4. && q.z<12.879 && q.z>12.35 {
            let stripe=plate(fract((q.x-q.z)*2.62+.16*brush.b),.494,.043);
            surface=mix(surface,trim,stripe);
        }
        if q.z>20.066 && q.z<20.328 && q.x>-.24 && q.x<2.354 {
            let ribbon=plate(q.z,20.135,.011);
            surface=mix(vec3f(.99,.895,.611),vec3f(.711,.131,.049),ribbon)*(.559+.504*band);
        }
        let edges=plate(brush.g+.41*dent.b,.161,.018);
        surface=mix(surface,vec3f(.33,.191,.156),fine*pits*.867);
        surface+=vec3f(.189,.139,.079)*edges*fine;
    }else if q.x< -4.621 && q.z>19.149 && q.z<22.09 && o.color.b>.423 {
        // Dark runoff under the steel keepers on each concrete slab.
        let run=plate(inkWash(uv*vec2f(4.813,.54))+.21*(q.z-21.)+.175*brush.r,.618,.047);
        let plug=length(vec2f(abs(fract((q.x+7.322)/.662)-.5),abs(q.z-21.682)));
        let hole=1.-plate(plug,.091,.013);
        surface*=1.-.257*run-fine*.654*hole;
    }else if q.x< -2.9 && q.x> -4.06 && abs(q.y)<.542 && q.z>22.54 {
        let strand=abs(fract(q.y*20.8)-.5);
        surface*=1.309-fine*.784*plate(strand,.328,.06);
    }
    return surface*(.951+fine*(.72*dent.g+.97*brush.b+.59*brush.r))+
        vec3f(.189,.163,.109)*flash;
}

// Print each depot's district initial and two-digit delivery number in
// the same face as the HUD. Wear and slats continue through the stencil.
fn freightPaint(o:Painted,base:vec3f,n:vec3f,band:f32,dist:f32)->vec3f {
    let q=o.local;
    let id=o.info.x;
    let dock=o.info.y==132.;
    var rgb=metalwork(o,base,n,band,dist);
    if id== -5. {return vec3f(1.26,1.13,.725);}
    let wear=finishAt(q.xz*vec2f(.237,.187));
    let near=1.-smoothstep(19.,64.,dist);
    if id== -3. {
        let stripe=fract((q.x+q.z*.81)*select(3.14,2.67,dock));
        rgb=mix(rgb,vec3f(.104,.102,.148),plate(stripe+.11*wear.g,.489,.035));
    }else if id== -2. {
        let tag=u32(o.params.x);
        let center=select(vec2f(-.044,2.12),vec2f(0.,1.873),dock);
        let p=(q.xz-center)/select(vec2f(.337,.538),vec2f(.968,1.543),dock);
        let region=tag/100u;
        let hue=array<vec3f,4>(vec3f(.27,1.,.82),vec3f(.5,.849,1.),vec3f(1.,.671,.18),vec3f(1.,.497,.787))[region];
        if abs(p.x)<1.5 && abs(p.y)<.5 {
            let col=u32(p.x+1.5);
            let letter=array<u32,4>(79u,67u,82u,84u)[region];
            let value=array<u32,3>(letter,48u+(tag/10u)%10u,48u+tag%10u)[col]-32u;
            let cell=vec2f(f32(value%16u),f32(value/16u));
            let width=select(22.,14.,value==17u);
            let at=vec2f(4.+width*.5+fract(p.x+.5)*27.-13.5,24.5-38.*p.y);
            let mask=glyphDistance(cell,at);
            let view=max(.31,abs(dot(n,normalize(o.world-eye()))));
            let span=select(.337,.968,dock);
            let edge=clamp(32.*dist/(span*game.lens.z*exact_globals.viewport.y*view),.2,3.8);
            let rub=paperAt(q.xz*1.22);
            let chips=plate(rub.g+wear.g*.31,.116,.036)*near;
            let paint=select(vec3f(.988,.904,.708),hue,col==0u)*(.837+.276*band);
            rgb=mix(rgb,paint,smoothstep(-edge,edge,mask)*(.96-.78*chips));
        }
        let rule=abs(p-vec2f(-1.,-.537));
        rgb=mix(rgb,hue,(1.-plate(max(rule.x*.103,rule.y),.036,.009))*(.891+.29*wear.g)*near);
        if dock {
            let lip=fract(q.z*4.71+.019*wear.g);
            rgb*=1.+near*(.19*plate(lip,.904,.019)-.39*(1.-plate(lip,.119,.025)));
            rgb*=.59+.41*smoothstep(.03,.47,2.24-abs(q.x));
        }
    }
    return rgb*(1.+near*(.473*wear.g+.277*wear.b));
}

// Rooftops can fill the entire view during a mantle. Taper the thinnest
// lines as they turn edge-on, keeping the large emblems readable in flight.
fn terrace(o:Painted,city:u32,d:f32,band:f32)->vec3f {
    let p=o.local.xy;
    let surface=o.info.x;
    let seed=o.params.x;
    let angle=abs(eye().z-o.world.z)/max(d,.01);
    let range=d/max(.217,angle);
    let fine=1.-smoothstep(9.,36.,range);
    let near=1.-smoothstep(17.,83.,range);
    let dust=paperAt(p*.327+seed);
    let wash=finishAt(p*vec2f(.237,.31)+seed);
    let shade=mix(vec3f(.442,.393,.514),vec3f(1.132,1.06,.964),band);
    let chip=plate(dust.g+.37*wash.g,.126,.027);
    let scuff=.77*dust.b+.326*dust.r+.59*wash.g-.233*chip;
    if surface<= -9. {
        var paint=o.color*shade;
        if surface== -12. {
            if city==2u {
                let heat=inkWash(p*3.13+vec2f(0.,game.clock.x*2.87));
                return mix(vec3f(.958,.217,.062),vec3f(1.326,.792,.136),plate(heat,.53,.083));
            }
            return o.color*(1.14+.25*sin(2.79*game.clock.x+5.3*p.x+6.47*p.y+seed));
        }
        if surface== -13. {
            let grate=abs(fract(vec2f(p.x+p.y,p.x-p.y)*7.82)-.5);
            paint+=vec3f(.247,.203,.164)*plate(max(grate.x,grate.y),.352,.085)*fine;
        }
        if surface== -14. {
            let thread=sin(66.*p.x+1.6*sin(48.*p.y));
            let dye=plate(abs(fract(2.47*p.y+.13*p.x)-.5),.39,.041);
            paint*=1.+fine*(.132*thread-.261*dye+.22*wash.r);
        }
        if city==2u && o.color.r>.965 && o.color.g<.68 {
            let caution=plate(fract((p.x-p.y)*1.88+.08*wash.g),.51,.042);
            paint*=1.-.817*caution*near;
        }
        if city==3u && o.color.r>.89 {
            let beam=cos(p.x*2.12+p.y*1.3+game.clock.x*1.64);
            paint+=vec3f(.27,.213,.134)*plate(beam,.961,.018)*near;
        }
        return paint*(1.+fine*scuff);
    }
    // Mortared clay in Oasis, long cedar boards in Cloud-Reach, riveted
    // steel in Rust Ridge, violet slate beyond the last basalt crossing.
    let base=array<vec3f,4>(vec3f(.817,.501,.342),vec3f(.585,.421,.299),
        vec3f(.416,.457,.493),vec3f(.328,.236,.364))[city];
    let freq=array<vec2f,4>(vec2f(1.23,1.29),vec2f(.292,2.49),
        vec2f(.49,.49),vec2f(1.16,1.61))[city];
    let row=floor(p.y*freq.y);
    let shift=select(row*.5,0.,city==2u);
    let uv=p*freq+vec2f(shift,0.)+.063*wash.g+select(.016,0.,city==2u)*dust.g;
    let cell=hash(floor(uv)+seed);
    let gap=fract(uv);
    let edge=min(gap,1.-gap)/freq;
    let seam=min(edge.x,edge.y);
    let grout=1.-plate(seam,.013+.021*chip,.009);
    let lip=1.-plate(min(gap.x/freq.x,gap.y/freq.y),.033,.012);
    var tile=base*(.821+.232*cell+.138*seed);
    let patina=inkWash(p*vec2f(2.02,2.51));
    var mark=.739*wash.b+.243*(patina-.5);
    if city==1u {
        mark=1.86*finishAt(p*vec2f(.17,.93)+cell).r;
    }
    if city==2u || city==1u {
        let bolt=length(edge-vec2f(.077,.082));
        mark+=.29*(1.-plate(bolt,.054,.012))-.76*(1.-plate(bolt,.039,.011));
    }
    tile*=1.+near*(.189*lip-.62*grout)+fine*(scuff+mark);
    return tile*shade;
}

// Local coordinates keep masonry courses horizontal even where a house
// sits across a steep hill. The large fields change colour house by house.
fn facade(o:Painted,n:vec3f,band:f32,d:f32)->vec3f {
    let kind=o.info.y;
    let q=o.local;
    let surface=o.info.x;
    let city=floor((kind-102.)*.25);
    let roof=array<f32,4>(9.,12.,21.,4.5)[(u32(kind)-102u)%4u];
    if surface<= -9. || (n.z>.96 && abs(q.z-roof)<.012) {
        return terrace(o,u32(city),d,band);
    }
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

// The viaduct and three natural rock crossings share an open walking
// strip. Use its local edge to turn the grass into a well-worn centre.
fn bridgePaint(o:Painted,n:vec3f,band:f32,d:f32)->vec3f {
    let c=o.color;
    let model=o.info.y;
    let p=o.world;
    let crown=abs(o.local.y)<.1151 && n.z>.53;
    let uv=select(vec2f(select(p.x,p.y,abs(n.x)>abs(n.y)),p.z),p.xy,crown);
    let near=1.-smoothstep(32.,105.,d);
    let mottle=inkWash(uv*.47);
    let nib=paperAt(uv*.176+vec2f(.033,.045)*mottle);
    let shade=mix(vec3f(.382,.375,.594),vec3f(1.18,1.09,.918),band);
    if model==120. {
        if c.g>.98 && c.b>.96 {return c;}
        if crown {
            let u=o.local.x*32.;
            let t=abs(o.local.y);
            let seams=abs(fract(u)-.5);
            let grating=plate(seams,.426,.035);
            let side=plate(t,.087,.0012);
            let arrows=plate(abs(fract(u*.25+.94*t)-.5),.342,.021)*plate(t,.073,.0018);
            let paint=mix(vec3f(.296,.378,.426),c,side);
            let step=vec2f(u*3.5,o.local.y*80.);
            let grid=abs(fract(vec2f(step.x+step.y,step.y-step.x))-.5);
            let diamond=plate(min(grid.x,grid.y),.328,.055);
            let bolts=1.-plate(length(vec2f(.5-fract(u+.14),(t-.074)*17.4)),.116,.032);
            let arrow=plate(abs(fract(2.*u-6.*t)-.5),.278,.027)*side;
            let patina=mix(paint,vec3f(.977,.624,.185),max(arrow,arrows)*plate(mottle,.369,.084));
            let wet=plate(mottle+.35*nib.r,.542,.021);
            let sheen=plate(dot(n,normalize(normalize(eye()-p)+vec3f(-.6,-.41,.74))),.82,.017);
            let tread=.123*diamond*(1.-smoothstep(7.,26.,d));
            return patina*shade*(.974+tread+1.31*nib.g+(.138*bolts-.347*grating)*near)+.129*wet*sheen;
        }
        let f=finishAt(uv*vec2f(.095,.274));
        let glint=plate(dot(n,normalize(normalize(eye()-p)+vec3f(-.6,-.41,.74))),.926,.021);
        let enamel=c*(1.+near*(f.g*.51+nib.r*.81));
        return enamel*shade+vec3f(.211,.156,.073)*glint;
    }
    if o.info.x== -3. {
        return c*(.636+.43*plate(abs(dot(n,vec3f(-.54,-.43,.717))),.36,.079));
    }
    if model==121. && c.b>c.r {
        let light=1.-plate(abs(dot(n,normalize(eye()-p))),.217,.046);
        return c*shade+light*vec3f(.154,.153,.296)+plate(c.b,.942,.03)*vec3f(.176,.34,.21);
    }
    let t=district(p.xy);
    let belt=mix(mix(vec3f(1.,1.,1.),vec3f(1.,.796,.663),t.x),vec3f(.614,.571,.991),t.y);
    let bed=finishAt(uv*vec2f(.128,.17)+.026*mottle);
    let crack=plate(nib.r+bed.r*.74,.085,.028);
    let deposits=inkWash(uv*vec2f(.47,.077));
    var hue=c*belt;
    let sand=vec3f(.164,.248,.093)+vec3f(.361,.417,.146)*(.24+.76*mottle);
    if crown {
        let path=plate(abs(o.local.y)+.131*(mottle-.52)+.099*nib.r+.11*nib.g,.054,.006);
        let turf=mix(sand,vec3f(.317,.229,.514),t.y);
        let grit=inkWash(uv*2.67);
        let trail=plate(abs(o.local.y-.064*(mottle-.5)),.036,.006);
        let rim=plate(abs(fract(p.z*.38+.211*mottle)-.5),.464,.016);
        hue=mix(hue*(.811+.131*trail+.126*grit),turf,path);
        hue*=1.+near*(.62*nib.b+.91*nib.a-.19*rim-.13*plate(grit,.766,.04));
    }else if model!=121. {
        let damp=plate(deposits,.66,.032);
        let moss=plate(c.r,.912,.008)*plate(mottle+.42*deposits,.608,.064);
        hue=mix(hue*(1.-.16*damp),sand,.89*moss);
    }
    return hue*shade*(.927+.117*mottle+near*(.73*bed.r+.813*nib.r+.52*nib.g-.089*crack));
}

// Local distances match the four nozzles in art/bazaar.py. Separate
// highlights chase the falling streams, then travel out along the basins.
fn fountainWater(o:Painted,n:vec3f)->vec3f {
    let q=o.local;
    let tm=game.clock.x;
    if o.info.x== -3. {
        let glints=sin(17.*q.z+19.*tm+4.4*q.x)+.73*sin(35.*q.z+30.*tm-2.16*q.y);
        return mix(o.color*vec3f(.54,.93,1.03),vec3f(1.),plate(glints,.49,.13));
    }
    let hit=select(vec2f(.65,0.),vec2f(0.,.32),q.z>.81);
    let d=length(abs(q.xy)-hit);
    let roll=sin(48.*d-6.9*tm)+.31*sin(119.*d-13.9*tm+sin(26.*q.x));
    let foam=plate(roll, .71+min(.37,d*.67),.11);
    let angle=1.-abs(dot(n,normalize(eye()-o.world)));
    let dye=mix(vec3f(.016,.421,.487),o.color,.84-.48*d+.15*roll);
    return mix(dye,vec3f(.838,1.,1.),clamp(.61*foam+.23*angle+.61*(1.-smoothstep(.04,.126,d)),0.,1.));
}

// The RGB ink plates share a sheet with the relief on the reservoir floor.
// Each of the four district stencils occupies a 128px square with an unpainted gutter.
@group(1) @binding(17) var prints: texture_2d<f32>;

fn tinPrint(o:Painted,base:vec3f,weather:f32,chips:f32,band:f32,d:f32)->vec3f {
    let p=o.local.xy;
    let seed=fract(o.params.x);
    let radius=o.params.y;
    let near=1.-smoothstep(10.,41.,d);
    let phase=fract(p.x*3.26+seed);
    let ridge=abs(phase-.5);
    let seam=1.-plate(ridge,.092,.043);
    let shoulder=1.-plate(abs(phase-.631),.029,.022);
    let oxide=inkWash(p*vec2f(8.72,.67)+seed);
    let flake=plate(oxide*.48+.62*weather+chips,.776,.072);
    var rgb=base;
    if radius>0. && d<129. {
        let q=vec2f(p.x,o.params.z-p.y)/radius;
        if max(abs(q.x),abs(q.y))<.997 {
            let district=u32(o.params.x);
            let offset=vec2f(f32(district%2u),f32(district/2u));
            let mural=textureSampleLevel(prints,linear_sampler,offset*.5+(q+1.)*.25,0.).rgb;
            let alpha=plate(max(mural.r,max(mural.g,mural.b)),.128,.065);
            let coat=mural*mix(vec3f(.629,.574,.748),vec3f(1.13,1.097,.97),band);
            let dry=plate(oxide+.49*chips,.282,.052);
            let coverage=.91-.34*flake+.04*dry-.26*step(o.color.r,.42);
            rgb=mix(rgb,coat,coverage*alpha*(1.-smoothstep(78.,129.,d)));
        }
    }
    // Rust collects at the kick plate under the corrugation. A narrow
    // highlight catches the folded return opposite each recessed screw.
    let edge=1.-plate(abs(o.local.z-.166),.005,.002);
    let join=1.-plate(abs(fract(p.x*.64+seed)-.5),.012,.006);
    let kick=1.-plate(o.local.z,.163,.006);
    let key=length(vec2f((phase-.5)*.31,abs(fract(p.y*.61)-.5)*1.64));
    let bolt=1.-plate(key,.022,.008);
    let streak=plate(oxide-.38*chips,.724,.049);
    rgb*=1.+near*(.144*shoulder-.214*seam-.106*streak-.296*edge-.25*bolt);
    rgb=mix(rgb,vec3f(.643,.713,.684)*(.47+.61*band-.23*join+chips),kick*.68);
    return mix(rgb,vec3f(.487,.239,.101),near*flake*(.13+.3*seam+.22*kick));
}

fn relayPaint(o:Painted,base:vec3f,n:vec3f,band:f32,d:f32)->vec3f {
    let model=o.info.y;
    let id=o.info.x;
    let c=o.color;
    let p=o.local;
    let view=normalize(eye()-o.world);
    if model==161. {return c*(.761+.42*band);}
    if model==162. && id== -5. {
        let phase=game.clock.x*1.58+o.world.y*.11;
        let glow=.95+.035*sin(phase)+.024*sin(phase*2.29);
        return c*glow+vec3f(.324,.205,.075)*plate(abs(dot(n,view)),.27,.044);
    }
    if model==163. && id!= -1. {
        let cloth=paperAt(p.xz*vec2f(1.5,.728));
        let key=u32(o.params.x);
        let ink=array<vec3f,4>(vec3f(1.,.269,.098),vec3f(.184,.729,.914),
                 vec3f(.974,.557,.062),vec3f(.788,.216,.621))[key];
        let dye=select(c,ink,c.r>.69 && c.g<.51);
        let shade=plate(abs(dot(n,vec3f(-.63,-.437,.66))),.38,.055);
        return dye*(.819+.341*shade+.652*cloth.b+.41*cloth.a);
    }
    if model==160. && id< -1. {
        let soft=normalize(n+o.border*.86);
        let glint=dot(soft,normalize(view+vec3f(-.57,-.389,.737)));
        let rim=1.-plate(abs(dot(soft,view)),.32,.047);
        let glaze=.26*plate(glint,.842,.024)+.72*plate(glint,.964,.009);
        let close=1.-smoothstep(6.,23.,d);
        return c*(.69+.47*band)+close*vec3f(.962,1.,.842)*(glaze+.141*rim);
    }
    return metalwork(o,base,n,band,d);
}
