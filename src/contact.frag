#version 120
// The dark seam where something touches the floor: a bar with a soft rim. contact.rs
// says how large, how soft and how dark it is.
varying vec4 at;     // xy: from the middle in metres, along and across. z: half the length
varying vec3 shape;  // how far the rim reaches at both ends, and half the width
varying vec2 dark;   // how dark it is at both ends
void main(){
    float end=clamp(at.x/max(at.z,.001)*.5+.5,0.,1.);
    vec2 off=max(abs(at.xy)-vec2(at.z,shape.z),0.);
    float t=clamp(1.-length(off)/mix(shape.x,shape.y,end),0.,1.);
    // Darkest in the middle, then it runs out without an edge.
    float a=t*t*(1.6-.6*t)*mix(dark.x,dark.y,end);
    // A little noise, or bands would show in the dark.
    a+=(fract(52.9829*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))))-.5)*.012*step(.004,a);
    gl_FragColor=vec4(0.,0.,0.,a);
}
