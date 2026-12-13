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
