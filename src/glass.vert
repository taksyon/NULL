#version 120
// The panes of windows (panes.rs). They stand where the level says, so nothing is moved here.
varying vec3 p;       // place in the world
varying vec4 at;      // metres from the middle of the pane, and half its width and height
varying vec3 who;     // its middle along the window and above the floor, and its own number
void main(){
    p=gl_Vertex.xyz;
    at=gl_MultiTexCoord0;
    who=gl_Normal;
    gl_Position=gl_ModelViewProjectionMatrix*gl_Vertex;
}
