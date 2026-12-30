// Shadows of everything that moves: people, crates, drones, hanging loads.
//
// Nobody draws a shadow map for this. Every body is a handful of tapered rods
// (shades.rs), and a surface asks for each lamp: how much of it is hidden behind
// those rods? A lamp is not a point, so near the feet a shadow is sharp, and it
// melts away the farther it falls. That comes out of the geometry by itself.
//
// `crowd` lists who is close enough to matter, chosen per draw call: middle and
// radius of a ball around the body. Eight times its row in `rodMap` is added to the
// radius. Negative for boxes. Unused entries are 0 and come last.
#define CROWD 8
uniform vec4 crowd[CROWD];
// One row per body. First how many rods, and how much of the shadow is left at this
// distance. Then two texels per rod: its ends, and how thick it is there. A thickness
// below zero says that another rod goes on from this end.
uniform sampler2D rodMap;
#define LIMBS_WIDE 40.
#define LIMBS_HIGH 40.
vec4 limb(float x,float row){return texture2D(rodMap,vec2((x+.5)/LIMBS_WIDE,(row+.5)/LIMBS_HIGH));}
// Share of a round lamp on the near side of a straight edge, from -1 to 1 of its radius.
float side(float x){x=clamp(x*.5+.5,0.,1.);return x*x*(3.-2.*x);}

// How much of a lamp gets past a box. `way` leads from the surface to the lamp.
float pastBox(vec3 world,vec3 way,float row,float wide){
    vec4 mid=limb(1.,row),half_=limb(2.,row);
    vec2 turn=vec2(cos(half_.w),sin(half_.w));
    vec3 o=world-mid.xyz,d=way;
    o.xz=vec2(o.x*turn.x-o.z*turn.y,o.x*turn.y+o.z*turn.x);
    d.xz=vec2(d.x*turn.x-d.z*turn.y,d.x*turn.y+d.z*turn.x);
    vec3 over=1./(abs(d)+1e-4)*sign(d+1e-6);
    vec3 a=(-half_.xyz-o)*over,b=(half_.xyz-o)*over;
    vec3 near=min(a,b),far=max(a,b);
    // Half way between going in and coming out. For a miss: where it is closest.
    float s=clamp(.5*(max(near.x,max(near.y,near.z))+min(far.x,min(far.y,far.z))),0.,1.);
    vec3 q=abs(o+d*s)-half_.xyz;
    float off=length(max(q,vec3(0.)))+min(0.,max(q.x,max(q.y,q.z)));
    return 1.-side(-off/max(.012,wide*s));
}
// How much of a lamp is left behind the bodies in between. `form` is its shape, as in
// lampColor: tubes are long, so their shadows are sharp only in one direction.
float pastCrowd(vec3 world,vec3 lamp,float form){
    float light=1.;
    vec3 way=lamp-world;
    float d=max(.0001,dot(way,way));
    // About the radius of whatever shines: a trough with its reflector, a shade, a sign, a bulb.
    float round_=form>1.5?.16:form>.5?.20:form>.1?.45:.12;
    vec3 tube=form>2.5?vec3(0.,0.,TUBE):form>1.5?vec3(TUBE,0.,0.):vec3(0.);
    float widest=round_+(form>1.5?TUBE:0.);
    for(int i=0;i<CROWD;i++){
        vec4 who=crowd[i];
        if(who.w==0.)break;
        float row=floor(abs(who.w)/8.);
        float ball=abs(who.w)-row*8.;
        // Most bodies are nowhere near this ray, so ask that first.
        vec3 to=who.xyz-world;
        float s=clamp(dot(to,way)/d,0.,1.);
        vec3 miss=way*s-to;
        float room_=ball+widest*min(1.,s+ball/sqrt(d));
        if(dot(miss,miss)>room_*room_)continue;
        vec4 head=limb(0.,row);
        if(who.w<0.){light*=mix(1.,pastBox(world,way,row,round_+.6*(widest-round_)),head.y);continue;}
        float hidden=0.;
        // Without the passes at the end, a few big rods have to do.
        float count=quality.x>0.?head.x:min(head.x,7.);
        for(float n=0.;n<count;n++){
            vec4 a=limb(1.+2.*n,row),b=limb(2.+2.*n,row);
            // The closest points of the ray and the rod.
            vec3 ab=b.xyz-a.xyz,pa=a.xyz-world;
            float e=max(1e-6,dot(ab,ab)),f=dot(way,ab),c=dot(way,pa),g=dot(ab,pa);
            float t=clamp((c*f-g*d)/max(1e-6,d*e-f*f),0.,1.);
            float s=clamp((c+t*f)/d,0.,1.);
            t=clamp((s*f-g)/e,0.,1.);
            vec3 off=way*s-pa-ab*t;
            float thick=mix(abs(a.w),abs(b.w),t);
            // The size of the lamp as it looks at the place of the rod, measured
            // across the rod.
            float wide=round_;
            if(form>1.5){
                vec3 across=cross(way,ab);
                float lean=dot(across,tube)/sqrt(max(1e-6,dot(across,across)));
                wide=sqrt(wide*wide+lean*lean);
            }
            wide=max(.012,wide*s);
            float x=length(off);
            float cover=side((thick-x)/wide)-side((-thick-x)/wide);
            // Where two rods meet, each hides its own half of the lamp.
            float end=min(a.w<0.?t:9.,b.w<0.?1.-t:9.)*sqrt(e);
            hidden+=cover*min(1.,.5+.5*end/wide);
        }
        light*=1.-min(1.,hidden)*head.y;
        if(light<.004)return 0.;
    }
    return light;
}
// A body also keeps out some of the light that comes from all around: the dark line under
// a shoe, the dim place on a wall somebody leans against. Every rod covers a part of what
// the surface can see, the more the closer it is.
float besideCrowd(vec3 world,vec3 N){
    float open=1.;
    for(int i=0;i<CROWD;i++){
        vec4 who=crowd[i];
        if(who.w==0.)break;
        if(who.w<0.)continue;
        vec3 to=who.xyz-world;
        float row=floor(who.w/8.),near=who.w-row*8.+.25;
        if(dot(to,to)>near*near)continue;
        vec4 head=limb(0.,row);
        float hidden=0.;
        float count=quality.x>0.?head.x:min(head.x,9.);
        for(float n=0.;n<count;n++){
            vec4 a=limb(1.+2.*n,row),b=limb(2.+2.*n,row);
            vec3 ab=b.xyz-a.xyz;
            float t=clamp(dot(world-a.xyz,ab)/max(1e-6,dot(ab,ab)),0.,1.);
            vec3 q=a.xyz+ab*t-world;
            float r=mix(abs(a.w),abs(b.w),t),d=max(dot(q,q),r*r);
            hidden+=1.5*r*r/d*clamp(dot(q,N)*inversesqrt(d)+.15,0.,1.);
        }
        // Gone at the border of the ball, so that nothing ends in a line.
        open*=1.-min(.85,hidden)*head.y*smoothstep(near,near-.35,length(to));
    }
    return open;
}
