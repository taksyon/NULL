#version 120
// The ground outside, as paving.rs lays it: places as they are, and beside them what the
// other shaders do not need.
varying vec3 p;
varying vec4 col;     // tint of the photograph, and whether the paint here is yellow
varying vec4 rim;     // metres to the cut around a patch; for a lid: place on it, and its size
varying vec2 tag;     // which photograph (from 100 on: which lid), and where it begins
varying vec2 turn;    // which way the photograph lies
varying vec2 spot;    // place on the lightmap
// Some floors of hall.vert lie in the same plane. Both have to come out equally far away,
// or chance decides which one shows.
invariant gl_Position;
void main(){
    p=gl_Vertex.xyz;
    turn=gl_Normal.xz;
    col=gl_Color;
    tag=gl_MultiTexCoord0.xy;
    spot=gl_MultiTexCoord0.w<1.?gl_MultiTexCoord0.zw:vec2(0.);
    // Written as 50 minus the distance, or below zero where numbers are packed (geometry.rs).
    vec4 far=gl_MultiTexCoord1;
    rim=mix(50.-far,-far,vec4(lessThan(far,vec4(0.))));
    gl_Position=gl_ModelViewProjectionMatrix*vec4(p,1.);
}
