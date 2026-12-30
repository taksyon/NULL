// The colour of blood, the same on floors, people and steel: what sky and walls throw back
// from it all over would only make it grey, so that is held down, while a lamp or a sign in it
// shines as white or as teal as it is. `bright` lifts the red. And even in the dark an eye
// still knows that this is red: a little of `own`, its colour, shows by itself, and more of it
// where there is more light around. `glow` says how much of that.
vec3 crimson(vec3 rgb,vec3 own,float bright,float glow){
    float around_=dot(room.rgb,vec3(.33));
    rgb*=mix(vec3(bright,.36,.58),vec3(1.),smoothstep(.012+.06*around_,.10+.6*around_,min(rgb.g,rgb.b)));
    return rgb+linearColor(own)*min((around_*(1.-room.a*.4)+.055)*2.4,.28)*glow;
}
