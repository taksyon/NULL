// The picture of a hijacked camera, as the player sees it while looking through it:
// a cheap wide lens, scan lines, noise and a colder colour. feed.rs prints the words.
uniform vec4 feed;   // 1 while looking through a camera, clock, how bad the signal is
                     // 0..1, and width / height
// Straight lines bow outwards. feed.rs has the same formula the other way round.
vec2 feedBend(vec2 uv){
    if(feed.x<=0.)return uv;
    vec2 d=uv-.5;
    d*=(1.+.22*dot(d,d))/1.11;
    // A bad signal tears whole bands of lines sideways.
    float band=floor(uv.y*26.+floor(feed.y*13.)*7.3);
    float torn=fract(sin(band*91.7+floor(feed.y*13.))*4758.5);
    d.x+=(torn-.5)*.06*feed.z*step(.62,torn);
    return clamp(d+.5,.001,.999);
}
float feedNoise(vec2 at){return fract(sin(dot(at,vec2(12.9898,78.233))+floor(feed.y*30.)*3.71)*43758.5453);}
vec3 feedInk(vec3 rgb){
    if(feed.x<=0.)return rgb;
    vec2 at=gl_FragCoord.xy/lens.xy,d=at-.5;
    float grey=dot(rgb,vec3(.3,.59,.11));
    // Little colour, a gain that lifts the dark, and a sick green in it.
    rgb=mix(vec3(grey),rgb,.42);
    rgb=pow(max(rgb,vec3(0.)),vec3(.86))*vec3(.86,1.04,1.)+vec3(.006,.016,.018);
    float grain=feedNoise(floor(gl_FragCoord.xy*.5))-.5;
    rgb+=grain*(.045+.5*feed.z);
    // 240 lines, however large the window is, and one bright band rolling down.
    rgb*=.90+.10*sin(at.y*240.*6.2831853);
    float roll=fract(at.y+feed.y*.11);
    rgb*=1.+.10*exp(-roll*18.);
    // The corners of a round lens.
    float edge=length(d*vec2(1.,.80));
    return rgb*(1.-smoothstep(.40,.68,edge)*.88);
}
