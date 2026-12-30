#version 120
// The line of the grapple, see tether.rs: a braided steel rope with a thin light in its
// core. Everything is measured across and along the rope, so it never needs a texture.
varying vec4 col;       // the light that falls on it, and how much of the pixel it can cover
varying vec4 place;     // across (-1..1 is the rope), metres along, half its width in pixels, kind
varying vec3 shine;     // light of the core, where the pulse is, how tight the line is
uniform float full;     // 1: light, developed later like a film. 0: colours of the display.
float hash(float n){return fract(sin(n*91.3458)*47453.5453);}
vec3 shown(vec3 light){return full<.5 ? pow(light/(1.+.55*light),vec3(1./2.2)) : light;}
void main(){
    if(place.w>2.5){
        // A mark in the wall: three cuts of the fingers around the hole of the point. This
        // one is multiplied with what is there.
        vec2 q=place.xy;
        float r=length(q),a=atan(q.y,q.x);
        float three=abs(fract(a/2.0944)-.5)*2.0944*r;     // distance across a cut
        float cut=smoothstep(.055,.012,three-.03*(1.-r))*smoothstep(.98,.80,r)*smoothstep(.26,.36,r);
        float hole=smoothstep(.17,.10,r);
        float dust=smoothstep(1.,.15,r)*(.5+.5*hash(floor(a*9.)+floor(r*7.)*13.));
        float dark=clamp(max(cut*.85,hole*.92)+.16*dust,0.,1.)*col.a;
        // A bright burr where the light catches the torn edge.
        float burr=(smoothstep(.09,.055,three)-smoothstep(.055,.03,three))*smoothstep(.95,.75,r)*smoothstep(.30,.40,r);
        gl_FragColor=vec4(vec3(1.-dark+.35*burr*col.a),1.);
        return;
    }
    if(place.w>1.5){
        // A soft spot of light, added.
        float r=length(place.xy);
        float g=max(0.,1.-r);
        g=g*g*(.18+1.6*g*g*g*g);
        gl_FragColor=vec4(shown(col.rgb*g),0.);
        return;
    }
    float x=place.x,half_=place.z;
    // Soft edges, one pixel wide.
    float cover=clamp((1.-abs(x))*half_+.5,0.,1.)*col.a;
    float round_=sqrt(max(0.,1.-min(x*x,1.)));
    // Two families of strands wind around it in opposite directions.
    float turn=asin(clamp(x,-1.,1.));
    float lay=place.y*330.;
    float one=.5+.5*sin(lay+turn*3.),two=.5+.5*sin(lay-turn*3.+3.1416);
    float ridge=max(one,two),gap=1.-smoothstep(.30,.62,ridge);
    // From farther away the pattern is finer than a pixel: only its average is left.
    float seen=smoothstep(1.6,4.5,half_);
    ridge=mix(.70,ridge,seen);
    gap=mix(.16,gap,seen);
    float body=(.22+.78*round_)*(.35+.65*ridge);
    // The upper side catches the light in a thin streak, broken by the strands.
    float streak=pow(max(0.,1.-abs(x+.34)*1.5),6.)*mix(.8,ridge*ridge*1.4,seen);
    // Single wires glint as the line moves.
    float wire=hash(floor(place.y*46.));
    float glint=smoothstep(.93,1.,wire)*pow(max(0.,1.-abs(x+.2)),3.);
    vec3 rgb=col.rgb*(body*.30+streak*1.5+glint*4.);
    // The light in the core shows between the strands, and a pulse runs towards the claw.
    float core=exp(-x*x*mix(2.5,5.,seen))*mix(.45,gap*1.6,seen);
    vec3 tint=mix(vec3(.18,.72,1.),vec3(.75,.95,1.),clamp(shine.y,0.,1.));
    rgb+=tint*(shine.x*core*(1.+2.2*shine.y));
    gl_FragColor=vec4(shown(rgb)*cover,cover);
}
