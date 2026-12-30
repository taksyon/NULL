#version 120
// The air of the city in small (halos.rs): one layer for each of six distances, one with the
// sky, and one with everything that shines on the way there.
varying vec4 way;       // a place on the line of sight, still to be divided by its last number
varying float layer;
uniform vec3 eye,ahead,weather;
uniform sampler2D wear;
#define SMALL -2.2
// SHARED_HAZE
// CITY_AIR
void main(){
    vec3 d=normalize(way.xyz/way.w-eye);
    d*=dot(d,ahead)<0.?-1.:1.;
    if(layer<5.5){
        float far=20.*exp2(layer*.88);
        gl_FragColor=vec4(nightAir(vec3(d.x,max(d.y,-.08),d.z))*(1.-clearAt(far))*veil(d,far)+glowAlong(eye,d,far),1.);
    }else if(layer<6.5){
        float sheets=veil(d,400.);
        gl_FragColor=vec4(skyAlong(eye,d)*sheets,sheets);
    }else gl_FragColor=vec4(glowAlong(eye,d,420.),1.);
}
