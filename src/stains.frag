#version 120
#extension GL_ARB_shader_texture_lod : enable
// Blood on floors and walls, drawn by splatter.rs. The outline of every mark is worked out
// here from noise, so no two are the same and none of them needs a picture.
varying vec3 p;
varying vec2 at;
varying vec4 is;
varying float wide;
varying vec3 face,along,across;
varying float left_;
uniform vec3 eye;
uniform vec4 life;
uniform vec3 pond;          // size of the picture, and 1 if there is one of the street from below
uniform sampler2D mirror;
// Liquid is smoother than anything else in the city.
#define GLOSSY
// And there are neither scorched places nor puddles in it.
#define CLEAN
// SHARED_LIGHT
// SHARED_ECHO
// SHARED_CRIMSON
float grain(vec2 q){
    vec3 a=fract(vec3(q.xyx)*.1031);
    a+=dot(a,a.yzx+33.33);
    return fract((a.x+a.y)*a.z);
}
float noise(vec2 q){
    vec2 i=floor(q),f=fract(q);
    f=f*f*(3.-2.*f);
    return mix(mix(grain(i),grain(i+vec2(1.,0.)),f.x),mix(grain(i+vec2(0.,1.)),grain(i+vec2(1.,1.)),f.x),f.y);
}
// Two of them at once, for the price of one.
vec2 grains(vec2 q){
    vec3 a=fract(q.xyx*vec3(.1031,.1030,.0973));
    a+=dot(a,a.yzx+33.33);
    return fract((a.xx+a.yz)*a.zy);
}
vec2 noises(vec2 q){
    vec2 i=floor(q),f=fract(q);
    f=f*f*(3.-2.*f);
    return mix(mix(grains(i),grains(i+vec2(1.,0.)),f.x),mix(grains(i+vec2(0.,1.)),grains(i+vec2(1.,1.)),f.x),f.y);
}
// The larger of two, with a web between them, as liquid has it in every corner.
float join(float a,float b,float web){
    float k=max(web-abs(a-b),0.)/web;
    return max(a,b)+k*k*web*.25;
}
// Each outline tells how far a place is from the rim: more than 0 inside, less outside.
// All lengths are in half widths of the mark. Where nothing can be, no noise is made either:
// this is worked out for every pixel, and a slice covers half the picture with marks.

// Thin jets that shot out of a mark when it hit, with room for `n` of them all around.
// Each is as long as it likes, a few are very long, and some end in a droplet.
float jets(vec2 e,float n,float core,float reach){
    float r=length(e),turn=atan(e.y,e.x)*n/6.2832,h=-1.;
    for(int i=0;i<2;i++){
        float half_=.5*float(i),k=floor(turn+half_),id=mod(k,n)+float(i)*37.;
        float luck=grain(vec2(id,is.w*211.)),other=grain(vec2(id+.5,is.w*173.));
        float mid=k+.5-half_+(other-.5)*.8;
        float far=core+reach*luck*luck*(1.+.6*e.x/max(r,.01));
        float off=abs(turn-mid)*6.2832/n*r;
        float s=clamp((r-core*.4)/(far-core*.4),0.,1.);
        h=max(h,min(mix(.10,.014,s)-off,(far-r)*.5));
        if(other>.35)h=max(h,.018+.055*other*(1.-luck*.5)-length(vec2(off,(r-far)*.6)));
    }
    return h;
}
// Droplets that came down beside it.
float crumbs(vec2 e,float fine,float many){
    vec2 c=e*fine+is.w*53.,i=floor(c),lucky=grains(i+3.);
    if(lucky.y>many)return -1.;
    vec2 mid=i+.5+(grains(i+9.)-.5)*.5;
    return (.05+.33*lucky.x*lucky.x*lucky.x-length(c-mid))/fine;
}
// One drop. Blunt where it hit, then drawn out into a tail that gets thinner and thinner,
// with a last droplet that flew a little further.
float drop(vec2 q){
    float luck=is.w;
    // It takes the blink of an eye to spread.
    q/=mix(.5,1.,smoothstep(0.,.05,is.z));
    vec2 e=vec2(q.x/is.y,q.y);
    // Broad where it hit, narrow towards the tail.
    e.y/=1.-.42*smoothstep(-.2,1.1,e.x)*smoothstep(1.2,2.4,is.y);
    float r=length(e),h=-1.;
    if(r<1.25){
        vec2 d=(e+vec2(1e-5))/(r+1e-5);
        h=.86+(noise(d*2.3+luck*71.)-.5)*.30+(noise(d*6.9+luck*57.)-.5)*.20-r;
    }
    float tail=clamp((is.y-1.35)*2.2,0.,5.5);
    float from=is.y*.30,s=(q.x-from)/(is.y*.70+tail);
    float bent=(noise(vec2(q.x*.7+luck*90.,3.))-.5)*.45*clamp(s,0.,1.);
    float w=.54*pow(clamp(1.-s,0.,1.),1.5)+.035;
    h=join(h,min(w-abs(q.y-bent),min(s,1.-s)*2.),.10);
    if(tail>.3){
        vec2 c=vec2(is.y+tail*(1.10+.26*fract(luck*17.)),bent);
        h=max(h,.10+.15*fract(luck*29.)-length((q-c)*vec2(.55,1.)));
    }
    // One that came down steeply has short spikes instead, more of them in front.
    if(is.y<2.2&&wide>.007)h=join(h,jets(e+vec2(.12*(is.y-1.),0.),13.,.66,.62),.06);
    return h;
}
// A lot at once. The middle is any shape liquid can have, and all around it shoots out.
float burst(vec2 q){
    float luck=is.w;
    q/=mix(.35,1.,smoothstep(0.,.07,is.z));
    vec2 e=vec2(q.x/is.y,q.y),bent=vec2(0.);
    float r=length(e),h=-1.;
    if(r<1.3){
        vec2 s=e*1.3+luck*43.;
        bent=(noises(s*1.9)-.5)*.62+(noises(s*5.3+3.)-.5)*.20;
        vec2 b=e+bent;
        h=.50+.36*noise(normalize(b+vec2(1e-5))*1.6+luck*37.)-length(b);
        if(h>.22)return h;
        bent*=smoothstep(1.3,1.,r);
    }
    h=join(h,jets(e+bent*.25,19.,.52,1.05),.09);
    return max(h,crumbs(e,4.3,.62-.42*r)-max(r-1.35,0.));
}
// A thread that is on its way down. Its head is thick and heavy, and behind it the wall
// keeps less and less.
float run(vec2 q){
    float luck=is.w;
    float far=is.y*(1.-exp(-is.z*.55));
    q.y+=(noise(vec2(q.x*.035,luck*99.))-.5)*4.4*smoothstep(0.,14.,q.x)+(noise(vec2(q.x*.17,luck*33.))-.5)*.9;
    float w=mix(.42,.85,noise(vec2(q.x*.12,luck*61.)))*mix(1.,.66,smoothstep(0.,far,far-q.x));
    float h=min(w-abs(q.y),min(q.x+1.,far-q.x));
    vec2 c=q-vec2(far-1.2,0.);
    return join(h,1.15-length(c*vec2(c.x>0.?.85:.36,1.)),.25);
}
// It follows the unevenness of the floor and reaches out in tongues.
float pool(vec2 q){
    float far=max(life.w,.05),r=length(q);
    // So far in, or out, that no tongue matters.
    if(r<far*.55-.05||r>far*1.45)return far*.56-r;
    vec2 s=q*wide+is.w*37.;
    s+=noises(s*3.7)*.22;
    float bent=noise(s*2.3)*.52+noise(s*5.7)*.30+noise(s*13.)*.18;
    return far*(1.-(bent-.5)*.85)-r;
}
// A veil of droplets, the thinner the farther out.
float fine(vec2 q){
    float r=length(vec2(q.x/is.y,q.y)),h=-1.;
    if(r>1.)return h;
    float slim=1.+(is.y-1.)*1.2,many=.75*(1.-r)*(1.-r*.4);
    for(int k=0;k<2;k++){
        float size=7.+float(k)*6.;
        vec2 c=vec2(q.x/slim,q.y)*size+is.w*97.+float(k)*31.,i=floor(c);
        vec2 lucky=grains(i+3.);
        if(lucky.y>many)continue;
        vec2 mid=i+.5+(grains(i+9.)-.5)*.6;
        h=max(h,(.05+.24*lucky.x*lucky.x*lucky.x*lucky.x-length(c-mid))/size);
    }
    return h;
}
float outline(vec2 q){
    return is.x<.5?drop(q):is.x<1.5?burst(q):is.x<2.5?run(q):is.x<3.5?pool(q):fine(q);
}
#define liquid (is.x>2.5&&is.x<3.5)
void main(){
    float h=outline(at);
    // Which way it is out of the mark. The neighbouring pixels know, so nothing has to be
    // worked out twice.
    vec2 ax=dFdx(at),ay=dFdy(at),hill=vec2(dFdx(h),dFdy(h));
    hill=vec2(hill.x*ay.y-hill.y*ax.y,hill.y*ax.x-hill.x*ay.x)/max(abs(ax.x*ay.y-ax.y*ay.x),1e-9)*sign(ax.x*ay.y-ax.y*ay.x);
    // As soft as one pixel, or it would crawl.
    float pixel=max(length(abs(ax)+abs(ay))*.7,.0005);
    float cover=clamp(h/pixel+.5,0.,1.);
    // Water thins it from the rim.
    float left=life.z;
    cover*=smoothstep(0.,.35,left)*smoothstep(0.,1.02-left,h*2.+.02);
    if(cover<.012)discard;
    float dry=life.y,far=h*wide;
    // Surface tension: it rises within a few millimetres from the rim and is flat from there
    // on. That round edge catches every light around.
    vec2 slope=hill*min(1.,1.4/max(length(hill),.01))*.8*(1.-clamp(far/(liquid?.009:.0038),0.,1.));
    // No floor is even. It gathers in the hollows, and its surface follows the rest.
    vec2 g=p.xz+p.yy*vec2(.7,1.3);
    float lies=noise(g*11.+3.)*.62+noise(g*29.)*.38;
    float inside=smoothstep(.0,liquid?.012:.0030,far);
    // Large marks are thick in their middle, which gives them a dark heart. A pool fills all
    // hollows, up to a hand's width from its rim.
    float full=liquid?smoothstep(.01,.13,far):0.;
    float deep=inside*smoothstep(.30-.5*full,.72-.4*full,lies+.30*smoothstep(.008,.045,far));
    slope+=(noises(g*17.)-.5)*mix(.30,.22,full)+(noises(g*47.)-.5)*.20*(1.-.5*deep)*(1.-.8*full);
    if(full>0.)slope+=(noises(g*6.)-.5)*.34*full;
    // The finest of it only where it is wider than a pixel.
    float close_=1.-smoothstep(.0012,.0030,pixel*wide);
    if(close_>0.)slope+=(noises(g*170.)-.5)*mix(1.05,.20,deep)*close_*(1.-.8*full);
    slope*=1.-.6*dry;
    vec3 N=normalize(face-along*slope.x-across*slope.y);
    vec3 v=normalize(eye-p);
    // Crimson all through: bright where it is thin, dark where it is deep. It never turns
    // black, and only brown when it is dry.
    vec3 colour=mix(vec3(.55,.005,.118),vec3(.41,.0033,.086),inside);
    colour=mix(colour,mix(vec3(.19,.0012,.041),vec3(.20,.0013,.045),full),deep);
    colour=mix(colour,mix(vec3(.30,.050,.038),vec3(.17,.026,.024),deep),dry);
    float rough=mix(.155,.60,dry);
    // A lamp goes into it and hardly any of that light comes back, or it would be paint.
    vec3 rgb=surfaceLight(p,N,v,vec4(colour*mix(.62,.9,dry),1.),rough,0.,room.a)*left_;
    rgb=mix(crimson(rgb,colour,1.42,mix(.35,1.,left_)),rgb,.7*dry);
    // The neon in it.
    float dist=length(eye-p),wet=(1.-dry)*mix(.6,1.,inside);
    if(pond.z>.5&&abs(p.y)<.05&&face.y>.9){
        // Of a dull sky it would only turn grey, so what shines counts for more.
        vec3 seen_=min(texture2D(mirror,gl_FragCoord.xy/pond.xy+N.xz*vec2(.045,.135)).rgb,vec3(1.));
        float flat_=1.-max(v.y,0.);
        rgb+=seen_*smoothstep(.0,.30,max(seen_.r,max(seen_.g,seen_.b)))*wet*(.22+.45*flat_*flat_*flat_);
    }else if(echoEye.w>0.&&dist<9.&&wet>.1&&wide*is.y>.022){
        vec3 r=reflect(-v,N);
        vec4 look=echoLight(p+face*.012,r,rough*.4,dist);
        rgb+=look.rgb*look.a*wet*(.05+.95*pow(1.-max(dot(N,v),0.),5.))*1.2;
    }
    gl_FragColor=vec4(outputLight(throughAir(rgb,v,dist,room.a)),cover*mix(.80,.97,max(inside*.7,deep)));
}
