#version 120
#extension GL_EXT_texture_array : require
// Barrels and generators (props.rs), and what years on a wet street did to each of them.
varying vec3 p,n;
varying vec2 meshUV;
uniform sampler2D paint,finish;
uniform sampler2DArray soils;   // masks of dirt, see surfaces.glsl
uniform vec3 localEye,origin;
uniform float barrel;           // 1 for barrels
uniform vec2 soaked;            // 1 in the open, 0 under a roof
// SHARED_LIGHT
void main(){
    vec4 base=texture2D(paint,meshUV);
    vec4 orm=texture2D(finish,meshUV);
    vec3 N=normalize(n);
    // Recover the tangent basis from glTF UV derivatives. UV rows run down
    // the image, so negate the bitangent for an OpenGL (+Y) normal map.
    vec3 dx=dFdx(p),dy=dFdy(p);
    vec2 sx=dFdx(meshUV),sy=dFdy(meshUV);
    float det=sx.x*sy.y-sy.x*sx.y;
    vec3 t=dx*sy.y-dy*sx.y;
    if(abs(det)>1.e-12 && dot(t,t)>1.e-16){
        vec3 T=normalize(t-N*dot(N,t))*sign(det);
        vec3 B=normalize(cross(N,T));
        if(dot(B,(dy*sx.x-dx*sy.x)*sign(det))>0.)B=-B;
        vec2 slope=orm.rg*2.-1.;
        N=normalize(T*slope.x+B*slope.y+N*sqrt(max(.01,1.-dot(slope,slope))));
    }
    // Around a barrel its dirt is measured along the skin. Where the angle jumps back to its
    // beginning, count from the other side.
    vec3 way=abs(normalize(n));
    vec2 turn=vec2(atan(p.x,p.z),atan(-p.x,-p.z)+3.14159);
    float around=fwidth(turn.x)<fwidth(turn.y)+.001?turn.x:turn.y;
    vec2 q=way.y>.6?p.xz:barrel>.5?vec2(around*.29,p.y):way.x>.6?p.zy:p.xy;
    float own=fract(sin(dot(origin.xz,vec2(12.9898,78.233)))*43758.5453);
    vec2 at=q/.911+floor(own*64.)*vec2(.371,.139);
    vec4 blot=texture2DArray(soils,vec3(at*.5,0.)),wear=texture2DArray(soils,vec3(at,1.)),flake=texture2DArray(soils,vec3(at,2.));
    // Every barrel comes from somebody else.
    float gray=dot(base.rgb,vec3(.30,.59,.11));
    vec3 tint=own<.3?vec3(.150,.215,.290):own<.55?vec3(.155,.190,.140):own<.8?vec3(.285,.115,.075):vec3(.125,.125,.130);
    base.rgb=mix(base.rgb,tint*(gray/.45),barrel*smoothstep(.02,.08,base.b-base.r));
    // Water runs down from the rim and takes dirt along.
    float side=1.-smoothstep(.5,.8,way.y);
    base.rgb*=1.-side*(.38*smoothstep(.45,.95,wear.r)+.42*exp(-p.y/.09)*(.3+.9*blot.r));
    base.rgb*=.86+.24*blot.a;
    // It rusts where it is rolled and knocked: at both rims and along the ribs.
    float ring=max(exp(-p.y/.06),exp(-abs(p.y-.88)/.04))+.5*max(exp(-abs(p.y-.30)/.022),exp(-abs(p.y-.59)/.022));
    float some=barrel>.5?.05+.34*ring*side:.07,rust=smoothstep(1.-some,1.03-some,max(wear.g,flake.r*.98));
    base.rgb=mix(base.rgb,vec3(.225,.112,.055)*(.55+.9*blot.r),rust*.9);
    orm.b=mix(orm.b+.22*(blot.b-.5),.92,rust);
    orm.a*=1.-rust;
    // Those that stand in the rain are wet. Some of it stays on the lid.
    if(soaked.x>0.){
        float wet=way.y>.6&&n.y>0.?smoothstep(.42,.46,blot.a+.10*(blot.r-.5)):.35+.4*blot.b;
        base.rgb*=1.-.30*wet;
        orm.b=mix(orm.b,.10,wet*(way.y>.6?.95:.55));
    }
    vec3 v=normalize(localEye-p);
    // Bumps too small for a pixel widen the highlight instead of sparkling.
    vec3 nx=dFdx(N),ny=dFdy(N);
    orm.b=sqrt(sqrt(min(1.,orm.b*orm.b*orm.b*orm.b+min(.18,.30*(dot(nx,nx)+dot(ny,ny))))));
    vec3 rgb=surfaceLight(p+origin,N,v,base,orm.b,orm.a);
    rgb*=mix(.31,1.,smoothstep(0.,.15,p.y));
    gl_FragColor=vec4(outputLight(throughAir(rgb,v,length(localEye-p),room.a)),1.);
}
