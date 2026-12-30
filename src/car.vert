#version 120
// Vehicles: leaning on their stand, turned, then put in their place.
// garage.rs draws every vehicle twice, and both times it has to land on the same spot.
invariant gl_Position;
varying vec3 p,n;     // world position and normal
varying vec3 local;   // in the vehicle's own axes: x to its left, y up, z where it looks
varying vec3 own;     // the normal in those axes
varying vec3 uv;      // place on the picture, and which picture
uniform vec4 place;   // position, and turn in radians
uniform vec3 stretch; // 1 for vehicles, the outline for their shadows
uniform float roll;   // how far it leans over to its left, in radians
void main(){
    local=gl_Vertex.xyz*stretch;
    own=gl_Normal;
    float a=sin(roll),b=cos(roll);
    vec3 q=vec3(b*local.x+a*local.y,b*local.y-a*local.x,local.z);
    vec3 N=vec3(b*own.x+a*own.y,b*own.y-a*own.x,own.z);
    float s=sin(place.w),c=cos(place.w);
    p=vec3(c*q.x+s*q.z,q.y,c*q.z-s*q.x)+place.xyz;
    n=vec3(c*N.x+s*N.z,N.y,c*N.z-s*N.x);
    uv=gl_MultiTexCoord0.xyz;
    gl_Position=gl_ModelViewProjectionMatrix*vec4(p,1.);
}
