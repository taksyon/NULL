// The three colours of a Glitch, as the display shows them: ice, acid and hot pink. The jump
// itself (nightmare.glsl), the marker, the figure that stands on it and the ghost that stays
// behind all take them from here, so that they are one and the same thing to the eye.
#define GLITCH_ICE vec3(.45,1.,.92)
#define GLITCH_ACID vec3(.67,1.,.23)
#define GLITCH_HOT vec3(1.,.12,.46)
// The same as light, for whatever is drawn into the scene: 0 ice, 1 acid, 2 pink.
vec3 glitchLight(float n){
    vec3 c=n<.5?GLITCH_ICE:n<1.5?GLITCH_ACID:GLITCH_HOT;
    return pow(c,vec3(2.2));
}
