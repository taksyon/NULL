// How things look that give off light themselves: the glass of lamps, and strips of light.
// Part of hall.frag.
#define GLASS 1.35          // metres from the middle of a lamp to the farthest part of its glass
// A lamp knows how strong it is when it burns (fixtures.rs). The light that belongs to it says
// how strong it is right now: 1, less while a tube flickers, 0 once it has been shot out.
float burning(vec3 at,float full){
    // An emergency light has a battery and does it the other way round (`SPARE` in fixtures.rs).
    if(full>500.)return 1.-power.x;
    float near=GLASS*GLASS,live=power.x;
    for(int i=0;i<LAMPS;i++){
        if(lampAt[i].w<=0.)break;
        vec3 d=lampAt[i].xyz-at;
        float far=dot(d,d);
        if(far<near){
            near=far;
            live=max(lampColor[i].r,max(lampColor[i].g,lampColor[i].b))/full;
        }
    }
    return live;
}
// Something round: a tube, a bulb, a knob. Along its middle one looks through most of the gas,
// and there it is so bright that film shows it nearly white. Its colour is at the rim.
vec3 tubeLight(vec3 light,vec3 N){
    float face=clamp(dot(N,normalize(eye-p)),0.,1.);
    float heart=face*face*face;
    return light*(.32+.80*face)+vec3(max(light.r,max(light.g,light.b)))*.34*heart*heart;
}
// The light bar in a door shines on the door itself: into the slot it sits in, on the lips of
// the steel sheets and a hand's breadth over them. Middle of the bar and half its length, along
// x or, if that is below zero, along z.
uniform vec4 doorBar;
uniform vec3 doorLight;
vec3 besideBar(vec3 N){
    vec3 to=doorBar.xyz-p;
    vec3 way=doorBar.w>0.?vec3(1.,0.,0.):vec3(0.,0.,1.);
    float long_=abs(doorBar.w);
    to+=way*clamp(-dot(to,way),-long_,long_);
    return doorLight*max(0.,dot(N,to))/(dot(to,to)+.0004);
}
// A strip of light is a rail of aluminium with diodes in it and a frosted cover on top, sold
// by the metre. So it is brightest along its middle, has a metal rim and a joint after every
// metre. Some lengths are older than others, and a few have given up.
vec3 strip(vec3 light,vec3 N){
    vec2 wide=vec2(rim.x+rim.y,rim.z+rim.w);
    bool first=wide.x<wide.y;
    float across=min(wide.x,wide.y);
    if(across>90.)return tubeLight(light,N);
    if(across>.16)return light;     // a sign, a screen
    if(max(wide.x,wide.y)<.45){
        // A button or a small lamp on something: a lens in a frame, with the light behind it.
        vec2 side=2.*vec2(min(rim.x,rim.y),min(rim.z,rim.w))/max(wide,vec2(.001));
        float in_=min(side.x,side.y),fuzzy=max(fwidth(in_),.02);
        return light*mix(.05,.30+1.0*side.x*side.y,smoothstep(.16-fuzzy,.16+fuzzy,in_));
    }
    float e=(first?min(rim.x,rim.y):min(rim.z,rim.w))/(.5*across);
    float soft=max(fwidth(e),.02);
    float cover=smoothstep(.20-soft,.20+soft,e);
    // The axes of a face are in the order that Builder::sides uses (fittings.rs).
    float s=dot(p,abs(first?N.yzx:N.zxy))/1.07;
    float joint=smoothstep(0.,.0035+fwidth(s),abs(fract(s)-.5)*-1.+.5);
    float luck=hash(vec2(floor(s),floor(dot(p,vec3(.71,1.3,.53))*.6)));
    float age=luck<.045?.02:luck<.12?.38:.86+.2*fract(luck*17.);
    float mid=1.-(1.-e)*(1.-e);
    return light*mix(.03,(.45+1.05*mid)*mix(.35,1.,joint)*age,cover);
}
