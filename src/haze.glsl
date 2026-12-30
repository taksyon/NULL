// Night air between the towers, in linear light. Used by everything outdoors and
// by the sky itself, so that distant things melt into it without an edge.
vec3 nightAir(vec3 d){
    // A pink district lies to the west and a teal one to the east. Between them the air has
    // the dull violet of rain over a city, and sodium lamps shine up from the streets far below.
    float east=.5+.5*dot(d.xz,vec2(.94,-.34))*inversesqrt(dot(d.xz,d.xz)+.03);
    vec3 side=1.35*mix(vec3(.0262,.0170,.0205),vec3(.0125,.0212,.0258),smoothstep(.10,.90,east));
    vec3 high=vec3(.0055,.0070,.0135);
    vec3 deep=vec3(.070,.031,.016);
    vec3 air=mix(mix(side,high,smoothstep(0.,.55,d.y)),deep,smoothstep(-.10,-.80,d.y));
    // Lightning fills it from above.
    return air+stormLight()*stormFrom(d)*smoothstep(-.6,.2,d.y)*.24;
}
// How much of the light from a point `far` metres away is lost to it. The first sixty metres
// are the thickest: down there everybody breathes and cooks.
float hazeAt(float far){return 1.-exp(-(.0050*far+.0035*min(far,60.)));}
