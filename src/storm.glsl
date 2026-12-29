#ifndef STORM
#define STORM
// Lightning, as set by storm.rs. It travels in a light source that OpenGL
// provides to every shader and that the game has no other use for.
vec3 stormLight(){return gl_LightSource[7].diffuse.rgb;}    // black most of the time
vec3 stormSide(){return gl_LightSource[7].specular.xyz;}    // unit vector towards the bolt
// How much of the flash comes from a direction of the sky.
float stormFrom(vec3 d){
    float near=.5+.5*dot(d,stormSide());
    near*=near;
    return .12+.88*near*near*near;
}
#endif
