#version 120
// Neon signs (neon.rs).
varying vec3 p;       // world position
varying vec4 col;     // first colour, and the rhythm of a loose contact
varying vec3 other;   // second colour, sent as a normal
varying vec4 tag;     // place in the picture, power, kind of surface
void main(){
    p=gl_Vertex.xyz;
    col=gl_Color;
    other=gl_Normal;
    tag=gl_MultiTexCoord0;
    gl_Position=gl_ModelViewProjectionMatrix*gl_Vertex;
}
