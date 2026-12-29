// Night air between the towers, in linear light. Used by everything outdoors and
// by the sky itself, so that distant things melt into it without an edge.
vec3 nightAir(vec3 d){
    // A magenta and a teal district light the clouds from different directions,
    // and sodium lamps shine up from the streets far below.
    float turn=.5+.5*sin(atan(d.z,d.x)*2.+1.);
    vec3 side=mix(vec3(.034,.013,.027),vec3(.009,.026,.034),turn);
    vec3 high=vec3(.0055,.0070,.0135);
    vec3 deep=vec3(.070,.031,.016);
    vec3 air=mix(mix(side,high,smoothstep(0.,.55,d.y)),deep,smoothstep(-.10,-.80,d.y));
    // Lightning fills it from above.
    return air+stormLight()*stormFrom(d)*smoothstep(-.6,.2,d.y)*.24;
}
// How much of the light from a point `far` metres away is lost to it.
float hazeAt(float far){return 1.-exp(-far*.0085);}
