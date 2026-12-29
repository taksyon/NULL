#version 120
#extension GL_EXT_texture_array : require
// Bins, boxes, tools and paperwork, drawn by litter.rs. Also the soft shadow
// underneath each of them, which is a plain square with a negative picture number,
// and the lamplight on the wall around a painting (picture number -2).
varying vec3 p,n;     // world position and normal
varying vec3 local;   // position before turning, 0 at the ground
varying vec3 uv;      // place on the picture, and which picture
uniform vec3 eye;
uniform vec4 bulk;    // width, height and depth; 1 for things on walls, 2 for paint
uniform vec3 rim;     // light along the outline, for things that can be hacked
uniform sampler2DArray bigColour,bigFinish,smallColour,smallFinish;
// SHARED_LIGHT
void main(){
    if(uv.z<-1.5){
        // Brightest right below the lamp, which sits near the top of the square.
        vec2 d=(uv.xy-vec2(.5,.78))*vec2(2.,1.25);
        if(d.y>0.)d.y*=3.4;
        float fall=exp(-6.*dot(d,d))*smoothstep(0.,.16,uv.x)*smoothstep(1.,.84,uv.x)*smoothstep(0.,.2,uv.y)*smoothstep(1.,.93,uv.y);
        gl_FragColor=vec4(bulk.rgb*fall*.11,1.);
        return;
    }
    if(uv.z<-.5){
        // Darkest under the middle, gone a hand's width outside the outline.
        vec2 d=abs(local.xz)-bulk.xz*.5;
        float edge=max(.03,min(.14,bulk.y*.35));
        float out_=length(max(d+edge*.35,0.))/edge;
        float a=.72*(1.-smoothstep(0.,1.,out_));
        if(a<.01)discard;
        gl_FragColor=vec4(0.,0.,0.,a);
        return;
    }
    vec4 base,skin;
    // Sample both before branching, or the picture's sharpness is undefined.
    vec3 at=vec3(uv.xy,floor(uv.z+.5));
    vec4 a=texture2DArray(bigColour,at),b=texture2DArray(bigFinish,at);
    vec4 c=texture2DArray(smallColour,at-vec3(0.,0.,100.)),d=texture2DArray(smallFinish,at-vec3(0.,0.,100.));
    bool small=at.z>99.;
    base=small?c:a;
    skin=small?d:b;
    // Leaves get thinner in the smaller copies of a picture. Make up for that.
    vec2 step_=fwidth(uv.xy)*(small?512.:1024.);
    base.a*=1.+.35*max(0.,log2(max(step_.x,step_.y)+.001));
    bool paint=bulk.w>1.5;
    if(base.a<(paint?.02:.42))discard;
    float cover=paint?min(1.,base.a)*.88:1.;
    vec3 N=normalize(n);
    if(!gl_FrontFacing)N=-N;
    // Recover the tangent basis from the picture coordinates (see prop.frag).
    vec3 dx=dFdx(p),dy=dFdy(p);
    vec2 sx=dFdx(uv.xy),sy=dFdy(uv.xy);
    float det=sx.x*sy.y-sy.x*sx.y;
    vec3 t=dx*sy.y-dy*sx.y;
    if(abs(det)>1.e-12&&dot(t,t)>1.e-16){
        vec3 T=normalize(t-N*dot(N,t))*sign(det);
        vec3 B=normalize(cross(N,T));
        if(dot(B,(dy*sx.x-dx*sy.x)*sign(det))>0.)B=-B;
        vec2 slope=skin.ag*2.-1.;
        N=normalize(T*slope.x+B*slope.y+N*sqrt(max(.01,1.-dot(slope,slope))));
    }
    vec3 v=normalize(eye-p);
    // Bumps too small for a pixel widen the highlight instead of sparkling.
    vec3 nx=dFdx(N),ny=dFdy(N);
    skin.r=sqrt(sqrt(min(1.,skin.r*skin.r*skin.r*skin.r+min(.18,.30*(dot(nx,nx)+dot(ny,ny))))));
    base.a=1.;
    // Nothing here is new, and nobody dusts. Tops collect the most.
    float dust=.22*smoothstep(.55,.95,N.y);
    float grey=dot(base.rgb,vec3(.30,.59,.11));
    base.rgb=mix(vec3(grey),base.rgb,.74);
    base.rgb=mix(base.rgb*.86,vec3(.30,.28,.26),dust);
    vec3 rgb=surfaceLight(p,N,v,base,min(1.,skin.r+dust*.5),skin.b);
    // Light does not get far below things that stand on the ground.
    float low=min(.14,bulk.y*.3);
    rgb*=mix(.42,1.,max(min(1.,bulk.w),smoothstep(-.2*low,low,local.y)));
    // It spills back from the ring around the lens and grazes the housing: strongest in
    // front, a trace at the back. Faces that look at the viewer hardly catch any.
    if(rim.g>0.){
        float slant=1.-max(0.,dot(N,v));
        float spill=.16+1.1*exp(-6.5*length(local-vec3(0.,.03,.54)));
        rgb+=rim*(.03+slant*slant*slant)*spill*(.25+1.1*base.g);
    }
    gl_FragColor=vec4(outputLight(throughAir(rgb,v,length(eye-p),room.a)),cover);
}
