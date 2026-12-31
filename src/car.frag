#version 120
#extension GL_EXT_texture_array : require
#extension GL_ARB_shader_texture_lod : enable
// Wet paint, window glass, lamp lenses and rust: everything on wheels, drawn by garage.rs.
//
// What makes a car look real at night is not its colour but what it mirrors. `surround` is a
// picture of the street around it. The rest is water: drops that stand on everything flat,
// drops that run down everything steep, and a film over what used to be dull.
varying vec3 p,n;     // world position and normal
varying vec3 local;   // in the vehicle's own axes, 0 at the ground
varying vec3 own;     // the normal in those axes
varying vec3 uv;      // place on the picture, and which picture
uniform vec3 eye;
uniform vec4 bulk;    // width, height and depth, and how dark its shadow is
uniform float layer_; // 1 the windows, 2 the shadow on the ground. With SOLID only what is solid
uniform vec3 dye;     // what the paint is mixed with
uniform float blink;  // 1 while its signals are on
uniform vec2 rain;    // how much of it falls here, and the time in seconds
uniform vec3 cabinAt,cabinHalf; // the room behind the windows, half size 0 if there is none
uniform vec3 heart,boxLow,boxHigh; // where the picture around was taken, and the walls it shows
uniform float ready;  // 1 if there is such a picture
uniform samplerCube surround;
uniform sampler2D wear;
uniform sampler2DArray bigColour,bigFinish;
#define GLOSSY
#define OWN_MIRROR ready
// SHARED_LIGHT
float dice(vec2 q){return fract(sin(dot(q,vec2(127.1,311.7)))*43758.5453);}
// The street in direction `r`, blurred as far as the surface is rough. The walls are only a
// few metres away, so every spot on the car sees them from a different side.
vec3 mirrored(vec3 at,vec3 r,float rough){
    vec3 to=max((boxHigh-at)/r,(boxLow-at)/r);
    vec3 d=at+r*min(to.x,min(to.y,to.z))-heart;
    float blur=clamp(log2(max(rough*rough*230.,1.)),0.,6.5);
    vec3 rgb=textureCubeLod(surround,d,blur).rgb;
    return rgb.r+rgb.g+rgb.b<400.?rgb:vec3(0.);
}
// Drops that stand on a smooth surface: their slope, and where they are.
vec3 beads(vec2 at,float size){
    vec2 cell=floor(at/size),f=at/size-cell-.5;
    float h=dice(cell);
    if(h<.22)return vec3(0.);
    float r=.12+.30*h*h;
    vec2 d=f-(vec2(dice(cell+7.3),dice(cell+3.1))-.5)*(.9-2.*r);
    // Not quite round.
    d.x*=.8+.4*dice(cell+5.);
    float q=dot(d,d)/(r*r);
    if(q>=1.)return vec3(0.);
    return vec3(d/r*(.35+.75*q),1.);
}
// Drops that run down and leave a track.
vec3 runs(vec2 at,float t){
    float lane=floor(at.x/.032),h=dice(vec2(lane,3.));
    float x=at.x/.032-lane-.5-(h-.5)*.5-.10*sin(at.y*21.+h*40.)-.05*sin(at.y*57.+h*9.);
    float way=fract(at.y*.9+t*(.015+.07*h)+h*7.);   // 0 at the drop, 1 far above it
    float wide=way<.035?.26:.10*(1.-way);
    float q=abs(x)/wide;
    if(q>=1.||h<.35)return vec3(0.);
    return vec3(sign(x)*q*.8,way<.035?-.5:0.,way<.035?1.:.55*(1.-way));
}
void main(){
#ifndef SOLID
    if(layer_>1.5){
        // Nearly black underneath, gone a hand's width outside. Without it a car floats.
        vec2 d=abs(local.xz)-bulk.xz*.5*vec2(.92,.95);
        float out_=length(max(d,0.))+min(max(d.x,d.y),0.);
        float a=bulk.w*(1.-smoothstep(-.42*min(1.,bulk.x),.24*min(1.,bulk.x),out_));
        if(a<.01)discard;
        gl_FragColor=vec4(0.,0.,0.,a);
        return;
    }
#endif
    vec3 at=vec3(uv.xy,floor(uv.z+.5));
    vec4 base=texture2DArray(bigColour,at),skin=texture2DArray(bigFinish,at);
    vec2 wide=fwidth(uv.xy)*1024.;
    bool soft=max(wide.x,wide.y)>3.;
#ifdef SOLID
    // Whatever is not solid was left out when the distances were drawn. A shader that cuts
    // holes itself would have to work for everything that is hidden, too.
    const bool window=false;
#else
    bool window=base.a>.35&&base.a<.65;
    if(!window)discard;
#endif
    float lens=1.-smoothstep(.12,.34,base.a);
    vec3 N=normalize(n),v=normalize(eye-p);
    if(!gl_FrontFacing)N=-N;
    // Recover the tangent basis from the picture coordinates (see prop.frag).
    vec3 dx=dFdx(p),dy=dFdy(p);
    vec2 sx=dFdx(uv.xy),sy=dFdy(uv.xy);
    float det=sx.x*sy.y-sy.x*sx.y;
    vec3 t=dx*sy.y-dy*sx.y;
    if(abs(det)>1.e-13&&dot(t,t)>1.e-17){
        vec3 T=normalize(t-N*dot(N,t))*sign(det);
        vec3 B=normalize(cross(N,T));
        if(dot(B,(dy*sx.x-dx*sy.x)*sign(det))>0.)B=-B;
        vec2 slope=skin.ag*2.-1.;
        N=normalize(T*slope.x+B*slope.y+N*sqrt(max(.01,1.-dot(slope,slope))));
    }
    float rough=skin.r,metal=skin.b;
    // Varnish over paint has its own number among the metals (tools/vehicles.py).
    float paint=smoothstep(.33,.41,metal)*(1.-smoothstep(.52,.62,metal))*(1.-lens);
    if(paint>.01){
        base.rgb*=mix(vec3(1.),dye,paint);
        metal=mix(metal,0.,paint);
    }
    // Years of road dirt: up from the wheels, and in runs down from every edge.
    vec2 side=abs(own.x)>.6?local.zy:local.xy;
    vec4 cloud=texture2D(wear,(own.y>.6?local.xz:side)*.37+.21);
    vec4 grain=texture2D(wear,side*vec2(2.3,.35)+.6);
    float mud=smoothstep(.62,.12,local.y+.34*(cloud.r-.5)+.16*(grain.g-.5));
    float film=.30*smoothstep(.42,.66,grain.r*.6+cloud.g*.4)*(1.-smoothstep(.55,.9,own.y));
    float dirt=clamp(mud*.72+film,0.,.85)*(1.-.6*lens);
    base.rgb=mix(base.rgb,vec3(.135,.118,.100)*(.7+.6*cloud.b),dirt);
    rough=mix(rough,.62,dirt);
    // Rain. Paint and glass carry drops, everything else only gets darker and smoother.
    float smooth_=clamp(paint+lens+(window?1.:0.),0.,1.)*(1.-dirt);
    float fallen=rain.x*smoothstep(-.15,.25,own.y+.18);
    vec2 flat_=own.y>.42?local.xz:(abs(own.x)>abs(own.z)?local.zy:local.xy);
    float px=length(fwidth(flat_));
    float wet=rain.x*(own.y>.42?1.:.72);
    vec3 drops=vec3(0.);
    if(rain.x>.01&&px<.010){
        if(own.y>.42)drops=beads(flat_,.017)*(1.-smoothstep(.004,.009,px))+beads(flat_+3.7,.0075)*(1.-smoothstep(.0015,.0035,px));
        else drops=runs(flat_,rain.y)*(1.-smoothstep(.003,.008,px))+.8*beads(flat_,.0085)*(1.-smoothstep(.0018,.004,px));
        drops*=rain.x*smooth_;
        vec3 U=normalize(cross(N,vec3(.31,.02,.95))),W=cross(U,N);
        N=normalize(N+(U*drops.x+W*drops.y)*.62);
    }
    // Drops too small to be seen one by one still blur the picture.
    rough=mix(rough,.20,smooth_*wet*smoothstep(.002,.009,px)*.75);
    float soak=(1.-smooth_)*fallen;
    base.rgb*=1.-.38*soak;
    rough=mix(rough,.24,soak*.75*(own.y>.5?1.:.45));
    rough=mix(rough,.10,min(1.,drops.z)*.8);
    // Bumps too small for a pixel widen the highlight instead of sparkling.
    vec3 nx=dFdx(N),ny=dFdy(N);
    rough=sqrt(sqrt(min(1.,rough*rough*rough*rough+min(.16,.28*(dot(nx,nx)+dot(ny,ny))))));
    // Little light gets into the cabin: everything in its middle, and whatever faces it.
    float inside=0.;
    if(cabinHalf.x>0.){
        vec3 q=(local-cabinAt)/cabinHalf;
        float deep=1.-smoothstep(.80,.92,max(abs(q.x),max(abs(q.y),abs(q.z))));
        float edge=1.-smoothstep(1.02,1.10,max(abs(q.x),max(abs(q.y),abs(q.z))));
        inside=max(deep,edge*smoothstep(.05,-.25,dot(own*(gl_FrontFacing?1.:-1.),q)));
    }
    float ndv=max(0.,dot(N,v));
    vec3 r=reflect(-v,N);
    // Low down, the road and the car itself are in the way of the light.
    float open_=mix(.34,1.,smoothstep(-.05,.42,local.y));
    if(window){
        // Glass: dirt where the wipers do not reach, a dark tint, and the street in it.
        float soil=clamp(smoothstep(.10,.24,dot(base.rgb,vec3(.4,.4,.2)))*.55+dirt*.5+.07,0.,.8);
        vec3 rgb=surfaceLight(p,N,v,vec4(base.rgb*soil,1.),max(.13,rough*.5*soil+.10),0.);
        float F=.045+.955*pow(1.-ndv,5.);
        if(ready>0.)rgb+=mirrored(p,r,.10+.35*soil)*F;
        float cover=clamp(.42+.5*soil+F,0.,1.);
        rgb*=open_;
        gl_FragColor=vec4(outputLight(throughAir(rgb/cover,v,length(eye-p),room.a))*cover,cover);
        return;
    }
    if(lens>.5){
        // Ribbed plastic in front of a small mirror: it answers to light from where one stands.
        float rib=sin(local.y*520.)*(1.-smoothstep(.002,.006,px));
        N=normalize(N+vec3(0.,.22*rib,0.));
        rough=.16;
        base.rgb*=.62+.55*pow(ndv,5.);
    }
    vec3 rgb=surfaceLight(p,N,v,vec4(base.rgb,1.),rough,metal);
    if(ready>0.){
        vec3 f0=mix(vec3(.02+.03*max(paint,lens)),linearColor(base.rgb),metal);
        vec3 F=f0+(max(vec3(1.-rough),f0)-f0)*pow(1.-ndv,5.);
        rgb+=mirrored(p,r,rough)*F*(1.-.5*rough);
    }
    rgb*=open_*mix(1.,.20,inside);
    if(blink>1.5){
        // Somebody waits in it with the engine running: the lamp in the cabin's roof is on, the lamps
        // outside glow at half power. Nothing of it flickers.
        rgb+=inside*(linearColor(base.rgb)+.03)*vec3(1.7,1.15,.6)*smoothstep(.52,.80,local.y);
        float red=step(.25,base.r-base.g);
        if(lens>.5)rgb+=mix(vec3(.9,.82,.66),vec3(1.5,.05,.02),red)*(.5+.5*pow(ndv,2.));
    }else if(lens>.5&&blink>0.){
        // Only the amber ones blink. The bulb sits behind the middle of the lens.
        float tone=base.g/max(base.r,.001);
        float amber=step(.30,base.r-base.b)*smoothstep(.28,.40,tone)*(1.-smoothstep(.78,.90,tone));
        rgb+=blink*amber*vec3(3.4,1.15,.10)*(.7+.5*pow(ndv,2.));
    }
    gl_FragColor=vec4(outputLight(throughAir(rgb,v,length(eye-p),room.a)),1.);
}
