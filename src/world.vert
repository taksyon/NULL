#version 120
varying vec3 p,n,vn,vp;
varying vec4 col;
varying vec2 meshUV,spot;
// Some floors of hall.vert lie in the same plane as the streets. Both have to come out
// equally far away, or chance decides which one shows.
invariant gl_Position;
uniform vec3 weather;
void main(){
    meshUV=gl_MultiTexCoord0.xy;
    p=gl_Vertex.xyz;
    n=gl_Normal;
    // A fourth coordinate below 1 marks scenery with a place on the lightmap
    // (see bake.rs).
    spot=gl_MultiTexCoord0.w<1.?gl_MultiTexCoord0.zw:vec2(0.);
    vn=gl_NormalMatrix*n;
    vp=(gl_ModelViewMatrix*vec4(p,1.)).xyz;
    col=gl_Color;
#ifdef SUN_PASS
    gl_Position=vec4(sunSpace(vp),1.);
#else
    gl_Position=gl_ModelViewProjectionMatrix*vec4(p,1.);
#endif
}
