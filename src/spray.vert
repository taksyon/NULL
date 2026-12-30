#version 120
// Drops in the air, each a rectangle along the way it flies (splatter.rs).
varying vec4 at;        // place on it in half widths: behind its middle, across; how soft it is; a number of its own, 1 more for water
varying vec4 colour;    // the light that falls on it, and how much of the picture it covers
varying vec3 drawn;     // how far it moved in this picture, how long its thread is, which way is up
void main(){
    at=gl_MultiTexCoord0;
    colour=gl_Color;
    drawn=gl_Normal;
    gl_Position=gl_ModelViewProjectionMatrix*gl_Vertex;
}
