#version 120
// One patch of blood: a rectangle on a surface, cut off where the surface ends.
varying vec3 p;       // place in the world
varying vec2 at;      // the same on the surface, in metres from the middle
uniform vec3 mid,right,up;
uniform vec4 span;    // from left and down to right and up
void main(){
    at=mix(span.xy,span.zw,gl_Vertex.xy);
    p=mid+right*at.x+up*at.y;
    gl_Position=gl_ModelViewProjectionMatrix*vec4(p,1.);
}
