#version 120
// From the finished scene to what the eye sees: exposure, glow, haze, a dirty visor, the
// pictures of Glitch, Impulse and cameras (inserted below), and colours like film.
uniform sampler2D frame,depthMap,glow,eye,veil;
uniform vec3 lens;
#define NORMAL_LEVEL .012   // brightness of a typical place; no correction there
#define GLOW .075            // part of the light of bright things that the lens scatters
uniform vec3 view;   // x: tangent of half the vertical field of view
// Reconstruct view-space distance with the 5 cm near plane and 250 m far plane.
vec3 positionAt(vec2 uv){
    float depth=texture2D(depthMap,uv).r;
    float t=(depth-.12)/.88;
    float z=.05/(1.-t*(1.-.05/250.));
    return vec3((uv*2.-1.)*vec2(lens.x/lens.y,1.)*view.x,-1.)*z;
}
uniform vec3 eyeAt,eyeRight,eyeUp,eyeAhead;
// How far red is shifted against the other colours, on top of the lens itself.
float fringe=0.;
// The scene as light, for Glitch, which looks for edges and bright places in it. In low quality
// the picture is finished colours: this is roughly the light they were made of.
#ifdef NM_LOW
vec4 lensFrame(vec2 uv){vec4 c=texture2D(frame,uv);return vec4(pow(c.rgb,vec3(2.2))*.25,c.a);}
#else
vec4 lensFrame(vec2 uv){return texture2D(frame,uv);}
#endif
// SHARED_NIGHTMARE
// SHARED_GRAVITY
// SHARED_GORE
// SHARED_FEED
// Smears and dried drops on the glass, 0 to about 1.
float smudge(vec2 uv){
    vec2 q=uv*vec2(lens.x/lens.y,1.);
    float film=.5+.5*sin(q.x*5.3+2.1*sin(q.y*3.7+1.))*sin(q.y*6.1+1.7*sin(q.x*4.3));
    vec2 at=q*7.+vec2(0.,.5*sin(q.x*3.)),cell=floor(at);
    vec3 luck=fract(sin(vec3(dot(cell,vec2(12.99,78.23)),dot(cell,vec2(39.35,11.14)),dot(cell,vec2(73.16,52.24))))*4375.5);
    float r=length(fract(at)-.3-.4*luck.xy)/(.08+.14*luck.z);
    return .45*film+(luck.z>.55?.55*smoothstep(1.,.45,r)*(.4+.6*r):0.);
}
// From light to the colours of the display, like film. Its curve has the shape of an S: the
// last trace of light sinks into black, what is lit stands out more than it does to the bare
// eye, and bright things flatten out slowly instead of ending in a white patch.
// The channels are first moved a little towards each other and apart again afterwards. For
// ordinary colours that changes nothing, but a strong red lamp also drives green and blue up
// the curve, so its core burns out to white.
vec3 develop(vec3 c){
    #define SHARE .16
    #define MIDDLE .022     // this brightness stays as it is
    #define CONTRAST .17
    #define BLACK .0004     // and around this one the last light is lost
    c=max(c,vec3(0.));
    float light=dot(c,vec3(.34,.40,.26));
    c=mix(c,vec3(light),SHARE);
    c*=clamp(pow(light/MIDDLE,CONTRAST),.2,1.75)*(1.-.30*smoothstep(.30,1.6,light))
        *(light+.00015)/(light+BLACK);
    c=min(c*1.09/(1.+.94*c),vec3(1.));
    c=(c-SHARE*dot(c,vec3(.34,.40,.26)))/(1.-SHARE);
    // Dim light looks a touch cooler, as it does to the eye.
    float l=dot(c,vec3(.25,.65,.10));
    c*=mix(vec3(.965,1.,1.06),vec3(1.),smoothstep(0.,.07,l));
    return pow(clamp(c,0.,1.),vec3(1./2.2));
}
#ifdef NM_LOW
// Low quality has no lens. While a Glitch is on, this runs over its finished picture
// (lowrift.rs): the colours are those of the display already, so nothing but Glitch touches them.
void main(){
    vec2 uv=nightmareBend(gl_FragCoord.xy/lens.xy);
    vec3 rgb=texture2D(frame,uv).rgb;
    rgb.r=texture2D(frame,uv+vec2(fringe,0.)).r;
    gl_FragColor=vec4(nightmareInk(uv,rgb),1.);
}
#else
void main(){
    vec2 uv=gl_FragCoord.xy/lens.xy;
    vec2 off=(uv-.5)*vec2(lens.x/lens.y,1.);
    // Glitch and Impulse decide where in the picture this pixel looks.
    uv=nightmareBend(uv);
    uv=gravityBend(uv);
    uv=feedBend(uv);
    // Glass bends red and blue differently, only towards the corners.
    vec2 split=(uv-.5)*dot(off,off)*.0004;
    vec3 rgb=texture2D(frame,uv).rgb;
    rgb.r=texture2D(frame,uv+split+vec2(fringe,0.)).r;
    rgb.b=texture2D(frame,uv-split).b;
    rgb=goreInEyes(goreStreaks(uv,rgb));
    // Where Glitch shows the bare data of the world, light and lamps make no difference.
    if(nightmareBare()){gl_FragColor=vec4(feedInk(nightmareInk(uv,develop(rgb*1.1))),0.);return;}
    // Lamps and tubes are hotter than they were painted, so film burns out in them:
    // most in the middle, where light surrounds them on all sides, less at the rim.
    vec3 halo=texture2D(glow,uv).rgb;
    float peak=max(rgb.r,max(rgb.g,rgb.b)),around=max(halo.r,max(halo.g,halo.b));
    float hot=smoothstep(1.1,3.2,peak)*smoothstep(.35,2.2,around/(peak+.01));
    // Painted light strips are one flat colour. Looking a few pixels around tells the
    // middle of a strip from its rim, which keeps the full colour.
    if(peak>.8){
        vec2 ring=vec2(lens.y/lens.x,1.)*.0036;
        float inside=0.;
        for(int i=0;i<8;i++){
            float a=float(i)*.7853982;
            vec3 c=texture2D(frame,uv+vec2(cos(a),sin(a))*ring).rgb;
            inside+=smoothstep(.55,.9,max(c.r,max(c.g,c.b))/peak);
        }
        // Only strong colours: a wet floor or a white shirt in the light is no lamp.
        float low=min(rgb.r,min(rgb.g,rgb.b));
        hot=max(hot,smoothstep(.25,.95,inside/8.)*smoothstep(.8,1.5,peak)*smoothstep(.3,.65,1.-low/peak));
    }
    rgb*=1.+3.2*hot;
    rgb=nightmareLight(uv,rgb);
    rgb=gravityLight(uv,rgb);
    // Eyes get used to the light: dark places open up a little, bright ones calm
    // down. Kept small, because the dark belongs to the player.
    float level=max(texture2D(eye,vec2(.5)).r,.002);
    float open=clamp(pow(NORMAL_LEVEL/level,.2),.80,1.2);
    // The lens scatters part of the light around where it belongs (post.rs).
    rgb+=halo*GLOW;
    // Dirt on the glass shows only while something bright shines into it.
    vec3 glare=texture2D(veil,uv).rgb;
    float strong=max(glare.r,max(glare.g,glare.b));
    if(strong>.12)rgb+=glare*smudge(gl_FragCoord.xy/lens.xy)*.028*smoothstep(.12,.8,strong);
    rgb*=open;
    // Less light reaches the corners of a picture.
    float fall=1.+.27*dot(off,off);
    rgb*=1.115/(fall*fall);
    // What Glitch prints over the finished picture.
    gl_FragColor=vec4(feedInk(nightmareInk(uv,develop(rgb))),texture2D(frame,uv).a);
}
#endif
