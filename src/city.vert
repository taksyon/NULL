#version 120
// The city around the platform (city.rs). Everything in here stands still.
varying vec3 p,n;     // world position and normal
varying vec4 col;
varying vec4 tag;     // kind of surface and three numbers for it
varying vec4 more;    // light that falls on small things, or the place on the map of light and the width of a bay
void main(){
    p=gl_Vertex.xyz;
    n=gl_Normal;
    col=gl_Color;
    tag=gl_MultiTexCoord0;
    more=abs(gl_MultiTexCoord1);
    gl_Position=gl_ModelViewProjectionMatrix*vec4(p,1.);
}
