#version 120
// Everything drawn by hall.rs. Scenery is already in world space. Things that
// move as a whole (drones, turrets) are placed by `place`.
varying vec3 p,n;     // world position and normal
varying vec3 local;   // position before placing, for patterns that stick
varying vec4 col;     // tint, and how dull the surface is
varying vec2 tag;     // surface type (see fittings.rs) and shelter
varying vec2 spot;    // place on the lightmap. For things that move: 0, and a number of their own
varying vec4 rim;     // metres to the edges of the face, 50 if there is none (geometry.rs)
// hidden.rs draws the scenery twice, and both times it has to land on the same spot.
invariant gl_Position;
uniform vec4 place;   // offset, and turn around the vertical axis in radians
uniform vec3 roll;    // rotors only: angle around their own axis, and size
uniform vec3 lean;    // loads on a cable only: which way is down for them
// Turn the direction straight down into `lean`, and everything else along with it.
vec3 tilt(vec3 v){
    float c=-lean.y;
    vec3 k=vec3(-lean.z,0.,lean.x);      // straight down x lean
    return v*c+cross(k,v)+k*(dot(k,v)/(1.+c));
}
void main(){
    float s=sin(place.w),c=cos(place.w);
    local=gl_Vertex.xyz;
    vec3 normal=gl_Normal;
    if(roll.y>0.){
        mat2 turn=mat2(cos(roll.x),sin(roll.x),-sin(roll.x),cos(roll.x));
        local.xy=turn*local.xy;
        local*=roll.y;
        normal.xy=turn*normal.xy;
    }
    // `local` stays as it was, so that the patterns on a load do not slide about.
    vec3 here=local;
    if(dot(lean,lean)>0.){here=tilt(here);normal=tilt(normal);}
    p=vec3(c*here.x+s*here.z,here.y,c*here.z-s*here.x)+place.xyz;
    n=vec3(c*normal.x+s*normal.z,normal.y,c*normal.z-s*normal.x);
    col=gl_Color;
    tag=gl_MultiTexCoord0.xy;
    // Two ways to write it: 50 minus the metres, or the metres below zero (Packed).
    vec4 far=gl_MultiTexCoord1;
    rim=mix(50.-far,-far,vec4(lessThan(far,vec4(0.))));
    spot=gl_MultiTexCoord0.w<1.?gl_MultiTexCoord0.zw:vec2(0.,gl_MultiTexCoord0.z);
    gl_Position=gl_ModelViewProjectionMatrix*vec4(p,1.);
}
