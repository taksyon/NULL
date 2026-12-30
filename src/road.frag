#version 120
// The ground outside: photographed asphalt, slabs and iron lids, what weather and traffic
// did to them, and a film of water that mirrors the street.
//
// Wet asphalt is nearly black. Water fills the gaps between the stones, light gets lost in
// them, and what is left to see is the mirror picture, broken up by every stone that still
// sticks out. So the order is: the photograph, paint and dirt on it, how high the water
// stands (paving.rs knows the ground, the photograph knows the stones), then the light.
#extension GL_EXT_texture_array : require
#define BAKED
#define GLOSSY              // a puddle mirrors a lamp as a small spot
#define OWN_MIRROR max(screen.z,.5)    // the sky comes out of the mirror picture, not from surfaceLight()
uniform vec3 eye,screen,weather;
// SHARED_LIGHT
varying vec3 p;
varying vec4 col,rim;
varying vec2 tag,turn,spot;
uniform sampler2D wear;                   // clouds of dirt, repeating
uniform sampler2DArray ground,finish;     // the photographs
uniform sampler2D worn,drench;            // every place as it was surveyed
uniform sampler2D mirror,streakA,streakB,streakC;  // what the road mirrors, sharp and in three streaks (puddle.rs)
const vec2 CORNER=vec2(-32.,-74.),AREA=vec2(64.,100.);
float hash(vec2 q){vec3 t=fract(vec3(q.xyx)*.1031);t+=dot(t,t.yzx+33.33);return fract((t.x+t.y)*t.z);}

// Light mirrored by the road. `slope` is how far the film of water leans, `water` 1 in a
// puddle and 0 on bare wet stones.
vec3 mirrored(vec2 at,vec2 slope,vec3 v,float dist,float water,float rough){
    vec4 near_=texture2D(streakA,at);
    // Things that touch the road are mirrored sharply right where they touch it.
    float s=near_.a<0.?60.:near_.a;
    float share=s/(s+dist);
    float sigma=mix(.05+.13*rough,.012,water);
    // Fresnel's law, averaged over all the ways the stones lean (Bruneton, 2010).
    float amount=.018+.98*pow(1.-clamp(v.y,0.,1.),5.*exp(-2.69*sigma))/(1.+22.7*pow(sigma,1.5));
    // Leaning towards the eye moves the image a long way up or down, leaning sideways
    // hardly at all.
    vec2 off=slope*vec2(.35*v.y+.02,.55)*share;
    // How long the streak is, in steps of the three pictures.
    float long_=clamp(log2(max(sigma*share*2.*screen.y*.9/12.,.01))*.5,-1.,2.);
    vec3 sharp=vec3(0.),rgb;
    if(long_<0.||water>.01)sharp=texture2D(mirror,at+off*.5).rgb;
    if(long_>1.)rgb=mix(texture2D(streakB,at+off).rgb,texture2D(streakC,at+off).rgb,long_-1.);
    else{
        vec3 a=texture2D(streakA,at+off*.7).rgb;
        rgb=long_<0.?mix(sharp,a,long_+1.):mix(a,texture2D(streakB,at+off).rgb,long_);
    }
    return mix(rgb,sharp,water*.8)*amount;
}

// Rings of raindrops: a few centimetres wide, gone within a quarter of a second. Every
// drop falls somewhere else, two layers of them overlap, and most of the time a spot has
// none, so no pattern shows.
vec2 rings(vec2 at){
    vec2 lean=vec2(0.);
    for(int i=0;i<2;i++){
        vec2 q=mat2(.8,.6,-.6,.8)*at*(i==0?5.3:7.9)+float(i)*3.7;
        vec2 cell=floor(q);
        float seed=hash(cell+float(i)*31.);
        float t=weather.x*(1.1+.9*seed)+seed*7.;
        float age=fract(t)*3.4;
        if(age>1.)continue;
        vec2 luck=vec2(hash(cell+floor(t)*7.),hash(cell+floor(t)*3.+50.));
        if(luck.x+luck.y>1.25)continue;
        // In metres. The ring stays inside its cell.
        vec2 offset=(fract(q)-.32-.36*luck)/(i==0?5.3:7.9);
        float radius=length(offset);
        float size=(.016+.022*seed)*(1.-(1.-age)*(1.-age));
        float wave=(radius-size)/.0042;
        lean+=offset/max(.002,radius)*sin(wave*2.2)*exp(-wave*wave*.55)*(1.-age)*(1.-age);
    }
    return lean;
}

// How many metres one photograph covers.
float reach(float kind){
    return kind<.5?1.9:kind<1.5?2.6:kind<2.5?1.4:kind<3.5?1.75:kind<4.5?2.4:1.1;
}

void main(){
    lookUp(spot);
    vec3 v=eye-p;
    float dist=length(v);
    v/=dist;
    vec2 at=(p.xz-CORNER)/AREA;
    vec4 place=texture2D(worn,at),damp=texture2D(drench,at);
    if(p.x>32.){place=vec4(.6,0.,0.,.2);damp=vec4(1.,0.,0.,0.);}
    vec4 dust=texture2D(wear,p.xz*.083),fine=texture2D(wear,p.xz*.47);
    float kind=tag.x;
    bool lid=kind>99.5;
    bool paper=kind>107.5;                 // no iron, only litter
    vec4 c,f;
    float there=1.;
    if(lid){
        float n=floor(kind-99.5);     // a hair above or below 100 is still 100
        vec2 uv=(clamp(rim.xy,.004,.996)+vec2(mod(n,2.),mod(floor(n*.5),2.)))*.5;
        float page=6.+floor(n*.25);
        c=texture2DArray(ground,vec3(uv,page));
        f=texture2DArray(finish,vec3(uv,page));
        // No `discard`: that would slow down every other piece of the road (paving.rs).
        there=smoothstep(.25,.75,c.a);
        c.a=.75;
    }else{
        vec2 uv=vec2(dot(p.xz,turn),dot(p.xz,vec2(-turn.y,turn.x)))/reach(kind)+tag.y*vec2(.37,.71);
        c=texture2DArray(ground,vec3(uv,kind));
        f=texture2DArray(finish,vec3(uv,kind));
        if(kind<2.5){
            // Two pieces of the same photograph, one turned and larger, take turns. Nobody
            // sees it repeat that way.
            vec2 again=mat2(.8,.6,-.6,.8)*uv*.71+.43;
            float other=smoothstep(.40,.56,dust.r+.25*(c.a-.5));
            c=mix(c,texture2DArray(ground,vec3(again,kind)),other);
            f=mix(f,texture2DArray(finish,vec3(again,kind)),other);
        }
    }
    bool asphalt=!lid&&kind<2.5;
    float stones=c.a,metal=f.b*float(lid);
    vec2 lean=f.ag*2.-1.;
    // Rows of a photograph run down, the green of a normal map points up.
    vec2 slope=turn*lean.x-vec2(-turn.y,turn.x)*lean.y;
    vec3 base=linearColor(c.rgb)*(lid?col.rgb:col.rgb*col.rgb);
    base=mix(vec3(dot(base,vec3(.3,.5,.2))),base,kind>2.5&&!lid?.45:.7);
    base*=.72+.56*dust.r;
    float rough=f.r;

    // Paint sits on top of the stones. Tyres and winters take it off those that stick out.
    float ink=smoothstep(.47,.53,place.g+.05-.30*smoothstep(.42,.86,stones+.35*(dust.g-.5))-.55*smoothstep(.56,.70,fine.r+.25*(stones-.5)));
    if(lid||kind>2.5)ink=0.;
    if(ink>0.){
        base=mix(base,(col.a>.5?vec3(.42,.22,.035):vec3(.42,.42,.39))*(.6+.5*fine.g),ink*.88);
        rough=mix(rough,.55,ink);
        slope*=1.-.55*ink;
    }
    // Cracks, and the tar around every patch.
    float crack=lid?0.:smoothstep(.84,.95,place.b+.16*(fine.a-.5));
    float cut=lid?1.:min(min(rim.x,rim.y),min(rim.z,rim.w));
    float tar=lid||cut>40.?0.:1.-smoothstep(.018,.03,abs(cut-.012+.03*(fine.r-.5)));
    base*=(1.-.72*crack)*(1.-.8*tar);
    rough=mix(rough,.42,tar);
    slope*=1.-.7*tar;
    // Dirt gathers at the foot of walls. Tyres polish, and rub their black into the stones.
    float dirt=clamp(place.a*(.55+.9*fine.r),0.,1.);
    base*=mix(vec3(1.),vec3(.34,.31,.27),dirt);
    base*=1.-.3*damp.g*float(asphalt);

    // Water. A few stones stand out of the edge of every puddle.
    float soaked=damp.r;
    float depth=(.5-place.r)*.085-(stones-.5)*.006-(fine.r-.5)*.004;
    if(paper)depth-=.006;
    else if(lid)depth-=.009-.016*smoothstep(.10,.02,dot(c.rgb,vec3(.33)));      // iron stands higher than the road, only its holes are full
    // Its shore is a hand's breadth wide. Where still water began from one stone to the next, the glow of a lamp
    // on the wet road ended there as if cut with scissors.
    float water=smoothstep(-.0030,.0062,depth)*smoothstep(.3,.6,soaked);
    float film=soaked*mix(.28,.85,smoothstep(-.014,0.,depth));
    base*=mix(vec3(1.),asphalt?vec3(.52,.53,.56):vec3(.68,.68,.70),soaked);
    base*=1.-.45*water;
    slope*=mix(1.15,.5,film)*(1.-water);
    rough=mix(clamp(rough,.35,1.),mix(.40,.26,film),smoothstep(.1,.7,soaked));
    rough=mix(rough,.05,water);
    float live=water*(1.-smoothstep(3.,9.,dist));
    if(live>.01)slope+=rings(p.xz)*live*.28;
    vec3 N=normalize(vec3(slope.x,1.,slope.y));

    // Lamps are in the mirror picture as well, and a puddle needs them only once. What is left
    // is the ground below the water, which takes light like any other.
    bool twice=screen.z>.5;
    vec3 rgb=surfaceLight(p,N,v,vec4(base,1.),twice?mix(rough,1.,water):rough,metal);
    if(twice){
        rgb*=1.-.62*water;
        vec3 image=mirrored(gl_FragCoord.xy/screen.xy,N.xz,v,dist,water,rough)*mix(.22,1.,soaked)*(1.+1.6*metal);
        // A thin skin of oil. Its colours come from how thick it is.
        float skin=damp.b*water*smoothstep(.2,.5,dust.a);
        if(skin>.01)image*=mix(vec3(1.),.35+1.3*(.5+.5*cos(6.283*(vec3(1.,1.24,1.5)*(1.4+2.6*fine.r+1.1*dust.g)))),skin*.8);
        rgb+=image*(1.-.6*crack);
    }
    gl_FragColor=vec4(outputLight(throughAir(rgb,v,dist,0.)),there);
}
