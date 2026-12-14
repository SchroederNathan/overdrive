// Shell limestone in the old bay gives way to copper-bearing strata and
// finally pale quartz at Titan Gate. Bed IDs come from the mesh, so the
// fossil seam turns the corners, dips and resurfaces with the actual fold.
@group(1) @binding(16) var fossil: texture_2d<f32>;

fn reefFace(o:Painted,n:vec3f,band:f32,d:f32,uv:vec2f,rock:f32,trace:vec4f,
            belt:vec2f,stone:vec3f,base:vec3f)->vec3f {
    let seed=fract(o.params.x);
    let bed=-o.info.x-1.;
    let value=o.color.r;
    let undercut=1.-plate(value,.689,.041);
    let cleft=1.-plate(value,.359,.044);
    let steep=1.-abs(n.z);
    let close=1.-smoothstep(11.,49.,d);
    let medium=1.-smoothstep(43.,137.,d);
    let wash=inkWash(uv*vec2f(1.074,.137)+vec2f(.095*rock,seed*4.));
    let runoff=plate(wash+.121*trace.r,.671,.093)*steep;
    let dust=mix(vec3f(.791,.762,.677),vec3f(.624,.47,.544),belt.x);
    let tone=mix(.819,1.118,smoothstep(.621,.99,value));
    let shade=vec3f(.069,.057,.083)*(1.-band);
    var rgb=stone*tone*mix(vec3f(1.),dust,runoff*.61)+shade;
    // Keep a narrow black incision at the back of the cut. Broken front
    // faces catch reflected chalk rather than a continuous band of black.
    let shadow=vec3f(.079,.063,.107)+base*(.084+.17*band);
    let broken=mix(vec3f(.574,.522,.612),vec3f(.913,.772,.739),rock);
    rgb=mix(rgb,rgb*broken+shadow*.235,undercut);
    rgb=mix(rgb,shadow,cleft*.917);
    let wet=1.-belt.x;
    let fossilLayer=1.+floor(1.337+1.866*seed);
    let mineral=select(0.,1.,bed==fossilLayer);
    let region=mix(vec3f(.947,.851,.678),vec3f(.937,.417,.192),belt.x);
    let strata=mix(region,vec3f(.767,.62,.877),belt.y);
    let crop=plate(wash*.74+rock*.52,.564,.136);
    let light=.512+.558*band;
    rgb=mix(rgb,strata*light,medium*mineral*steep*crop*.269*(1.-undercut));
    if close>0. {
        // One tile for shells, forked seams, shade hatching and lichen.
        // A metre has the same size on a low shelf and a tall cliff.
        // Tilt each seam with the deposit and expose it in clusters.
        // The slow variation spans several tiles so it breaks up long walls.
        let fold=inkWash(uv*vec2f(.274,.589)+vec2f(seed*12.,bed));
        // Shear in one direction at a time so the shell ribs retain
        // their area even where the rock grain changes abruptly.
        let slip=(seed-.5)*.132;
        let across=uv.x+uv.y*slip;
        let dip=.271*sin(across*.458+bed)-slip*across;
        let here=vec2f(across*.184,(uv.y+dip)*.368)+seed*3.07
            +vec2f(.019*wash,.033*rock+.083*fold);
        let relief=textureSampleLevel(fossil,wrap_sampler,here,0.)-.502;
        let window=close*mineral*steep*(1.-undercut);
        let split=window*mix(.103,1.,plate(fold+.37*crop,.582,.119));
        let seam=relief.g*split*belt.x;
        let ore=mix(vec3f(.973,.723,.304),vec3f(.588,.934,1.206),belt.y);
        rgb+=ore*(1.197*max(seam,0.)+.237*seam);
        rgb*=1.+min(seam,0.)*.98+relief.r*wet*split*1.47;
        rgb*=1.+relief.b*(undercut+.49*(1.-band))*close;
        let acid=plate(wash+relief.a*.661+trace.g*.45,.581,.048);
        let plant=plate(relief.a,.136,.044);
        let source=clamp(undercut+.412*runoff+.514*cleft,0.,1.);
        let lichen=mix(vec3f(.178,.259,.121),vec3f(.723,.781,.238),plant);
        let patina=mix(vec3f(.234,.392,.298),vec3f(.164,.583,.737),plant);
        rgb=mix(rgb,mix(patina,lichen,wet)*light,source*acid*close*.81);
    }
    return rgb;
}

fn reefCap(o:Painted,n:vec3f,band:f32,d:f32,uv:vec2f,rock:f32,stroke:vec4f,base:vec3f)->vec3f {
    let seed=fract(o.params.x);
    let zone=district(o.world.xy);
    let cool=1.-zone.x;
    let height=o.params.y;
    let down=(1.-o.local.z)*height;
    let near=1.-smoothstep(22.,75.,d);
    let growth=inkWash(uv*.579+seed);
    let drip=plate(inkWash(uv*vec2f(1.273,.195)+seed),.649,.056);
    // A shallow, broken turf edge follows the real height of each shelf.
    // Roots grow longest on faces where water has already cut a groove.
    let recess=(1.-plate(o.color.r,.663,.02))*step(48.,o.info.y);
    let depth=min(height*.224,.23+.963*growth+drip*(.58+1.187*seed)+recess*.49);
    let soil=depth*cool-down+.302*(rock-.59)+.45*stroke.a*near;
    let line=plate(soil,.0,.029);
    let moss=plate(soil,.082,.033);
    let tips=plate(soil,.291,.061);
    let leaf=textureSampleLevel(leaves,wrap_sampler,uv*vec2f(.433,.5)+seed,0.).g;
    let flora=mix(vec3f(.105,.226,.104),vec3f(.314,.493,.159),tips);
    let sun=plate(growth+.21*leaf+.14*stroke.b,.731,.053)*max(n.z,0.);
    let straw=vec3f(.178,.119,.034)*sun;
    let cover=(flora+straw)*(.537+.381*band+.19*rock+.46*(leaf-.471)*near);
    let shadow=mix(base,vec3f(.095,.116,.115),line*.764);
    let chalk=mix(shadow,cover,moss*.967);
    let crust=plate(rock+.449*growth+.11*stroke.b,.824,.095);
    let ore=mix(vec3f(.664,.291,.147),vec3f(.423,.343,.581),zone.y);
    let lip=1.-plate(down,.071+.246*growth,.029);
    let mineral=mix(base,ore*(.591+.504*band),(.28+.49*crust)*lip);
    return mix(mineral,chalk,cool);
}
