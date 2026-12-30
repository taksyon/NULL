#version 120
// Shared by the signs of the Glitch marker and the mist that rises from it (marker.frag,
// mist.frag): both are cut into quads whose three spare inputs say what to print.
varying vec3 what;
varying vec4 how,at;
void main(){
    what=gl_Normal;
    how=gl_Color;
    at=gl_MultiTexCoord0;
    gl_Position=gl_ModelViewProjectionMatrix*gl_Vertex;
}
