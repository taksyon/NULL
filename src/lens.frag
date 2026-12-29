#version 120
uniform sampler2D frame,depthMap,glow,eye,nooks,veil;
uniform vec3 lens;
#define NORMAL_LEVEL .012   // brightness of a typical place; no correction there
#define GLOW .13             // part of the light that the lens scatters
uniform vec3 view;   // x: tangent of half the vertical field of view
// Reconstruct view-space distance with the 5 cm near plane and 250 m far plane.
vec3 positionAt(vec2 uv){
    float depth=texture2D(depthMap,uv).r;
    float t=(depth-.12)/.88;
    float z=.05/(1.-t*(1.-.05/250.));
    return vec3((uv*2.-1.)*vec2(lens.x/lens.y,1.)*view.x,-1.)*z;
}
// SHARED_TORCH
uniform sampler2DShadow torchMap;
uniform vec3 eyeAt,eyeRight,eyeUp,eyeAhead;
uniform vec3 haze;   // x: how thick the air is, more in the rain than indoors
// Haze lit by the flashlights: follow the line of sight where it runs through a
// beam, and add up what the lamp reaches there.
vec3 shafts(vec2 uv){
    if(torchAt[0].w<=0.)return vec3(0.);
    vec3 at=positionAt(uv);
    float far=min(length(at),60.);
    vec3 rd=normalize(at.x*eyeRight+at.y*eyeUp-at.z*eyeAhead);
    // A different start for every pixel hides the steps.
    float grain=fract(52.9829*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))));
    float sum=0.;
    for(int i=0;i<TORCHES;i++){
        float power=torchAt[i].w;
        if(power<=0.)break;
        vec3 w=eyeAt-torchAt[i].xyz,f=torchDir[i];
        // Within reach of the lamp...
        float b=dot(w,rd),h=b*b-dot(w,w)+TORCH_REACH*TORCH_REACH;
        if(h<=0.)continue;
        h=sqrt(h);
        float t0=max(.05,-b-h),t1=min(far,h-b);
        // ...and inside the cone around its axis.
        float c2=1./(1.+TORCH_SPREAD*TORCH_SPREAD);
        float df=dot(rd,f),wf=dot(w,f);
        float A=df*df-c2,B=df*wf-c2*b,C=wf*wf-c2*dot(w,w),D=B*B-A*C;
        if(D<=0.)continue;
        // This way of solving it stays exact for a line along the cone's side,
        // where A is nearly 0.
        float m=-(B+(B<0.?-1.:1.)*sqrt(D));
        if(abs(A)<1.e-7)A=1.e-7;
        float r1=m/A,r2=C/m,lo=min(r1,r2),hi=max(r1,r2);
        if(A<0.){t0=max(t0,lo);t1=min(t1,hi);}      // enters and leaves
        else if(df>0.)t0=max(t0,hi);                // looks along the beam
        else t1=min(t1,lo);                         // looks into the lamp
        if(t1<=t0)continue;
        float step=(t1-t0)/12.,lit=0.;
        for(int k=0;k<12;k++){
            vec3 p=eyeAt+rd*(t0+step*(float(k)+grain));
            vec3 q=torchSpace(i,p);
            if(q.z<.05)continue;
            vec2 s=q.xy/(q.z*TORCH_SPREAD);
            float beam=exp(-4.5*dot(s,s))*smoothstep(1.,.7,length(s))*(1.-q.z/TORCH_REACH)/(1.+.32*q.z*q.z);
            lit+=beam*shadow2D(torchMap,vec3((clamp(s.x,-1.,1.)*.5+.5+float(i))/float(TORCHES),s.y*.5+.5,torchDepth(max(.13,q.z-.03))*.5+.5)).r;
        }
        // Fine rain scatters light mostly onwards, so a beam that points at the
        // camera glares.
        float toward=max(0.,-df);
        sum+=lit*step*power*(.55+1.6*pow(toward,6.));
    }
    return TORCH_COLOR*sum*haze.x;
}
// How far red is shifted against the other colours, on top of the lens itself.
float fringe=0.;
// SHARED_NIGHTMARE
// SHARED_GRAVITY
// SHARED_FEED
// Light left over in corners. nooks.frag drew it at half size; of the four nearest
// values, those count that belong to the same surface as this pixel.
float occlusion(vec2 uv){
    float far=-positionAt(uv).z;
    if(far<.051)return 1.;      // the player's hands
    vec2 size=floor(lens.xy*.5),at=uv*size-.5,mid=floor(at),f=at-mid;
    float sum=0.,all=0.;
    for(int i=0;i<4;i++){
        vec2 c=vec2(mod(float(i),2.),floor(float(i)*.5));
        vec2 s=texture2D(nooks,(mid+c+.5)/size).xy;
        vec2 near=mix(1.-f,f,c);
        float w=(near.x*near.y+.02)/(.004+abs(s.y-far)/far);
        sum+=s.x*w;
        all+=w;
    }
    return sum/all;
}
// Smears and dried drops on the glass, 0 to about 1.
float smudge(vec2 uv){
    vec2 q=uv*vec2(lens.x/lens.y,1.);
    float film=.5+.5*sin(q.x*5.3+2.1*sin(q.y*3.7+1.))*sin(q.y*6.1+1.7*sin(q.x*4.3));
    vec2 at=q*7.+vec2(0.,.5*sin(q.x*3.)),cell=floor(at);
    vec3 luck=fract(sin(vec3(dot(cell,vec2(12.99,78.23)),dot(cell,vec2(39.35,11.14)),dot(cell,vec2(73.16,52.24))))*4375.5);
    float r=length(fract(at)-.3-.4*luck.xy)/(.08+.14*luck.z);
    return .35*film+(luck.z>.45?.65*smoothstep(1.,.7,r)*(.4+.6*r):0.);
}
// From light to the colours of the display, like film: dark tones as they are, bright
// ones flatten out slowly. The channels are first moved a little towards each other and
// apart again afterwards. For ordinary colours that changes nothing, but a strong red
// lamp also drives green and blue up the curve, so its core burns out to white.
vec3 develop(vec3 c){
    #define SHARE .16
    c=max(c,vec3(0.));
    c=mix(c,vec3(dot(c,vec3(.34,.40,.26))),SHARE);
    c=c*(c+.0005)/(c+.0008);        // the toe: the last trace of light goes gently
    c=min(c*1.09/(1.+.94*c),vec3(1.));
    c=(c-SHARE*dot(c,vec3(.34,.40,.26)))/(1.-SHARE);
    // Dim light looks a touch cooler, as it does to the eye.
    float l=dot(c,vec3(.25,.65,.10));
    c*=mix(vec3(.965,1.,1.06),vec3(1.),smoothstep(0.,.07,l));
    return pow(clamp(c,0.,1.),vec3(1./2.2));
}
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
#ifndef NO_AO
    // Corners miss the soft light of the room, not the beam of a lamp. So what is lit
    // strongly keeps its light, and so does steam in front of a corner.
    rgb*=mix(occlusion(uv),1.,.9*smoothstep(.05,.40,max(rgb.r,max(rgb.g,rgb.b))));
#endif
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
    rgb+=shafts(uv);
    rgb=nightmareLight(uv,rgb);
    rgb=gravityLight(uv,rgb);
    // Eyes get used to the light: dark places open up a little, bright ones calm
    // down. Kept small, because the dark belongs to the player.
    float level=max(texture2D(eye,vec2(.5)).r,.002);
    float open=clamp(pow(NORMAL_LEVEL/level,.2),.80,1.2);
    // The lens scatters part of the light around where it belongs, prepared by
    // post.rs. What the halo gains, the sharp picture loses.
    rgb=mix(rgb,halo,GLOW);
    // Dirt on the glass shows only while something bright shines into it.
    vec3 glare=texture2D(veil,uv).rgb;
    float strong=max(glare.r,max(glare.g,glare.b));
    if(strong>.12)rgb+=glare*smudge(gl_FragCoord.xy/lens.xy)*.05*smoothstep(.12,.8,strong);
    rgb*=open;
    // Less light reaches the corners of a picture.
    float fall=1.+.27*dot(off,off);
    rgb*=1.13/(fall*fall);
    // What Glitch prints over the finished picture.
    gl_FragColor=vec4(feedInk(nightmareInk(uv,develop(rgb))),1.);
}
