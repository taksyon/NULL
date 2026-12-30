// The air between the towers (cityglow.rs): rain and smoke that catch the light of screens and
// signs, of the streets far below, and the clouds that hang into it all.
// Needs haze.glsl, a clock `weather.x` and the noise `wear`.
#define GLOWS 14
uniform vec4 glowAt[GLOWS];     // where something shines, and how wide it is, squared
uniform vec4 glowTint[GLOWS];   // how much light the air around it catches. w: a screen, seen in panes
uniform vec4 streets;           // light of the streets below, and how high they lie
#ifndef SMALL
#define SMALL 0.                // how much sharper to look at the noise, in a small picture
#endif
#define CEILING 112.            // where the clouds begin
#define STEEP 14.               // metres upwards that leave a third of the light of the streets

// How much of the light gets through.
float clearAt(float far){return exp(-(.0050*far+.0035*min(far,60.)));}

// Rain falls in sheets. From far away they are what one sees of it: long veils that
// wander through the glow.
float veil(vec3 d,float far){
    float a=atan(d.x,-d.z)*.477;    // three times around is one length of the noise
    float t=weather.x;
    float wide=texture2D(wear,vec2(a+t*.0011,d.y*.10+t*.012),SMALL+1.).r;
    return 1.+smoothstep(20.,120.,far)*.9*(wide-.5);
}
// The threads in these veils, too fine for a small picture. Once around is four steps here,
// which spares an arc tangent.
float threads(vec3 d,float far){
    float a=d.x/(abs(d.x)+abs(d.z)+1e-5);
    a=d.z<0.?a:2.-a;
    return 1.+smoothstep(20.,120.,far)*.14*(texture2D(wear,vec2(a*2.25-weather.x*.002,d.y*.22+weather.x*.021),.5).b-.5);
}

// Light of the streets along `far` metres in direction d: the lower, the brighter. Followed
// along the line of sight, down to the lamps.
vec3 streetsAlong(vec3 from,vec3 d,float far){
    float down=d.y<0.?min(far,max(from.y-streets.w-3.,0.)/max(-d.y,.001)):far;
    float much=(.0070+d.y/STEEP)*down;
    much=abs(much)<.02?1.-.5*much:(1.-exp(-much))/much;
    return streets.rgb*(exp(-(from.y-streets.w)/STEEP)*down*much);
}
// The same and the halos of all signs. For things that cover a large part of the picture there
// is a faster way, below.
vec3 glowAlong(vec3 from,vec3 d,float far){
    vec3 sum=streetsAlong(from,d,far);
    // `q`: how far the line of sight passes the sign by, squared.
    for(int i=0;i<GLOWS;i++){
        vec3 w=glowAt[i].xyz-from;
        float b=dot(w,d),q=dot(w,w)-b*b+glowAt[i].w,a=far-b;
        sum+=glowTint[i].rgb*((a*inversesqrt(a*a+q)+b*inversesqrt(b*b+q))/q*clearAt(clamp(b,0.,far)));
    }
    return sum;
}
// The same for the line of sight through this very dot, looked up in the small picture that
// halos.rs has painted of the air: all light on the first `far` metres of the way.
uniform sampler2D airlight;
uniform vec4 window;            // corner of the picture, and one over its size
uniform float airPart;          // how much of each side of the small picture is in use
vec4 airLayer(float k){
    vec2 at=(gl_FragCoord.xy-window.xy)*window.zw,rim=vec2(.5/256.,.5/144.)/airPart;
    at=clamp(at,rim,1.-rim);
    return texture2D(airlight,vec2(at.x,(at.y+k)/8.)*airPart);
}
vec3 airUpTo(float far){
    float k=clamp(log2(max(far,1.)*.05)*1.1363636,0.,5.),layer=min(floor(k),4.);
    return mix(airLayer(layer).rgb,airLayer(layer+1.).rgb,k-layer)*min(far*.05,1.);
}
// The light that `far` metres of air in direction d send towards the eye.
vec3 airAlong(vec3 from,vec3 d,float far){
    return nightAir(vec3(d.x,max(d.y,-.08),d.z))*(1.-clearAt(far))+glowAlong(from,d,far);
}

// The underside of the clouds at a place `q` of the map: x how thick, y how it bulges
// towards the light of the west, both 0 to 1.
vec2 cloudAt(vec2 q,float blur){
    vec2 t=weather.x*vec2(1.9,.55);
    float big=texture2D(wear,(q+t)/1500.,blur).r;
    vec2 at=(q+t*1.7)/520.+big*.23;
    float a=texture2D(wear,at,blur).r;
    float b=texture2D(wear,at+vec2(.022,.009),blur).r;
    float fine=texture2D(wear,(q+t*2.6)/170.-big*.3,blur+.6).r;
    float thick=smoothstep(.30,.70,big*.50+a*.34+fine*.16);
    return vec2(thick,clamp(.5+(a-b)*3.4+(fine-.5)*.35,0.,1.));
}
// The sky in direction d: haze near the horizon, clouds above it.
vec3 skyAlong(vec3 from,vec3 d){
    float up=max(d.y,0.);
    float far=(CEILING-from.y)/(up+.045);           // the layer bends down to the horizon
    vec2 q=from.xz+d.xz*far;
    vec2 c=cloudAt(q,SMALL+1.2/(up+.35));
    // What shines on them from below: the district they hang over, and patches of it.
    float east=smoothstep(-900.,900.,q.x-.36*q.y);
    float patch_=texture2D(wear,q/5200.+vec2(.31,.77),SMALL+1.).r;
    vec3 lit=1.9*mix(vec3(.034,.0165,.0235),vec3(.0125,.0215,.0265),east);
    lit=mix(lit,1.9*vec3(.040,.0235,.0135),smoothstep(.50,.66,patch_)*.75);
    lit*=.30+1.15*smoothstep(.36,.66,patch_*.55+c.x*.45);
    vec3 cloud=lit*(.30+.85*c.x)*(.42+1.15*c.y);
    // Big signs reach them too: their colour, on whatever hangs above.
    for(int i=0;i<5;i++){
        vec2 w=glowAt[i].xz-q;
        cloud+=glowTint[i].rgb*(.55+c.y)*c.x*(1.1/(3200.+dot(w,w)));
    }
    // Lightning lights them from inside, most of all around the bolt.
    float strike=stormFrom(d);
    cloud+=stormLight()*strike*strike*(.06+1.1*c.x*c.x*(.35+c.y))*1.7;
    float clear_=exp(-far*.0021);
    return mix(nightAir(vec3(d.x,max(d.y,-.08),d.z)),cloud,clear_*smoothstep(-.02,.10,d.y));
}
