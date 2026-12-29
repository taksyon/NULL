#version 120
// Blood on floors and walls, drawn by splatter.rs. The outline is worked out here from
// noise, so no two are the same and none of them needs a picture.
varying vec3 p;
varying vec2 at;
uniform vec3 eye,face;
uniform vec4 look;    // half width in metres, how far it has spread, how dry it is, what is left
uniform vec4 flow;    // direction the drops flew, luck, kind: 0 pool, 1 wall, 2 floor
// Liquid is smoother than anything else in the city.
#define GLOSSY
// SHARED_LIGHT
float luck(float n){return fract(sin(n*12.9898+flow.z*78.233)*43758.5453);}
float grain(vec2 q){return fract(sin(dot(q,vec2(127.1,311.7)))*43758.5453);}
float noise(vec2 q){
    vec2 i=floor(q),f=fract(q);
    f=f*f*(3.-2.*f);
    return mix(mix(grain(i),grain(i+vec2(1.,0.)),f.x),mix(grain(i+vec2(0.,1.)),grain(i+vec2(1.,1.)),f.x),f.y);
}
// How thick it lies: 0 at the edge, 1 where it is deep. Below zero there is nothing.
float pool(vec2 q){
    vec2 s=q+flow.z*37.;
    // It follows the unevenness of the floor and reaches out in tongues.
    s+=vec2(noise(s*3.7),noise(s*3.7+9.))*.22;
    float bent=noise(s*2.3)*.52+noise(s*5.7)*.30+noise(s*13.)*.18;
    return (1.-length(q)/max(look.x*look.y,.01)-(bent-.5)*.85)*1.6;
}
// A drop of radius r at c, drawn out along the direction d. 1 in the middle, 0 at the rim.
float drop(vec2 q,vec2 c,vec2 d,float r,float long_){
    q-=c;
    return 1.-length(vec2(dot(q,d)/long_,dot(q,vec2(-d.y,d.x))))/r;
}
float splash(vec2 q){
    float size=look.x;
    vec2 d=length(flow.xy)>.05?normalize(flow.xy):vec2(0.,1.);
    // Head-on it bursts to all sides, at a slant it is thrown on along the surface.
    float slant=min(1.,length(flow.xy));
    float ragged=(noise(q*31.+flow.z*91.)-.5)*.75+(noise(q*80.+flow.z*17.)-.5)*.35;
    float h=drop(q,vec2(0.),d,size*.23,1.+slant)+ragged;
    vec2 across=vec2(-d.y,d.x);
    // What flew off the blade itself: a row of drops along the arc of the cut.
    if(flow.w>.5&&flow.w<1.5&&luck(7.7)>.25){
        float lean=(luck(3.1)-.5)*1.6;
        vec2 row=normalize(vec2(1.,lean));
        for(int i=0;i<13;i++){
            float k=float(i)+50.;
            float t=(float(i)+luck(k))/6.5-1.;
            vec2 c=row*t*size*1.25+vec2(-row.y,row.x)*size*(.30*t*t+.07*(luck(k+.2)-.5));
            float r=size*(.022+.040*luck(k+.3))*(1.2-.8*abs(t));
            h=max(h,drop(q,c,row,r,1.6+2.*abs(t))+ragged*.35);
        }
    }
    for(int i=0;i<26;i++){
        float k=float(i);
        float turn=(luck(k+.1)-.5)*mix(6.28,1.7,slant);
        float far=pow(luck(k+.2),.8);
        vec2 way=vec2(cos(turn)*d.x-sin(turn)*d.y,sin(turn)*d.x+cos(turn)*d.y);
        vec2 c=way*size*(.12+.84*far);
        // The furthest ones are the smallest and the longest.
        float r=size*(.016+.050*luck(k+.3)*(1.-.75*far));
        h=max(h,drop(q,c,way,r,1.2+2.2*far*slant)+ragged*.35);
        if(flow.w>.5&&flow.w<1.5&&i<9){
            // Where there is much of it, it runs down the wall and leaves a thin trail:
            // most of it from the middle, some from drops of their own.
            float long_=size*(.20+.95*luck(k+.4))*look.y;
            vec2 e=q-(i<6?across*size*.36*(luck(k+.6)-.5)-vec2(0.,size*.08):c);
            e.x+=(noise(vec2(e.y*9.,k*3.))-.5)*.022*smoothstep(0.,-.06,e.y);
            float w=.0040+.0050*luck(k+.5);
            float trail=1.-abs(e.x)/w;
            trail=min(trail,min(-e.y*60.,(e.y+long_)*60.));
            h=max(h,min(trail,.55));
            h=max(h,1.-length((e+vec2(0.,long_))*vec2(1.,.6))/(w*1.7));
        }
    }
    return h;
}
// Tilt a normal by a height in metres that differs from pixel to pixel.
vec3 bump(vec3 N,float h){
    vec3 sx=dFdx(p),sy=dFdy(p);
    vec3 a=cross(sy,N),b=cross(N,sx);
    float det=dot(sx,a);
    return normalize(abs(det)*N-sign(det)*(dFdx(h)*a+dFdy(h)*b)+N*1e-9);
}
void main(){
    float h=flow.w<.5?pool(at):splash(at);
    // As soft as one pixel, or it would crawl.
    float soft=max(fwidth(h)*.75,.02);
    float cover=smoothstep(0.,soft*2.,h);
    // Water thins it from the edge.
    cover*=smoothstep(0.,.35,look.w)*mix(.55,1.,look.w);
    if(cover<.01)discard;
    float deep=smoothstep(0.,flow.w<.5?.34:.55,h);
    float dry=look.z;
    // Thin it is red, deep it is nearly black. Dry it turns brown.
    vec3 thin_=mix(vec3(.30,.014,.012),vec3(.21,.045,.030),dry);
    vec3 thick=mix(vec3(.140,.005,.007),vec3(.095,.026,.020),dry);
    vec3 colour=mix(thin_,thick,deep);
    // Surface tension: the rim stands up a millimetre and catches the light.
    vec3 N=bump(face,(flow.w<.5?.0030:.0016)*smoothstep(0.,.16,h)*(1.-.7*dry));
    // A trail as thin as a pixel has no slope worth trusting.
    N=normalize(mix(face,N,.85*smoothstep(.02,.30,h)));
    vec3 v=normalize(eye-p);
    vec3 rgb=surfaceLight(p,N,v,vec4(colour,1.),mix(.14,.62,dry),0.);
    // A wet surface mirrors what is around it more than paint does.
    float shine=pow(1.-max(dot(N,v),0.),4.)*(1.-dry)*deep;
    rgb+=mix(nightAir(reflect(-v,N)),room.rgb,room.a)*shine*.18;
    gl_FragColor=vec4(outputLight(throughAir(rgb,v,length(eye-p),room.a)),cover*mix(.86,.97,deep));
}
