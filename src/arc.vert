#version 120
// Strokes of light, see arclight.rs. Both ends are given in pixels and are the same for
// all four corners, so nothing is lost on the way to the pixels.
varying vec4 ends,power;
varying vec3 size;
void main(){
    ends=gl_MultiTexCoord0;
    size=gl_Normal;
    power=gl_Color;
    gl_Position=gl_ModelViewProjectionMatrix*gl_Vertex;
}
