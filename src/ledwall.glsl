// What the big screens of the city show (ledwall.rs): people, in 160 x 240 points of light and
// in the one colour of their advertisement. Needs `weather.x` as a clock, `hash` and `calm`.
uniform sampler2DArray pictures;
float shot(vec2 uv,float layer){return texture2DArray(pictures,vec3(uv,layer)).r;}

// The brightness of one point, 0 to 1. `design` says whose screen this is.
float shown(vec2 uv,float design){
    float t=weather.x;
    // The camera creeps closer, so slowly that one only notices after a while.
    vec2 at=(uv-.5)*(.965-.03*sin(t*.09))+vec2(.5+.006*sin(t*.061),.5+.008*sin(t*.047));
    if(design<.5){
        // The man on top. He looks past everybody, blinks, and once in a while he comes close.
        float turn=fract(t/37.),near_=smoothstep(.62,.65,turn)*smoothstep(1.,.97,turn);
        float beat=fract(t*.17+.3*sin(t*.071));
        float shut=smoothstep(.0,.016,beat)*smoothstep(.052,.034,beat);
        return mix(mix(shot(at,0.),shot(at,1.),shut),shot(at,2.),near_);
    }
    if(design<1.5){
        // A woman remembers something, with her eyes shut, while a line of light reads her.
        float turn=fract(t/23.);
        float awake=smoothstep(.60,.63,turn)*smoothstep(.93,.90,turn);
        float g=mix(shot(at,4.),shot(at,3.),awake);
        float d=uv.y-1.2+1.4*fract(t*.061);
        return g*(.78+.75*step(0.,d)*smoothstep(.30,0.,d))+.5*smoothstep(.007,.002,abs(d));
    }
    if(design<2.5){
        // Somebody is being forgotten, line by line.
        float turn=fract(t/21.),gone=smoothstep(.28,.80,turn)*smoothstep(1.,.95,turn);
        float y=floor(uv.y*80.);
        at.x+=((hash(vec2(y,3.))-.5)*.7+(hash(vec2(floor(y/7.),8.))-.5))*gone*gone*.6;
        return shot(at,5.)*(1.-.8*gone*hash(vec2(y,floor(at.x*26.))));
    }
    if(design<3.5){
        // Two lives of the same man come apart and fall together again.
        float part_=.13+.12*sin(t*.11);
        return max(shot(at-vec2(part_,0.),6.),.75*shot(vec2(1.-at.x-part_,at.y),6.));
    }
    // Everybody who passes by is known. One after the other gets a frame.
    vec2 many=vec2(3.,4.),n=floor(uv*many),f=fract(uv*many);
    float k=floor(t*mix(.42,.16,calm()));
    vec2 who=floor(vec2(hash(vec2(k,1.7)),hash(vec2(k,5.3)))*many);
    float me=step(abs(n.x-who.x)+abs(n.y-who.y),.5);
    float g=shot(uv,7.);
    vec2 rim=min(f,1.-f);
    float corner=step(min(rim.x,rim.y),.035)*step(max(min(rim.x,.3),min(rim.y,.3)),.22);
    return g*(.42+.70*me)+me*corner*.9;
}
// A screen as one sees it from outside. `uv`: the place on it, 0 to 1. `facing`: 1 straight on.
vec3 screenLight(vec2 uv,float design,vec3 tint,float facing){
    vec2 grid=vec2(160.,240.);
    float t=weather.x;
    // Once in a while a few lines slip for the blink of an eye.
    float slip=(1.-calm())*step(.986,hash(vec2(floor(t*6.),9.+design)));
    uv.x+=slip*(hash(vec2(floor(uv.y*24.),floor(t*6.)))-.5)*.10;
    float many=max(fwidth(uv.x*grid.x),fwidth(uv.y*grid.y));     // points in a pixel
    vec2 cell=(floor(uv*grid)+.5)/grid;
    vec2 at=mix(cell,uv,smoothstep(.45,.9,many));
    float g=shown(at,design);
    if(many>.9){
        // From far away they run together.
        vec2 e=vec2(.28*many)/grid;
        g=.25*(shown(at+e,design)+shown(at-e,design)+shown(at+vec2(e.x,-e.y),design)+shown(at-vec2(e.x,-e.y),design));
    }
    // Panels of a metre and a bit. No two are equally old, and a few are dead.
    vec2 panel=floor(uv*vec2(10.,15.));
    float age=hash(panel+design*7.+8.);     // 8: no dead one in the middle of a face
    float gain=.86+.26*age;
    gain*=1.-step(.982,age)*(.92-.5*(1.-calm())*step(.93,hash(vec2(floor(t*5.),age))));
    // One column of points that no longer gets a signal.
    gain*=1.-.8*step(abs(floor(uv.x*grid.x)-floor(37.+90.*hash(vec2(design,2.)))),.5)*step(.5,hash(vec2(panel.y,design)));
    float l=g*g*(.75+.25*g);
    vec3 rgb=(tint*(1.05*l+.006)+vec3(1.,.96,.92)*l*l*.62)*1.12;
    // The points themselves, and the dark between them.
    vec2 f=fract(uv*grid)-.5;
    float point=smoothstep(.52,.22,length(f))*2.1;
    rgb*=mix(point,1.,smoothstep(.22,.75,many));
    // A slow band of light runs through the picture, as in every photograph of such a screen.
    rgb*=1.-.10*smoothstep(.16,.0,abs(fract(uv.y+t*.055)-.5));
    // The man on top hangs where everybody looks. At full power he would outshine the street.
    if(design<.5)gain*=.70;
    return rgb*gain*(.40+.60*facing);
}
