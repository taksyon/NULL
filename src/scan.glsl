// People seen through a wall by a hijacked camera or a tracker (scan.rs, sights.rs).
// A clear outline, thin lines across the body, and a slice of light that travels up
// through it again and again, like the picture of a scanner.
uniform vec4 scan;   // clock, haste 0..1, how much of the figure is there 0..1,
                     // and 1 for people in plain view, who only get a faint edge
vec3 scanned(vec3 N,vec3 v,vec3 ink){
    float edge=1.-abs(dot(N,v));
    float far=length(eye-p);
    if(scan.w>.5)return ink*edge*edge*edge*.10*scan.z;
    // Figures build up out of slices, and fall apart into them again.
    float slab=fract(sin(floor(p.y*38.)*78.233)*43758.5453);
    if(slab>scan.z*1.05)discard;
    // Far away a thin edge would be lost, so it grows.
    float rim=pow(edge,mix(4.2,1.7,clamp(far/32.,0.,1.)));
    // Lines too fine for the distance would only flicker.
    float lines=mix(.62+.38*sin(p.y*210.),.8,smoothstep(5.,14.,far));
    float wave=fract(p.y*.42-scan.x*(.32+.4*scan.y));
    float slice=exp(-wave*wave*5000.)+.22*exp(-(1.-wave)*11.);
    float light=(rim*.85+.028)*lines+slice*(.05+.55*edge);
    return ink*light*(.8+.7*scan.y)*(.35+.65*scan.z);
}
