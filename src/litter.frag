#version 120
#extension GL_EXT_texture_array : require
// Bins, boxes, tools and paperwork, drawn by litter.rs. Also the soft shadow
// underneath each of them, which is a plain square with a negative picture number,
// and the lamplight on the wall around a painting (picture number -2).
varying vec3 p,n;     // world position and normal
varying vec3 local;   // position before turning, 0 at the ground
varying vec3 uv;      // place on the picture, and which picture
uniform vec3 eye;
uniform vec4 bulk;    // width, height and depth; 1 for things on walls, 2 for paint, 3 for paintings with a lamp
uniform vec3 rim;     // light along the outline, for things that can be hacked
uniform vec2 shadeAt;    // a lampshade: between which heights it glows
uniform vec3 shadeLight; // and in what colour, black for everything that is no lamp
uniform sampler2DArray bigColour,bigFinish,smallColour,smallFinish;
uniform sampler2DArray soils; // masks of dirt, see surfaces.glsl
// SHARED_LIGHT
// The brass lamp above a painting of the size `bulk` (fittings.rs builds it): a bar a hand's
// width in front of the wall. Its hood lets nothing out upwards, and next to it the light is
// many times stronger than at the lower edge of the frame.
float pictureLamp(){
    vec2 d=vec2(max(0.,abs(local.x)-bulk.x*.18),local.y-bulk.y*.5-.06);
    return pow(1.+dot(d,d)*9.,-1.6)*(1.-smoothstep(-.02,.13,d.y));
}
void main(){
    if(uv.z<-1.5){
        // litter.rs multiplies it with what is there: walnut stays brown in the light, and only
        // a white wall turns white.
        gl_FragColor=vec4(shadeLight*2.4*pictureLamp()*smoothstep(0.,.16,uv.x)*smoothstep(1.,.84,uv.x)*smoothstep(0.,.2,uv.y),1.);
        return;
    }
    if(uv.z<-.5){
        // Darkest under the middle, gone a hand's width outside the outline.
        vec2 d=abs(local.xz)-bulk.xz*.5;
        float edge=max(.03,min(.14,bulk.y*.35));
        float out_=length(max(d+edge*.35,0.))/edge;
        // What is as thin as paper hardly casts any.
        float a=.72*mix(.2,1.,smoothstep(.012,.07,bulk.y))*(1.-smoothstep(0.,1.,out_));
        if(a<.01)discard;
        gl_FragColor=vec4(0.,0.,0.,a);
        return;
    }
    vec4 base,skin;
    // Sample both before branching, or the picture's sharpness is undefined.
    vec3 at=vec3(uv.xy,floor(uv.z+.5));
    vec4 a=texture2DArray(bigColour,at),b=texture2DArray(bigFinish,at);
    vec4 c=texture2DArray(smallColour,at-vec3(0.,0.,1000.)),d=texture2DArray(smallFinish,at-vec3(0.,0.,1000.));
    bool small=at.z>999.;
    base=small?c:a;
    skin=small?d:b;
    // Leaves get thinner in the smaller copies of a picture. Make up for that.
    vec2 step_=fwidth(uv.xy)*(small?512.:1024.);
    base.a*=1.+.35*max(0.,log2(max(step_.x,step_.y)+.001));
    bool paint=bulk.w>1.5&&bulk.w<2.5;
    if(base.a<(paint?.02:.42))discard;
    float cover=paint?min(1.,base.a)*.88:1.;
    if(paint)base.rgb*=.76;     // sprayed on bare concrete years ago: no lamp makes that white again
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
    // Nothing here is new, and nobody dusts. Tops collect the most, but not evenly: things
    // were put down, moved and wiped. Hands leave grease, shoes and mops spoil what is near
    // the floor.
    vec3 way=abs(normalize(n));
    vec2 q=way.y>.6?p.xz:way.x>.6?p.zy:p.xy;
    vec4 blot=texture2DArray(soils,vec3(q/1.1,0.)),wear=texture2DArray(soils,vec3(q/.8,1.));
    float dust=paint?0.:.34*smoothstep(.45,.95,N.y)*smoothstep(.15,.85,blot.r*.6+blot.a*.4);
    if(!paint){
        float foot=bulk.w<.5?exp(-local.y/.06)*step(.12,bulk.y):0.;
        base.rgb*=1.-(1.-smoothstep(.5,.8,way.y))*.11*smoothstep(.55,.95,wear.r)-.40*foot*(.2+blot.r);
        base.rgb*=.92+.14*blot.a;
        skin.r=clamp(skin.r+.24*(blot.b-.5)*(1.-.5*skin.b),.06,1.);
    }
    float grey=dot(base.rgb,vec3(.30,.59,.11));
    base.rgb=mix(vec3(grey),base.rgb,.74);
    base.rgb=mix(base.rgb*.86,vec3(.30,.28,.26),dust);
    vec3 rgb=surfaceLight(p,N,v,base,min(1.,skin.r+dust*.5),skin.b);
    // Light does not get far below things that stand on the ground.
    float low=min(.14,bulk.y*.3);
    rgb*=mix(.42,1.,max(min(1.,bulk.w),smoothstep(-.2*low,low,local.y)));
    // A lampshade is lit from inside: brightest where one looks straight at the cloth.
    // A painting is lit from its upper edge.
    if(bulk.w>2.5){
        // It grazes the canvas and the carving, so every ridge has a bright and a dark side.
        float below=max(0.,bulk.y*.5+.06-local.y);
        float slant=(.24*sqrt(max(0.,1.-N.y*N.y))+N.y*below)/sqrt(.0576+below*below);
        rgb+=shadeLight*base.rgb*(.06+1.5*pictureLamp()*max(0.,slant));
    }
    else if(shadeLight.g>0.){
        float edge=.012;
        float cloth=smoothstep(shadeAt.x-edge,shadeAt.x+edge,local.y)*(1.-smoothstep(shadeAt.y-edge,shadeAt.y+edge,local.y));
        // Squared, because light behind a picture adds up differently from paint on it: black
        // letters on a lit sign stay black.
        rgb+=shadeLight*base.rgb*base.rgb*(1.3*cloth*(.35+.65*max(0.,dot(N,v))));
    }
    // It spills back from the ring around the lens and grazes the housing: strongest in
    // front, a trace at the back. Faces that look at the viewer hardly catch any.
    if(rim.g>0.){
        float slant=1.-max(0.,dot(N,v));
        float spill=.16+1.1*exp(-6.5*length(local-vec3(0.,.03,.54)));
        rgb+=rim*(.03+slant*slant*slant)*spill*(.25+1.1*base.g);
    }
    gl_FragColor=vec4(outputLight(throughAir(rgb,v,length(eye-p),room.a)),cover);
}
