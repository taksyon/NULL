#version 120
// Furniture and litter: turned around the vertical axis, then put in its place.
varying vec3 p,n;
varying vec3 local;
varying vec3 uv;
uniform vec4 place;   // position, and turn in radians
uniform vec3 stretch; // 1 for things, a size for the light around a painting
uniform vec3 tilt;    // x: how far it leans forwards, in radians
void main(){
    float s=sin(place.w),c=cos(place.w);
    float a=sin(tilt.x),b=cos(tilt.x);
    mat3 lean=mat3(1.,0.,0., 0.,b,a, 0.,-a,b);
    local=lean*(gl_Vertex.xyz*stretch);
    vec3 N=lean*gl_Normal;
    p=vec3(c*local.x+s*local.z,local.y,c*local.z-s*local.x)+place.xyz;
    n=vec3(c*N.x+s*N.z,N.y,c*N.z-s*N.x);
    uv=gl_MultiTexCoord0.xyz;
    gl_Position=gl_ModelViewProjectionMatrix*vec4(p,1.);
}
