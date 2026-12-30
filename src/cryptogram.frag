#version 120
// Prints the pieces of the player at the target of a Glitch (cryptogram.rs). The body
// comes from a photograph. Nothing here moves by itself: what changes from one interrupt
// to the next is which pieces there are and the numbers they bring along.
varying vec3 what;          // Kind of piece, a random number of its own, and which ink.
varying vec4 how;           // xy: how far away the shown part of the body is, light, opacity.
varying vec4 at;            // xy: metres to the right of the feet and above them. z: how far
                            // its lines are torn apart, w: how high one of them is. In signs
                            // z is the size of a dot, in the outline that of one of the display.
uniform sampler2D photo;    // the body on nothing, alpha says where it is
uniform sampler2D behind;   // the picture without the figure
uniform vec3 start,aside,upward;  // from metres on the plane to the photograph
uniform vec4 lens;          // xy: 1 / size of the picture, z: its height, w: 1 in LOW
#define WIDE .50            // half the width in which torn lines go round
float luck(vec2 q){
    vec3 t=fract(vec3(q.xyx)*.1031);
    t+=dot(t,t.yzx+33.33);
    return fract((t.x+t.y)*t.z);
}
vec4 body(vec2 q){
    vec3 h=start+aside*q.x+upward*q.y;
    vec4 c=texture2D(photo,h.xy/h.z);
    // In LOW it has the colours of the display already. Here it is light again.
    if(lens.w>.5)c.rgb*=c.rgb;
    return c;
}
float tone(vec3 c){return dot(c,vec3(.3,.55,.15));}
// One sign of an alphabet that does not exist, 5 dots wide and 7 high: a stem with three
// branches. Whatever one tries to read into it, the next one is different.
float sign_(vec2 d,float k){
    float stem=1.+floor(luck(vec2(k,3.))*2.999);
    float on=step(abs(d.x-stem),.5)*step(luck(vec2(k,5.))*2.-.6,d.y)*step(d.y,6.5-luck(vec2(k,8.))*2.);
    for(int i=0;i<3;i++){
        float f=float(i)*17.+k;
        float row=floor(luck(vec2(f,11.))*6.999),end=floor(luck(vec2(f,13.))*4.999);
        on=max(on,step(abs(d.y-row),.5)*step(min(stem,end)-.5,d.x)*step(d.x,max(stem,end)+.5));
    }
    return on;
}
void main(){
    float kind=floor(what.x+.5),seed=what.y;
    vec2 q=at.xy+how.xy;
    float grain=max(1.,floor(at.z+.5));
    vec3 steel=what.z>1.5?vec3(.44,.30,.72):what.z>.5?vec3(.66,.055,.095):vec3(.78,.93,1.);
    vec3 rgb;
    float veil=how.w;
    if(kind<.5){
        // The body. Torn, every line begins somewhere else and goes round at the end.
        if(at.z>0.){
            float row=floor(at.y/at.w+seed*7.);
            float few=floor(row*.27+luck(vec2(floor(row/7.),seed)));
            float by=(luck(vec2(few,seed*13.))-.5)*2.*at.z+(luck(vec2(row,seed*5.))-.5)*.16*at.z;
            q.x=mod(q.x+by+WIDE,2.*WIDE)-WIDE;
        }
        vec4 c=body(q);
        if(c.a<.5)discard;
        if(what.z>2.5)rgb=c.rgb;
        else{
            // Hard, like a photograph copied too often: black stays black. And from the upper
            // left a little light out of nowhere, or black cloth in a black street would
            // stay unseen. It is broken into short lines, or it would look cut out of paper.
            float e=max(.006,1.1*length(dFdx(at.xy)));
            float rim=1.-min(body(q+vec2(-e,e*.8)).a,body(q+vec2(-e*2.,e*1.6)).a*.5+.5);
            float bit=floor(at.y/max(.011,2.*length(dFdy(at.xy))));
            if(at.w>0.)rim*=step(.42,luck(vec2(bit,seed*7.+3.)))*(.35+.65*luck(vec2(floor(bit/5.),seed+9.)));
            float l=tone(c.rgb);
            rgb=steel*min(6.5*l*l/(l+.030)+rim*.26,.95);
            // Where the body gives off no light, the air of the place shines through it a
            // little. Solid black would be a hole in the picture.
            veil*=mix(.66,1.,smoothstep(.0,.035,max(l,rim*.1)));
        }
        rgb*=how.z;
    }else if(kind<1.5){
        // Rows of signs. The body is only what they are written on.
        vec2 d=floor(gl_FragCoord.xy/grain),cell=floor(d/vec2(6.,9.)),in_=d-cell*vec2(6.,9.);
        vec2 off=(cell*vec2(6.,9.)+vec2(3.,4.5))*grain-gl_FragCoord.xy;
        vec4 c=body(q+dFdx(q)*off.x+dFdy(q)*off.y);
        // In groups of five, as secret messages have always been written.
        float group=mod(cell.x+floor(luck(vec2(cell.y,seed*23.))*6.),6.);
        if(c.a<.5||group<.5||luck(vec2(cell.y,seed*29.))>.88)discard;
        float on=in_.x<4.5&&in_.y<6.5?sign_(in_,luck(cell+seed*17.)*997.):0.;
        rgb=steel*on*min(.17+2.6*tone(c.rgb)+.30*step(.86,luck(cell+seed*5.)),.95)*how.z;
        veil=how.w;
    }else if(kind<2.5||kind>4.5){
        // Nothing but a fault: what stands behind the body is shown a little beside its
        // place, some of it in blocks as if there had not been enough data for it. In LOW
        // nobody knows what stands behind, so there it only gets darker.
        if(kind<2.5&&body(at.xy).a<.5)discard;
        if(lens.w>.5){rgb=vec3(0.);veil=.10*how.w;}
        else{
            vec2 p=gl_FragCoord.xy+how.xy*lens.z*.001;
            float block=floor(at.z*lens.z*.001+.5);
            if(block>1.5)p=(floor(p/block)+.5)*block;
            rgb=texture2D(behind,p*lens.xy).rgb*how.z;
            veil=how.w;
        }
    }else if(kind<3.5){
        // A bit of the outline, written in ones and noughts: a line where there is a one. A
        // solid line would look like a scratch or like rain, and even dashes like a sewing
        // pattern. Around the hood they follow its curve.
        if(body(at.xy).a<.5)discard;
        float way=at.y>how.x?how.x+atan(abs(at.x),at.y-how.x)*-.16:at.y;
        float part=floor(way/at.w)+(at.x<0.?71.:0.);
        if(luck(vec2(part,seed*11.))>.52)discard;
        // Only where it ends for good. The gaps between arms, legs and body tell nobody anything.
        vec2 away=at.y>how.x?normalize(vec2(at.x,at.y-how.x)+1e-4):vec2(sign(at.x),0.);
        if(max(body(at.xy+away*.06).a,max(body(at.xy+away*.12).a,body(at.xy+away*.20).a))>.5)discard;
        // Here and there it is a little thicker.
        if(body(at.xy+away*at.z*(1.+1.6*step(.78,luck(vec2(part,seed*5.+2.))))).a>.5)discard;
        float around=lens.w>.5?.02:tone(texture2D(behind,gl_FragCoord.xy*lens.xy).rgb);
        rgb=steel*(.085+2.*around)*how.z;
        veil=how.w;
    }else{
        // The carrier: what is left of a signal when nothing is in it.
        rgb=steel*how.z;
        veil=how.w;
    }
    // In LOW nothing darkens the picture any more, so it has to be done here.
    if(lens.w>.5)rgb=pow(rgb*(what.z>2.5?1.:.62),vec3(1./2.2));
    gl_FragColor=vec4(rgb*(kind>1.5&&kind<2.5||kind>4.5?veil:1.),veil);
}
