#version 120
// Averages this picture with the ones before it. See steady.rs.
uniform sampler2D frame;    // this picture. Alpha: 1 for the fixed world, 2 and up for people
uniform sampler2D past;     // the average so far. Alpha: how many pictures are in it, less
                            // than zero where it shows a person
uniform sampler2D depthMap;
uniform vec3 size;          // of the picture. z: 0 when there is no average yet
uniform vec3 nudge;         // how far this picture is off, in pixels. z: 1 if the camera stands still
uniform vec3 ahead,right,up;                    // the line of sight through a pixel
uniform vec3 since,oldAhead,oldRight,oldUp;     // back into the picture before
#define MOVERS 48
uniform vec3 moved[MOVERS]; // how far each person has come since then
#define LONGEST 14.         // no more pictures than this in the average

// Brightness and two colour differences. A box around the neighbours fits much tighter
// in these than in red, green and blue.
vec3 split(vec3 c){return vec3(.25*c.r+.5*c.g+.25*c.b,.5*c.r-.5*c.b,-.25*c.r+.5*c.g-.25*c.b);}
vec3 join(vec3 c){float t=c.x-c.z;return vec3(t+c.y,c.x+c.z,t-c.y);}
// A lamp is a hundred times brighter than the wall next to it. Averaged as they are, its
// edge would stay a stair. So bright light counts a little less.
#define PRESS 1.
vec3 press(vec3 c){return c/(1.+PRESS*max(c.r,max(c.g,c.b)));}
vec3 unpress(vec3 c){return c/max(1.-PRESS*max(c.r,max(c.g,c.b)),.02);}

// Catmull-Rom interpolation: moving a picture by parts of a pixel again and again would
// blur it away with plain blending.
vec3 crisp(vec2 at){
    vec2 mid=floor(at-.5)+.5,f=at-mid;
    vec2 w0=f*(-.5+f*(1.-.5*f)),w1=1.+f*f*(-2.5+1.5*f);
    vec2 w2=f*(.5+f*(2.-1.5*f)),w3=f*f*(-.5+.5*f);
    vec2 w12=w1+w2;
    vec2 p0=(mid-1.)/size.xy,p3=(mid+2.)/size.xy,p12=(mid+w2/w12)/size.xy;
    vec4 sum=vec4(texture2D(past,p12).rgb,1.)*w12.x*w12.y;
    sum+=vec4(texture2D(past,vec2(p12.x,p0.y)).rgb,1.)*w12.x*w0.y;
    sum+=vec4(texture2D(past,vec2(p0.x,p12.y)).rgb,1.)*w0.x*w12.y;
    sum+=vec4(texture2D(past,vec2(p3.x,p12.y)).rgb,1.)*w3.x*w12.y;
    sum+=vec4(texture2D(past,vec2(p12.x,p3.y)).rgb,1.)*w12.x*w3.y;
    return max(sum.rgb/sum.a,vec3(0.));
}
void main(){
    vec2 at=gl_FragCoord.xy,px=1./size.xy;
    // The neighbours: their average, their spread, and which one is closest.
    vec3 mid=vec3(0.),sum=vec3(0.),squares=vec3(0.),low=vec3(1.e9),high=vec3(-1.e9);
    float near=2.,who=1.;
    vec2 from=vec2(0.);
    for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++){
        vec2 o=vec2(float(x),float(y)),uv=(at+o)*px;
        vec4 s=texture2D(frame,uv);
        // One broken pixel would spread over the whole picture.
        if(!(s.r+s.g+s.b<100000.))s.rgb=vec3(0.);
        vec3 c=split(press(max(s.rgb,vec3(0.))));
        if(x==0&&y==0)mid=c;
        sum+=c;squares+=c*c;
        low=min(low,c);high=max(high,c);
        float d=texture2D(depthMap,uv).r;
        // Edges move with the thing in front.
        if(d<near){near=d;from=o;who=s.a;}
    }
    sum/=9.;
    vec3 spread=sqrt(max(squares/9.-sum*sum,vec3(0.)));
    // Where was this point in the picture before?
    vec2 seen=at+from+nudge.xy;     // what this pixel really looks at
    vec2 to=at;                     // the player's hands hang in front of the camera
    bool person=who>1.5,hands=near<.12;
    if(!hands){
        float t=(near-.12)/.88;
        float z=.05/(1.-t*(1.-.05/250.));
        vec2 n=seen*px*2.-1.;
        vec3 q=(ahead+n.x*right+n.y*up)*z;
        // The sky is too far away for steps to matter.
        if(near<.999999)q+=since;
        if(person)q-=moved[int(clamp(who-1.5,0.,float(MOVERS-1)))];
        float depth=dot(q,oldAhead);
        vec2 old=vec2(dot(q,oldRight),dot(q,oldUp))/max(depth,.001);
        to=at-(seen-(old*.5+.5)*size.xy);
        if(depth<.01)to=vec2(-9.);
    }
    vec2 uv=to*px;
    float count=0.,moving=0.;
    vec3 old=mid;
    bool inside=uv.x>0.&&uv.y>0.&&uv.x<1.&&uv.y<1.;
    if(size.z>.5&&inside){
        float a=texture2D(past,(floor(to)+.5)*px).a;
        // A person has walked on and uncovered this wall, or has just stepped in front of it.
        bool same=(a<0.)==(person||hands);
        count=same?abs(a):0.;
        old=split(press(crisp(to)));
        // How far the past may differ from what is around here now. Tight while things move,
        // loose while everything stands still: thin things are missed by some pictures.
        float drift=clamp(length(to-at)*2.,0.,1.);
        moving=drift;
        float loose=mix(2.2,.8,drift);
        if(person||hands)loose=1.;
        vec3 box=spread*loose+.0005;
        // Towards the average until it fits.
        vec3 off=old-sum,ratio=abs(off)/box;
        float worst=max(ratio.x,max(ratio.y,ratio.z));
        if(worst>1.){
            old=sum+off/worst;
            // What had to be bent does not deserve much trust.
            count=min(count,LONGEST/worst);
        }
    }
    // Moving a picture blurs it a little every time, so a moving one forgets sooner.
    count=min(count+1.,mix(LONGEST,7.,moving));
    vec3 done=unpress(join(mix(old,mid,1./count)));
    gl_FragData[0]=vec4(done,person||hands?-count:count);
    // smooth.frag looks for stairs only where the average is still young.
    gl_FragData[1]=vec4(done,clamp((count-1.)/3.,0.,1.));
}
