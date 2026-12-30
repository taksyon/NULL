#version 120
// The signs of the Glitch marker: thin lines in the colours of the jump, with a dark seam.
// Every line is printed three times, ice and pink a little beside the pale one in the middle,
// like a picture whose colours have come apart. Which parts are off their place is not decided
// here but in fault.rs: this file prints what it is given, always in the same way.
varying vec3 what;    // Which sign (marker.rs), 1 if the jump is too expensive, how strong.
varying vec4 how;     // Its measures.
varying vec4 at;      // Where in it, in metres from its middle.
uniform vec3 mode;    // x: 1 when no later step brightens the picture (LOW), yz: 1 / its size.
uniform vec3 hidden;  // x: 1 for what something stands in front of. It is drawn faintly.
                      // y: how far apart the colours are, in lines of a display with 900.
uniform sampler2D behind;  // the picture without the marker, not in LOW
// SHARED_INK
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
            // The X is as large as the corners allow: nobody has to see that it is red.
            float one=max(dot_.x,min(dot_.y,dot_.x*2.));
            arm=how.xy*.46;
            return max(c,max(line(q,-arm,arm,fine*1.2,one,grow),line(q,arm*vec2(-1.,1.),arm*vec2(1.,-1.),fine*1.2,one,grow)));
        }
        if(how.w>.5)return c;
        return max(c,max(box(q,vec2(arm.x,fine),dot_,grow),box(q,vec2(fine,arm.y),dot_,grow)));
    }
    if(what.x<1.5)return box(q,how.xy,dot_,grow);
    float one=max(dot_.x,dot_.y);
    return max(line(q,vec2(0.,how.y),vec2(-how.x,-how.y),fine,one,grow),
               line(q,vec2(0.,how.y),vec2(how.x,-how.y),fine,one,grow));
}
// A splinter: one edge straight, the other one slanted, so it ends in a point.
float shard(vec2 q,vec2 dot_,float grow){
    float t=clamp(q.y/how.y*.5+.5,0.,1.);
    vec2 side=vec2(q.x+how.x,mix(how.x,-how.x*.8,t)-q.x)/dot_.x+grow+.5;
    float end=(how.y-abs(q.y))/dot_.y+grow+.5;
    return clamp(min(min(side.x,side.y),end),0.,1.);
}
void main(){
    vec2 dot_=max(fwidth(at.xy),vec2(1.e-5));
    // One line of a display that has 900 of them. On a finer one everything keeps its size.
    float unit=max(1.,1./(mode.z*900.));
    float bright=around();
    // Bright enough to be found at a glance, and no brighter than the place needs.
    float level=clamp(.42+5.*bright,.58,1.);
    float strong=what.z*(1.-.55*hidden.x);
    float dark=mix(.62,.90,smoothstep(.03,.14,bright));
    vec3 rgb=vec3(0.);
    float ink,seam;
    if(what.x>3.5){
        ink=shard(at.xy,dot_,0.);
        seam=shard(at.xy,dot_,1.2*unit);
        // The straight edge catches the light.
        float edge=1.-smoothstep(.6,1.6,(at.x+how.x)/(dot_.x*unit));
        rgb=mix(glitchLight(how.z),vec3(.80,1.,.96),.4*edge)*level*ink;
    }else{
        thin=(.75+.35*smoothstep(.03,.12,bright))*unit;
        // To the right and up as the player sees it, however the sign lies.
        vec2 aside=(dFdx(at.xy)+dFdy(at.xy)*.7)*hidden.y*unit;
        ink=sign_(at.xy,dot_,0.);
        seam=sign_(at.xy,dot_,(1.5+hidden.y*.8)*unit);
        if(what.y>.5){
            // Too expensive. A light red, because to some eyes a deep one is nearly black.
            rgb=mix(vec3(.85,.018,.022),vec3(1.,.09,.07),ink)*max(level,.6)*sign_(at.xy,dot_,.6*unit);
        }else{
            float ice=sign_(at.xy+aside,dot_,0.),hot=sign_(at.xy-aside,dot_,0.);
            // Ice on the left and pink on the right as the player sees it, like the figure above
            // it. Both on every line would melt into white a few metres away, and the sign would
            // have no colour at all. The other colour is left as a thin edge, out of register.
            float right=step(0.,dot(at.xy,dFdx(at.xy)));
            // A line that is only one part of a sign knows on which side of it it is.
            if(what.x>.5&&what.x<1.5&&abs(how.w)>.5)right=step(0.,how.w);
            vec3 pale=mix(vec3(.24,1.,.87),vec3(1.,.055,.27)*1.25,right);
            rgb=mix(rgb,glitchLight(2.-2.*right),hot);
            rgb=mix(rgb,pale,ice);
            rgb=mix(rgb,pale,ink)*level;
            ink=max(ink,max(ice,hot));
        }
    }
    if(seam<.004)discard;
    if(mode.x>.5)rgb=pow(rgb,vec3(1./2.2));
    ink*=strong;seam*=strong;
    gl_FragColor=vec4(rgb*strong,max(ink*.95,seam*dark));
}
