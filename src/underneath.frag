#version 120
// The soft shadow underneath a thing that stands on the floor, drawn by litter.rs. All of a
// picture go to the card at once, so everything about them comes with the corners.
varying vec4 at;    // xy: from the middle in metres, zw: width and depth of the thing
varying float high; // and its height
void main(){
    // Darkest under the middle, gone a hand's width outside the outline.
    vec2 d=abs(at.xy)-at.zw*.5;
    float edge=max(.03,min(.14,high*.35));
    float out_=length(max(d+edge*.35,0.))/edge;
    // What is as thin as paper hardly casts any.
    float a=.72*mix(.2,1.,smoothstep(.012,.07,high))*(1.-smoothstep(0.,1.,out_));
    if(a<.01)discard;
    gl_FragColor=vec4(0.,0.,0.,a);
}
