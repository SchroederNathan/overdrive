// The rig uses camera-space centimetres with a fixed focal length. Reproject
// the knuckle through the world lens before undoing roll, pitch and yaw.
fn grapple_cable(v:vec3f,t:Item)->vec3f {
    let hand=bone(9u,vec4f(.55,4.45,2.64,1.))+shift();
    let xz=rotate(hand.xz*(1.98/game.lens.z),-game.lens.y);
    let yz=rotate(vec2f(hand.y,xz.y),game.eye.w);
    let xy=rotate(vec2f(xz.x,yz.x),-game.eye.z);
    let start=eye()+.01*vec3f(xy,yz.y);
    // Compensate for perspective so the tip travels across the screen over
    // several frames even when the hook is attached to a faraway anchor.
    let originDepth=.01*hand.y;
    let endDepth=max(originDepth,camera(t.size.xyz).y);
    let progress=originDepth*t.at.z/mix(endDepth,originDepth,t.at.z);
    let span=(t.size.xyz-start)*progress;
    let f=normalize(span+vec3f(0.,0.,.0001));
    let axis=normalize(cross(f,select(vec3f(0.,0.,1.),vec3f(1.,0.,0.),abs(f.z)>.98)));
    let side=cross(f,axis);
    let u=mix(t.at.x,t.at.y,v.y+.5);
    let phase=28.*sqrt(u)-13.*game.clock.x;
    let width=min(.008+.0045*u*length(span),.082);
    let coil=t.params.z*sin(3.14159*sqrt(u))*1.28;
    return start+span*u+width*((axis*cos(phase)+side*sin(phase))*coil
         -(axis*v.x+side*v.z)*t.params.x);
}
