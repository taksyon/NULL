// The player as a hologram (BLACKOUT), first half. Included by actor.frag and
// metal.frag. While `veil.x` is above zero they draw on a sheet of its own
// (hologram.rs), and every spot of the body is one of two things:
//   solid      drawn as always, with 1 in the alpha channel
//   hologram   no colour, only what hologram.frag needs to know: which way the surface
//              is turned (rg), scan lines (b), and in alpha 2 plus how light it is
// Only the nearest surface ends up on the sheet, as always when things are drawn.
uniform vec4 veil;       // x: 0 or 1 + how far it has come. y: share of solid pieces.
                         // z: burnt away so far, below zero from the left hand. w: calm
uniform vec4 veilClock;  // x: seconds, y: a number that picks the solid pieces,
                         // z: 1 for the arms in front of the camera
uniform vec3 veilLeft,veilRight; // The hands as the camera sees them, for loose things.
float veilLuck(vec2 q){
    vec3 t=fract(vec3(q.xyx)*.1031);
    t+=dot(t,t.yzx+33.33);
    return fract((t.x+t.y)*t.z);
}
// How far a loose thing is along the way from the left hand (0) over the body to the
// right one (about 1).
float veilWay(vec3 at){
    float l=length(at-veilLeft),r=length(at-veilRight);
    return l<r?l*.6:.92-r*.35;
}
// Draw this spot as a hologram, if it is one by now. `N` is the normal and `V` the way to the eye, both as
// the camera sees them. `way`: see above. `at`: any place on the surface, in metres,
// to cut it into pieces. `line`: metres along which the scan lines are stacked.
bool ghost(vec3 N,vec3 V,float way,vec2 at,float line,float light){
    // Up close the pieces are smaller.
    float fine=1.+veilClock.z*1.4;
    float slice=floor(way*46.*fine);
    // Flat strips like torn lines of a picture: some thin, some three times as high, and
    // each row begins somewhere else.
    float row=floor(at.y*34.*fine),high=floor(row/3.);
    if(veilLuck(vec2(high,61.))>.45)row=high*3.+.5;
    vec2 block=vec2(floor(at.x*8.*fine+veilLuck(vec2(row,17.))*9.),row);
    float a=veilLuck(vec2(slice,3.)),b=veilLuck(vec2(block.x*3.+5.,row+91.));
    // Coming: a ragged front. Some slices are ahead of it, others late.
    bool gone=way+(a-.5)*.24+(b-.5)*.20<(veil.x-1.)*1.5-.25;
    // Going: more and more pieces are solid.
    if(veil.y>0.){
        float beat=veil.w>.5?0.:(veilLuck(vec2(b*91.,floor(veilClock.x*30.)))-.5)*.35;
        float turn=veilLuck(block+veilClock.y*17.);
        if(turn+beat<veil.y*1.35-.17)gone=false;
    }
    if(veil.z!=0.){
        float from=veil.z>0.?1.-way:way;
        if(from+(a-.5)*.16+(b-.5)*.22<abs(veil.z)*1.5-.25)gone=false;
    }
    if(!gone)return false;
    float facing=clamp(dot(N,V),0.,1.);
    // Which way it is turned, so that the length says how far from the eye.
    vec2 flat_=N.xy-V.xy*facing;
    flat_*=sqrt(1.-facing*facing)/max(length(flat_),1.e-4);
    // Lines like on an old screen, never finer than the picture can show.
    float w=max(fwidth(line),1.e-5);
    float period=.0032*exp2(ceil(max(0.,log2(w*4.2/.0032))));
    float f=fract((line-veilClock.x*.016)/period);
    float bar=smoothstep(0.,.22,f)*(1.-smoothstep(.50,.78,f));
    // A slow brighter band that runs from the left hand over the whole body.
    float far=(way-(fract(veilClock.x/4.3)*2.1-.4))/.055;
    float band=exp(-far*far);
    gl_FragColor=vec4(flat_,(.30+.70*bar)*(1.+1.5*band),2.+.9*clamp(light,0.,1.));
    return true;
}
