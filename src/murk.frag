#version 120
// The haze around one lamp: how much of its light is scattered towards the eye on the way
// to whatever is behind it. See murk.rs.
uniform sampler2D nooks;    // y: how far away things are, at half size (nooks.frag)
uniform sampler2D maps;     // how far one can see from each lamp
uniform sampler3D smoke;
uniform vec3 target;        // size of the picture
uniform vec3 sheet;         // size of all maps together
uniform vec3 eyeAt;
uniform vec3 drift;         // how far the smoke has moved
uniform float turn;         // counts pictures
varying vec4 at,shine,low,high,way;
#define FAINT .00016
#define TILE 40.
#define ROW 20.
#define TUBE .7             // half the length of a tube, see lamps.rs
#define ONWARD .42          // smoke scatters light mostly onwards, so a lamp seen against
                            // the light has more haze than one seen from behind
// How far light gets from the lamp in this direction, as a part of its reach.
float sight(vec3 n){
    n/=abs(n.x)+abs(n.y)+abs(n.z);
    vec2 q=n.xz;
    if(shine.w>.5)q=clamp(vec2(q.x+q.y,q.x-q.y),-1.,1.);
    else if(n.y>0.)q=(1.-abs(q.yx))*vec2(q.x<0.?-1.:1.,q.y<0.?-1.:1.);
    vec2 tile=vec2(mod(high.w,ROW),floor(high.w/ROW));
    return texture2D(maps,(tile*(TILE+2.)+1.+(q*.5+.5)*TILE)/sheet.xy).r;
}
void main(){
    float deep=length(way.xyz),steps=floor(way.w+.5);
    vec3 d=way.xyz/deep;
    float t0=0.,t1=texture2D(nooks,gl_FragCoord.xy/target.xy).y*deep;
    // Within reach of the lamp...
    vec3 w=eyeAt-at.xyz;
    float b=dot(w,d),h=b*b-dot(w,w)+at.w*at.w;
    if(h<=0.)discard;
    h=sqrt(h);
    t0=max(t0,-b-h);
    t1=min(t1,h-b);
    // ...and in its room.
    vec3 inv=1./(d+vec3(1.e-5));
    vec3 a0=(low.xyz-eyeAt)*inv,a1=(high.xyz-eyeAt)*inv,lo=min(a0,a1),hi=max(a0,a1);
    t0=max(t0,max(lo.x,max(lo.y,lo.z)));
    t1=min(t1,min(hi.x,min(hi.y,hi.z)));
    if(t1<=t0)discard;
    // Where the line of sight comes closest to the lamp. A tube is as close as its
    // closest point.
    vec3 along=shine.w>2.5?vec3(0.,0.,1.):vec3(1.,0.,0.);
    float s=0.,half_=shine.w>1.5?TUBE:0.;
    if(half_>0.){
        float k=dot(d,along);
        s=clamp((dot(w,along)-k*b)/max(1.-k*k,.001),-half_,half_);
    }
    float mid=dot(d,along)*s-b;
    vec3 off=w+d*mid-along*s;
    float gap=sqrt(dot(off,off)+low.w*low.w);
    // Equal angles seen from the lamp hold equal amounts of light.
    float first=atan((t0-mid)/gap),last=atan((t1-mid)/gap);
    // Most of the picture is so far from this lamp that nothing arrives. What is too faint
    // to be seen is left out, gradually, or there would be an edge.
    float most=max(shine.r,max(shine.g,shine.b))*(last-first)/gap;
    if(most<=FAINT)discard;
    // Every pixel of a 4x4 block looks at slightly different places, and at others in the
    // next picture. murk_calm.frag averages exactly such blocks, so the pattern disappears.
    vec2 cell=mod(floor(gl_FragCoord.xy),4.);
    float push=(mod(cell.x*5.+cell.y*7.+floor(cell.y*.5)*2.+turn,16.)+.5)/16.;
    float sum=0.;
    for(int i=0;i<3;i++){
        if(float(i)>=steps)break;
        float a=tan(mix(first,last,(float(i)+push)/steps));
        vec3 p=w+d*(mid+a*gap);             // seen from the lamp
        vec3 q=p-along*clamp(dot(p,along),-half_,half_);
        float r2=dot(q,q),r=sqrt(r2);
        vec3 n=q/max(r,.001);
        float fade=max(0.,1.-dot(p,p)/(at.w*at.w));
        // Spread over its length, every part of a tube is weaker.
        float lit=fade*fade/(r2+low.w*low.w+half_*.64*r);
        if(shine.w>1.5)lit*=smoothstep(-.12,.62,-n.y);
        else if(shine.w>.5)lit*=smoothstep(.26,.60,-n.y);
        float c=1.+ONWARD*ONWARD+2.*ONWARD*dot(n,d);
        lit*=(1.-ONWARD*ONWARD)/(c*sqrt(c));
        float far=length(p);
        lit*=smoothstep(-.16,.16,sight(p/max(far,.001))*at.w-far+.10);
        lit*=.45+1.1*texture3D(smoke,(at.xyz+p)*.17+drift).r;
        sum+=lit*(1.+a*a);
    }
    gl_FragColor=vec4(shine.rgb*sum*(last-first)*gap/steps*min(1.,most/FAINT-1.),0.);
}
