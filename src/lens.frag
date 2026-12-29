#version 120
uniform sampler2D frame,depthMap,glow,eye;
uniform vec3 lens;
uniform vec2 ripple;    // a shock wave runs over the picture: how far it is, how strong
#define NORMAL_LEVEL .012   // brightness of a typical place; no correction there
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
float occlusion(vec2 uv){
    vec3 center=positionAt(uv);
    vec3 normal=cross(dFdx(center),dFdy(center));
    if(center.z>-.051 || center.z< -38.) return 1.;
    normal/=max(1.e-10,length(normal));
    vec2 scale=vec2(clamp(.32*lens.y/(-2.*view.x*center.z),3.,48.))/lens.xy;
    float blocked=0.;
    for(int i=0;i<10;i++){
        float t=float(i)+.5;
        vec2 point=uv+scale*vec2(cos(t*2.4),sin(t*2.4))*(.12+.088*t);
        vec3 delta=positionAt(point)-center;
        float d=max(.001,length(delta));
        blocked+=max(0.,dot(normal,delta)/d-.09)*(1.-smoothstep(.07,.46,d));
    }
    return 1.-min(.42,blocked*.115);
}
void main(){
    vec2 uv=gl_FragCoord.xy/lens.xy;
    float d=length(uv-.5);
    float tear=sin(floor(uv.y*52.)*107.+lens.z*60.)*lens.z*.6;
    uv.x+=tear*.08;
    // The front of the wave bends light like a lens: towards the middle before it,
    // away from it behind.
    float bend=0.;
    if(ripple.y>0.){
        vec2 q=(uv-.5)*vec2(lens.x/lens.y,1.);
        float off=(length(q)-ripple.x)/.16;
        bend=off*exp(-off*off)*ripple.y;
        uv+=normalize(q+1e-5)*vec2(lens.y/lens.x,1.)*bend*.05;
    }
    vec3 rgb=texture2D(frame,uv).rgb;
    rgb.r=texture2D(frame,uv+vec2(tear*.12+.0006+bend*.006,0.)).r;
#ifndef NO_AO
    rgb*=occlusion(uv);
#endif
    rgb+=shafts(uv);
    // Glitch: smear the picture away from its centre while the camera flies.
    if(lens.z>0.){
        float pull=lens.z*.9;
        for(int i=1;i<9;i++)
            rgb+=texture2D(frame,mix(uv,vec2(.5),float(i)*pull*.09*d)).rgb;
        rgb/=9.;
    }
    // Eyes get used to the light: dark places open up a little, bright ones calm
    // down. Kept small, because the dark belongs to the player.
    float level=max(texture2D(eye,vec2(.5)).r,.002);
    rgb*=clamp(pow(NORMAL_LEVEL/level,.2),.80,1.2);
    // Halo around bright things, prepared by post.rs.
    rgb+=texture2D(glow,uv).rgb*.16;
    rgb*=1.13-.9*d*d;
    // Smooth highlight shoulder followed by the display transfer.
    rgb=rgb/(1.+rgb*.78);
    gl_FragColor=vec4(pow(max(rgb,vec3(0.)),vec3(1./2.2)),1.);
}
