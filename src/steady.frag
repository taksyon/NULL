#version 120
// Averages this picture with the ones before it. See steady.rs.
uniform sampler2D frame;    // this picture. Alpha: 1 for the fixed world, 2 and up for people
uniform sampler2D past;     // the average so far. Alpha: how many pictures are in it, less
                            // than zero where it shows a person
uniform sampler2D depthMap;
uniform vec3 size;          // of the average. z: 0 when there is none yet
#ifdef GROW
// This picture has fewer pixels than the average. Each of them has looked at a single point
// of the world, and in the next picture at another one. A pixel of the average collects
// those points that fall close to its own middle, and so sees more than any one picture.
uniform vec3 grid;          // size of this picture, and that as a share of the average
uniform sampler2D older,oldest;     // the two pictures before this one, as they were drawn
uniform vec3 kept;          // whether there are any
#define SHARP 5.            // how quickly a point counts less away from the middle of a pixel
#define SOFT 2.3            // the same while things move and there is less time to collect them
#define WIDE 1.6            // the same while hardly any points are there yet, in larger pixels
#endif
uniform vec3 nudge;         // how far this picture is off, in its own pixels. z: 1 if the camera stands still
uniform vec3 ahead,right,up;                    // the line of sight through a pixel
uniform vec3 since,oldAhead,oldRight,oldUp;     // back into the picture before
#define MOVERS 48
uniform vec3 moved[MOVERS]; // how far each person has come since then
// The player's arms (wrists.rs): four stiff parts. How each moved, backwards, in three rows,
// the line through its middle, and the lens now and then.
uniform vec4 swing[12],bones[8],eyes;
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
#ifdef GROW
    vec2 small=1./grid.xy,spot=at*px*grid.xy,cell=floor(spot-nudge.xy)+.5;
    vec4 close=vec4(0.),near_=vec4(0.),around=vec4(0.);
    float fits=1.;
#endif
    // The neighbours: their average, their spread, and which one is closest.
    vec3 mid=vec3(0.),sum=vec3(0.),squares=vec3(0.),low=vec3(1.e9),high=vec3(-1.e9);
    float near=2.,who=1.;
    vec2 from=vec2(0.);
    for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++){
        vec2 o=vec2(float(x),float(y));
#ifdef GROW
        vec2 uv=(cell+o)*small;
#else
        vec2 uv=(at+o)*px;
#endif
        vec4 s=texture2D(frame,uv);
        // One broken pixel would spread over the whole picture.
        if(!(s.r+s.g+s.b<100000.))s.rgb=vec3(0.);
        vec3 c=split(press(max(s.rgb,vec3(0.))));
#ifdef GROW
        vec2 off=cell+o+nudge.xy-spot;
        float far=dot(off,off);
        close+=vec4(c,1.)*exp(-SHARP*far/(grid.z*grid.z));
        near_+=vec4(c,1.)*exp(-SOFT*far/(grid.z*grid.z));
        around+=vec4(c,1.)*exp(-WIDE*far);
#else
        if(x==0&&y==0)mid=c;
#endif
        sum+=c;squares+=c*c;
        low=min(low,c);high=max(high,c);
        float d=texture2D(depthMap,uv).r;
        // Edges move with the thing in front.
        if(d<near){near=d;from=o;who=s.a;}
    }
#ifndef GROW
    sum/=9.;
    vec3 spread=sqrt(max(squares/9.-sum*sum,vec3(0.)));
#endif
    // Where was this point in the picture before?
#ifdef GROW
    vec2 seen=(cell+from+nudge.xy)*small*size.xy;
    // For the rain and all else that is drawn into the finished picture.
    gl_FragDepth=texture2D(depthMap,cell*small).r;
#else
    vec2 seen=at+from+nudge.xy;     // what this pixel really looks at
#endif
    vec2 to=at;
    bool person=who>1.5,hands=near<.12;
    if(hands){
        float z=.03/(1.-near*10.*(1.-.03/8.));
        vec4 q=vec4((seen*px*2.-1.)*eyes.xy*z,-z,1.);
        // It belongs to the part whose middle is closest.
        float best=1.e9;
        vec3 then=q.xyz;
        for(int i=0;i<4;i++){
            vec3 a=bones[i*2].xyz,b=bones[i*2+1].xyz-a,c=q.xyz-a;
            float far=length(c-b*clamp(dot(c,b)/max(dot(b,b),1.e-6),0.,1.));
            if(far<best){best=far;then=vec3(dot(swing[i*3],q),dot(swing[i*3+1],q),dot(swing[i*3+2],q));}
        }
        vec2 old=then.xy/(eyes.zw*max(-then.z,.001));
        to=at-(seen-(old*.5+.5)*size.xy);
    }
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
#ifdef GROW
        // At the rim it changes with every picture whose pixel is the nearest. One step to the
        // side is close enough: started afresh again and again, the rim would be a saw. The wall
        // next to it starts afresh, or it would keep a trace of what was in front of it.
        for(int i=0;i<4&&!same&&(person||hands);i++){
            vec2 o=i<1?vec2(1.5,0.):i<2?vec2(-1.5,0.):i<3?vec2(0.,1.5):vec2(0.,-1.5);
            float b=texture2D(past,(floor(to+o)+.5)*px).a;
            if(b<0.){same=true;a=b;}
        }
#endif
        count=same?abs(a):0.;
        old=split(press(crisp(to)));
#ifdef GROW
        // A strip of light or a cable thinner than these pixels slips between their points now
        // and then. It would be taken for something that is gone. The two pictures before had
        // their points elsewhere, so whatever is in one of the three belongs here.
        // Not for people and arms: light slides over them, and there it has to be of this moment.
        vec2 known=person||hands?vec2(0.):kept.xy;
        float all=9.;
        for(int i=0;i<5;i++){
            vec2 o=i<1?vec2(0.):i<2?vec2(1.,0.):i<3?vec2(-1.,0.):i<4?vec2(0.,1.):vec2(0.,-1.);
            vec2 back=(cell+o)*small,step_=(to-at)*px;
            vec3 a=split(press(max(texture2D(older,back+step_).rgb,vec3(0.))))*known.x;
            vec3 b=split(press(max(texture2D(oldest,back+2.*step_).rgb,vec3(0.))))*known.y;
            sum+=a+b;squares+=a*a+b*b;
        }
        all+=5.*(known.x+known.y);
        sum/=all;
        vec3 spread=sqrt(max(squares/all-sum*sum,vec3(0.)));
#endif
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
#ifdef GROW
            fits=1./worst;
#endif
        }
    }
#ifdef GROW
    // The count is made of points here, and a point far from the middle is only part of one.
    close=mix(close,near_,moving);
    float gain=max(close.a,.02);
    mid=mix(around.rgb/around.a,close.rgb/max(close.a,1.e-4),clamp(count*.5,0.,1.)*fits*step(.001,close.a));
    if(count<=0.){count=.3;gain=.3;old=mid;}
    else count=min(count+gain,mix(LONGEST,7.,moving));
    vec3 done=unpress(join(mix(old,mid,min(gain/count,1.))));
#else
    // Moving a picture blurs it a little every time, so a moving one forgets sooner.
    count=min(count+1.,mix(LONGEST,7.,moving));
    vec3 done=unpress(join(mix(old,mid,1./count)));
#endif
    gl_FragData[0]=vec4(done,person||hands?-count:count);
    // smooth.frag looks for stairs only where the average is still young.
    gl_FragData[1]=vec4(done,clamp((count-1.)/3.,0.,1.));
}
