#version 120
// The calm signs of the Glitch marker: thin lines with a dark seam. Nothing in here knows
// what time it is, so nothing can flicker.
varying vec3 what;    // Which sign (marker.rs), 1 if the jump is too expensive, how strong.
varying vec4 how;     // Its measures.
varying vec4 at;      // Where in it, in metres from its middle.
uniform vec3 mode;    // x: 1 when no later step brightens the picture (LOW), yz: 1 / its size.
uniform vec3 hidden;  // x: 1 for what something stands in front of. It is drawn faintly.
uniform sampler2D behind;  // the picture without the marker, not in LOW
// How bright it is around here. On white tiles the lines have to be brighter than on wet
// asphalt, and there they would be much too bright. Eight places on a small disc, or the
// pattern of the floor would show in them.
float around(){
    if(mode.x>.5)return .045;
    float sum=0.;
    for(int i=0;i<8;i++){
        float a=float(i)*2.4,r=.017*sqrt((float(i)+.5)/8.);
        vec2 p=gl_FragCoord.xy*mode.yz+vec2(cos(a)*mode.y/mode.z,sin(a))*r;
        sum+=min(dot(texture2D(behind,p).rgb,vec3(.3,.55,.15)),1.);
    }
    return sum*.125;
}
// How much of this dot an upright box covers, whose edges are `grow` dots further out.
// It is never thinner than a dot and a half, or it would break up into pieces far away,
// and a little thicker where the floor is bright.
float thin=.75;
float box(vec2 q,vec2 half_,vec2 dot_,float grow){
    vec2 c=clamp((max(half_,thin*dot_)+grow*dot_-abs(q))/dot_+.5,0.,1.);
    return c.x*c.y;
}
// The same for a line between two points.
float line(vec2 q,vec2 a,vec2 b,float half_,float dot_,float grow){
    vec2 to=b-a;
    float t=clamp(dot(q-a,to)/dot(to,to),0.,1.);
    float d=length(q-a-to*t);
    return clamp((max(half_,thin*dot_)+grow*dot_-d)/dot_+.5,0.,1.);
}
float sign_(vec2 q,vec2 dot_,float grow){
    float fine=how.z;
    if(what.x<.5||what.x>2.5){
        // Four corners: folding the floor twice makes them one.
        vec2 f=abs(q),tick=how.xy*.42;
        float c=max(box(f-vec2(how.x-tick.x*.5,how.y),vec2(tick.x*.5,fine),dot_,grow),
                    box(f-vec2(how.x,how.y-tick.y*.5),vec2(fine,tick.y*.5),dot_,grow));
        vec2 arm=how.xy*.17;
        if(what.x>2.5){
            float one=max(dot_.x,min(dot_.y,dot_.x*2.));
            return max(c,max(line(q,-arm*1.5,arm*1.5,fine,one,grow),line(q,arm*vec2(-1.5,1.5),arm*vec2(1.5,-1.5),fine,one,grow)));
        }
        if(how.w>.5)return c;
        return max(c,max(box(q,vec2(arm.x,fine),dot_,grow),box(q,vec2(fine,arm.y),dot_,grow)));
    }
    if(what.x<1.5)return box(q,how.xy,dot_,grow);
    float one=max(dot_.x,dot_.y);
    return max(line(q,vec2(0.,how.y),vec2(-how.x,-how.y),fine,one,grow),
               line(q,vec2(0.,how.y),vec2(how.x,-how.y),fine,one,grow));
}
void main(){
    vec2 dot_=max(fwidth(at.xy),vec2(1.e-5));
    float bright=around();
    thin=.75+.35*smoothstep(.03,.12,bright);
    float ink=sign_(at.xy,dot_,0.),seam=sign_(at.xy,dot_,1.6);
    if(seam<.004)discard;
    vec3 rgb=what.y>.5?vec3(.52,.022,.032)*clamp(.7+4.*bright,1.,1.8):vec3(.82,1.,1.11)*clamp(.12+5.5*bright,.30,1.);
    if(mode.x>.5)rgb=pow(rgb,vec3(1./2.2));
    float strong=what.z*(1.-.45*hidden.x);
    ink*=strong;seam*=strong;
    gl_FragColor=vec4(rgb*ink,max(ink*.95,seam*mix(.55,.88,smoothstep(.03,.14,bright))));
}
