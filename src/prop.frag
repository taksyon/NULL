#version 120
// Barrels and generators (props.rs).
varying vec3 p,n;
varying vec2 meshUV;
uniform sampler2D paint,finish;
uniform vec3 localEye,origin;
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
    vec3 v=normalize(localEye-p);
    // Bumps too small for a pixel widen the highlight instead of sparkling.
    vec3 nx=dFdx(N),ny=dFdy(N);
    orm.b=sqrt(sqrt(min(1.,orm.b*orm.b*orm.b*orm.b+min(.18,.30*(dot(nx,nx)+dot(ny,ny))))));
    vec3 rgb=surfaceLight(p+origin,N,v,base,orm.b,orm.a);
    rgb*=mix(.31,1.,smoothstep(0.,.15,p.y));
    gl_FragColor=vec4(outputLight(throughAir(rgb,v,length(localEye-p),room.a)),1.);
}
