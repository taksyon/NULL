#version 120
// Prints the pieces of the player at the target of a Glitch (cryptogram.rs). The body
// comes from a photograph. Nothing here moves by itself: what changes from one interrupt
// to the next is which pieces there are and the numbers they bring along.
varying vec3 what;          // Kind of piece, a random number of its own, and which ink.
varying vec4 how;           // xy: how far away the shown part of the body is, light, opacity.
varying vec4 at;            // xy: metres to the right of the feet and above them. z: how far
                            // its lines are torn apart, w: how high one of them is. In signs
                            // z is the size of a dot. In a slice z runs from 0 at its lower cut
                            // to 1 at the upper one, and w is how thick a line is. In a splinter both say how
                            // far it is to one of its sides.
uniform sampler2D photo;    // the body on nothing, alpha says where it is
uniform sampler2D behind;   // the picture without the figure
uniform vec3 start,aside,upward;  // from metres on the plane to the photograph
uniform vec4 lens;          // xy: 1 / size of the picture, z: its height, w: 1 in LOW
// SHARED_INK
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
// How bright what stands behind is. Nobody knows that in LOW.
float around(){return lens.w>.5?.03:tone(texture2D(behind,gl_FragCoord.xy*lens.xy).rgb);}
// The body gives off so much light, printed hard, like a photograph copied too often: black
// stays black.
float copied(vec4 c){float l=tone(c.rgb);return c.a<.5?0.:6.5*l*l/(l+.030);}
void main(){
    float kind=floor(what.x+.5),seed=what.y;
    vec2 q=at.xy+how.xy;
    float grain=max(1.,floor(at.z+.5));
    float dye=floor(what.z+.5);
    vec3 pale=dye<.5?vec3(.62,1.,.93):glitchLight(dye-1.);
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
        if(dye>3.5){
            vec4 c=body(q);
            if(c.a<.5)discard;
            rgb=c.rgb*how.z;
        }else{
            // Three prints that do not lie on top of each other. How far they are apart
            // depends on the piece.
            vec2 e=vec2(max(.010+.018*luck(vec2(seed,q.y<0.?2.:floor(how.x*50.))),1.6*length(dFdx(at.xy))),0.);
            vec4 a=body(q+e),b=body(q),c=body(q-e);
            if(max(a.a,max(b.a,c.a))<.5)discard;
            rgb=dye<.5?glitchLight(0.)*copied(a)*.55+glitchLight(1.)*copied(b)*.40+glitchLight(2.)*copied(c)*.75:pale*copied(b);
            // Where only one of them has something, it glows: black cloth in a black street
            // would stay unseen. In short lines, or it would look cut out of paper.
            float bit=floor(at.y/max(.011,2.*length(dFdy(at.xy))));
            float hard=at.w>0.?step(.30,luck(vec2(bit,seed*7.+3.))):0.;
            float ice=step(.5,a.a)*step(b.a,.5),hot=step(.5,c.a)*step(b.a,.5);
            rgb+=(glitchLight(0.)*ice+glitchLight(2.)*hot)*hard*.55;
            rgb=min(rgb,vec3(.95));
            float l=max(tone(b.rgb)*step(.5,b.a),max(ice,hot)*hard);
            // Where the body gives off no light, the air of the place shines through it a
            // little. Solid black would be a hole in the picture.
            veil*=mix(.66,1.,smoothstep(.0,.035,l));
            rgb*=how.z;
        }
    }else if(kind<1.5){
        // Rows of signs. The body is only what they are written on.
        vec2 d=floor(gl_FragCoord.xy/grain),cell=floor(d/vec2(6.,9.)),in_=d-cell*vec2(6.,9.);
        vec2 off=(cell*vec2(6.,9.)+vec2(3.,4.5))*grain-gl_FragCoord.xy;
        vec4 c=body(q+dFdx(q)*off.x+dFdy(q)*off.y);
        // In groups of five, as secret messages have always been written.
        float group=mod(cell.x+floor(luck(vec2(cell.y,seed*23.))*6.),6.);
        if(c.a<.5||group<.5||luck(vec2(cell.y,seed*29.))>.88)discard;
        float on=in_.x<4.5&&in_.y<6.5?sign_(in_,luck(cell+seed*17.)*997.):0.;
        rgb=mix(pale,glitchLight(luck(cell+seed*31.)<.5?2.:1.),step(.80,luck(cell+seed*3.)))*on*min(.17+2.6*tone(c.rgb)+.30*step(.86,luck(cell+seed*5.)),.95)*how.z;
        veil=how.w;
    }else if(kind<2.5||kind>4.5&&kind<5.5){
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
        // A slice: ice where the body ends on the left, pink where it ends on the right, and a
        // hard line where it was cut, if it has slipped far. These lines are as thick on every
        // display and at every distance. Inside there is a trace of the body.
        vec2 e=vec2(at.w*1.7,0.);
        vec4 c=body(q);
        float l=body(q-e).a,r=body(q+e).a;
        float ice=step(.5,c.a)*step(l,.5),hot=step(.5,c.a)*step(r,.5);
        // The colours come apart a little there: what sticks out is thinner and darker.
        float out_=step(c.a,.5)*step(.5,max(l,r));
        float top=step(.5,c.a)*step(body(q+e.yx).a,.5);
        float torn=step(.5,c.a)*step(.5,dye)*step(min(at.z,1.-at.z),1.3*fwidth(at.z)*max(1.,lens.z/900.));
        float line=max(max(ice,hot),max(top,torn));
        if(c.a<.5&&out_<.5)discard;
        // Pieces of the lines are missing, a hand's breadth at a time.
        float whole=step(.16,luck(vec2(floor(at.y/.055),seed*11.+sign(at.x))));
        line*=mix(.22,1.,max(whole,torn));
        vec3 left=dye>.5?pale:glitchLight(0.),right=dye>.5&&dye<2.5?pale:glitchLight(2.);
        vec3 edge=hot>ice?right:ice>.5?left:pale;
        float bright=around();
        float level=clamp(.42+4.*bright,.5,1.)*how.z;
        // Inside: the body, copied too often, in the dye of the slice.
        rgb=pale*min(copied(c)*(dye>.5?.14:.28)+.012,.5)*how.z*step(.5,c.a)*(lens.w>.5?.4:1.);
        rgb=mix(rgb,edge*level,line);
        rgb+=(l>r?right:left)*out_*level*.40*whole;
        veil=max(how.w,max(line,out_*.5)*how.z*.9);
    }else if(kind>5.5){
        // A splinter, with one bright side.
        float side=min(at.z,at.w)/max(length(vec2(dFdx(at.z),dFdy(at.z))),1e-5);
        rgb=mix(pale*.62,vec3(.85,1.,.97),.6*step(at.z/max(fwidth(at.z),1e-5),1.3))*clamp(.42+4.*around(),.5,1.)*how.z;
        veil=how.w*clamp(side+.6,0.,1.);
        rgb*=clamp(side+.6,0.,1.);
    }else{
        // The carrier: what is left of a signal when nothing is in it.
        rgb=pale*how.z;
        veil=how.w;
    }
    // In LOW nothing darkens the picture any more, so it has to be done here.
    if(lens.w>.5)rgb=pow(rgb*(dye>3.5?1.:.62),vec3(1./2.2));
    gl_FragColor=vec4(rgb*(kind>1.5&&kind<2.5||kind>4.5&&kind<5.5?veil:1.),veil);
}
