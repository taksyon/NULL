#version 120
// One colour of the afterimage: edges glow, the inside stays clear, so that nobody can
// hide behind it.
varying vec3 p,n;
varying float shift;
varying vec2 place;
uniform vec3 eye;
uniform vec3 copy;
// SHARED_MARKER
void main(){
    // Where two slices have slipped far apart, the skin between them would be pulled
    // like rubber. Leaving it out makes a clean cut. Small slips stay joined.
    vec2 pull=vec2(dFdx(shift),dFdy(shift)),climb=vec2(dFdx(place.y),dFdy(place.y));
    if(dot(pull,pull)>.8*dot(climb,climb)+1.e-9)discard;
    float at=cut(place.y/copy.y),k=floor(at);
    // Pieces go missing: whole slices of one colour, and small blocks.
    if(jump(k,4.+copy.x)<(.10+.25*beat.z)*(1.-.7*beat.y))discard;
    vec2 block=floor(place/copy.y*vec2(9.,24.));
    if(jump(block.x*37.+block.y,5.+copy.x)<.07*(1.-.7*beat.y))discard;
    vec3 v=eye-p;
    float far=length(v);
    // The far side of the body would only clutter the near one.
    float facing=dot(normalize(n),v/far);
    if(facing<0.)discard;
    float rim=1.-facing;
    // One colour leads in every slice, and the lead keeps changing hands.
    float lead=floor(jump(k,8.)*2.999);
    float share=abs(lead-copy.x)<.5?1.:.30;
    // Lines like on an old screen, wide enough to be seen from where the eye is.
    float line=fract(place.y*42./copy.y+copy.x*.33);
    float scan=.45+.55*smoothstep(.30,.42,line)*(1.-smoothstep(.88,1.,line));
    float glow=(.09+1.3*rim*rim)*scan*share*(.35+.65*smoothstep(.0,.10,at-k))*(.75+.5*jump(k,11.+copy.x));
    if(beat.z>.5)glow*=.35+1.1*step(.5,luck(floor(place*38.)+floor(beat.x*mix(14.,2.,beat.y))));
    // Right in front of the camera it would only be in the way.
    glow*=smoothstep(.5,1.8,far)*light.x;
    vec3 rgb=glitchLight(copy.x)*glow;
    if(light.y>.5)rgb=pow(rgb,vec3(.62))*.62;
    // A little of what is behind goes dark, or the glow would drown in a bright room.
    gl_FragColor=vec4(rgb,min(.18,.02+.25*rim*rim)*share*clamp(light.x,0.,1.));
}
