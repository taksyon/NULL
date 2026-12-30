#version 120
// The lens in the mask covers the finished picture, so its corners are given directly.
varying vec2 at;        // -1..1 from the bottom to the top, and as far as it goes to the sides
uniform vec2 size;
void main(){
    at=vec2(gl_Vertex.x*size.x/size.y,gl_Vertex.y);
    gl_Position=vec4(gl_Vertex.xy,0.,1.);
}
