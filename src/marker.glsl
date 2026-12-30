// Shared by the two halves of the ghost that stays where a Glitch began (afterimage.vert and
// .frag): random numbers, stepped time and the three colours.
uniform vec3 beat;   // Clock, 1 when flashing is switched off, the third one is not used.
// Strength. 1 when no later step brightens the picture (LOW). How far everything has flown
// apart: 0 as long as the ghost stands.
uniform vec3 light;
float luck(vec2 k){return fract(sin(dot(k,vec2(12.9898,78.233)))*43758.5453);}
// A random number that jumps to a new value 12 to 20 times a second. Every `key` has
// its own pace, so neighbours never change together. The calm version drifts slowly
// from one value to the next instead.
float jump(float key,float salt){
    float rate=12.+8.*luck(vec2(key,3.7));
    float t=beat.x*mix(rate,1.6,beat.y)+luck(vec2(key,9.1))*7.;
    float k=floor(t);
    float now=luck(vec2(key+salt*17.,mod(k,509.)));
    if(beat.y<.5)return now;
    return mix(now,luck(vec2(key+salt*17.,mod(k+1.,509.))),smoothstep(0.,1.,t-k));
}
// Slices of the body are 5 to 13 cm high. The whole part is the number of the slice at
// this height, the rest is the place within it.
float cut(float high){return high*13.+.8*sin(high*6.7);}
// Cyan, acid green, hot pink. A jump without the Flux for it has only dying red.
vec3 neon(float n){
    if(beat.z>.5)return n<.5?vec3(1.,.05,.03):n<1.5?vec3(.34,.03,.03):vec3(.16,.13,.13);
    return n<.5?vec3(0.,.72,1.):n<1.5?vec3(.42,1.,.04):vec3(1.,.04,.46);
}
