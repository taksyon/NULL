#version 120
// What lies between the camera and the walls: gloom in corners, and haze in the beams of
// flashlights. Both follow the edges of things, so they belong into the picture before
// steady.frag averages it.
uniform sampler2D frame,depthMap,nooks,murk;
uniform vec3 lens;   // size of the picture
uniform vec3 view;   // x: tangent of half the vertical field of view, y: new in every picture, 0..1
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
    // A different start for every pixel hides the steps, and another one in the next picture.
    float grain=fract(52.9829*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715)))+view.y);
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
        // camera glares. Less so from close by: in a fight one has to see who is
        // behind the lamp.
        float toward=max(0.,-df);
        float close=smoothstep(.2,.8,toward)*(1.-smoothstep(1.5,7.,length(w)));
        sum+=lit*step*power*(.55+1.6*pow(toward,6.))*(1.-.85*close);
    }
    return TORCH_COLOR*sum*haze.x;
}
// Light left over in corners (a), and light scattered by the air on the way here (rgb).
// nooks.frag and murk.frag drew them at half size; of the four nearest values, those count
// that belong to the same surface as this pixel.
vec4 halves(vec2 uv){
    float far=-positionAt(uv).z;
    if(far<.051)return vec4(0.,0.,0.,1.);       // the player's hands
    vec2 size=floor(lens.xy*.5),at=uv*size-.5,mid=floor(at),f=at-mid;
    float all=0.;
    vec4 sum=vec4(0.);
    for(int i=0;i<4;i++){
        vec2 c=vec2(mod(float(i),2.),floor(float(i)*.5));
        vec2 to=(mid+c+.5)/size,s=texture2D(nooks,to).xy;
        vec2 near=mix(1.-f,f,c);
        float w=(near.x*near.y+.02)/(.004+abs(s.y-far)/far);
        sum+=vec4(texture2D(murk,to).rgb,s.x)*w;
        all+=w;
    }
    return sum/all;
}
void main(){
    vec2 uv=gl_FragCoord.xy/lens.xy;
    vec4 scene=texture2D(frame,uv);
    vec3 rgb=scene.rgb;
    vec4 half_=halves(uv);
#ifndef NO_AO
    // Corners miss the soft light of the room, not the beam of a lamp. So what is lit
    // strongly keeps its light, and so does steam in front of a corner.
    rgb*=mix(half_.a,1.,.9*smoothstep(.05,.40,max(rgb.r,max(rgb.g,rgb.b))));
#endif
    gl_FragColor=vec4(rgb+half_.rgb+shafts(uv),scene.a);
}
