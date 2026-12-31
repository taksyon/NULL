#version 120
// The lens in the mask, see oculus.rs: what is behind the glass is sharp, bends only at the
// edge, and splits into colours there. Beside it the eye sees the rest past the rim, dark
// and out of focus. In between a ring of metal with teeth, that turns with the wheel.
varying vec2 at;
uniform sampler2D picture;
uniform vec2 size;
uniform vec4 lens;      // middle, radius, and how far the iris is open
uniform vec4 state;     // how many times closer, how far it has swung in, clock, 1 for calm eyes
uniform float fire;     // a shot from the launcher, below on the left: 1 when it leaves, then less
uniform float tint;     // how much light the glass keeps back while something blows up in it
uniform float full;     // 0: there is no copy of the picture, only what lies over it
const float PI=3.14159265;
float hash(vec2 p){vec3 q=fract(p.xyx*vec3(.1031,.1030,.0973));q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
vec3 seen(vec2 p){return texture2D(picture,vec2(p.x*size.y/size.x,p.y)*.5+.5).rgb;}
// Out of focus: twelve looks around, in a spiral.
vec3 soft(vec2 p,float wide){
    vec3 sum=vec3(0.);
    float turn=hash(gl_FragCoord.xy)*6.2831;
    for(int i=0;i<12;i++){
        float k=float(i),r=sqrt((k+.5)/12.)*wide,a=k*2.39996+turn;
        sum+=seen(p+vec2(cos(a),sin(a))*r);
    }
    return sum/12.;
}
void main(){
    vec2 q=(at-lens.xy)/lens.z;
    float r=length(q),a=atan(q.y,q.x);
    float px=2./(size.y*lens.z);      // one pixel, in radii
    float there=state.y;
    // The blades of the iris: a polygon that narrows.
    float sector=2.*PI/7.,twist=a+.5+lens.w*.9;
    float local=mod(twist,sector)-sector*.5;
    float poly=r*cos(local)/cos(sector*.5);
    float shut=smoothstep(-px,px,poly-lens.w)*step(lens.w,1.09);
    vec3 rgb;
    float cover=1.;
    if(r<1.){
        float edge=smoothstep(.86,1.,r);
        float bend=edge*edge;
        // Sideways through the rim everything is squeezed together, red less than blue.
        vec2 away=at-lens.xy;
        if(full>.5){
            float squeeze=1.-.055*bend,split=.0065*bend;
            vec2 p=lens.xy+away*squeeze;
            vec3 c=seen(p);
            if(edge>0.){
                c.r=seen(lens.xy+away*(squeeze+split)).r;
                c.b=seen(lens.xy+away*(squeeze-split)).b;
            }
            // The mask sharpens what it magnifies. More than a little would look cheap.
            float much=clamp((state.x-1.)/7.,0.,1.);
            vec2 d=vec2(2.2/size.y,0.);
            vec3 round_=(seen(p+d.xy)+seen(p-d.xy)+seen(p+d.yx)+seen(p-d.yx))*.25;
            c=max(vec3(0.),c+(c-round_)*(.22+.25*much)*(1.-bend));
            // At high power there is little light, and the sensor behind the glass begins to
            // guess: grain of two pixels, that lives only for those who can stand it.
            float beat=state.w>.5?0.:floor(state.z*24.);
            float grain=hash(floor(gl_FragCoord.xy*.5)+beat*vec2(17.,31.))-.5;
            c+=grain*.034*smoothstep(.25,1.,much)*(1.-.6*max(c.r,max(c.g,c.b)));
            c*=1.-.55*smoothstep(.86,1.,r);
            // Dark glass takes a little more from what is brightest, but never so much that the
            // middle of a fire would be darker than its rim.
            c*=1.-tint*vec3(1.08,.96,1.04)*(.62+.38*max(c.r,max(c.g,c.b)));
            // Cool glass: a breath of cyan where the rim mirrors the display.
            float gleam=smoothstep(.93,.985,r)*pow(max(0.,cos(a-2.25)),6.);
            c+=vec3(.10,.42,.50)*gleam*.55;
            rgb=c;
        }else{
            // Without a copy of the picture: a soft dark edge and the same gleam.
            float gleam=smoothstep(.93,.985,r)*pow(max(0.,cos(a-2.25)),6.);
            cover=max(.62*smoothstep(.84,1.,r)*(1.-gleam*.4),tint);
            rgb=vec3(.05,.21,.25)*gleam*.55;
        }
        // Dark steel, each blade a little brighter towards its edge.
        float blade=floor(twist/sector);
        float shade=.020+.030*hash(vec2(mod(blade,7.),3.))+.10*smoothstep(.05,0.,abs(poly-lens.w))+.05*smoothstep(sector*.42,sector*.5,abs(local));
        rgb=mix(rgb,vec3(.8,.95,1.)*shade,shut);
        cover=mix(cover,1.,shut);
    }else{
        // The ring.
        float w=(r-1.)/.052;
        if(w<1.){
            float light=.045+.10*pow(max(0.,cos(a-2.1)),3.)+.03*pow(max(0.,cos(a+.9)),8.);
            light*=.55+.45*sin(w*PI);
            // Teeth around the outside, turned by the wheel.
            float turn=a+log2(state.x)*.42;
            float teeth=smoothstep(.35,.65,abs(fract(turn*36./(2.*PI))-.5)*2.);
            light*=mix(1.,.55+.6*teeth,smoothstep(.52,.60,w));
            rgb=vec3(.78,.92,1.)*light;
            // The inner bevel holds a line of light.
            rgb+=vec3(.20,.85,.95)*smoothstep(.16,.04,abs(w-.09))*(.12+.38*pow(max(0.,cos(a-2.25)),4.));
            // The index: a small amber lamp where the module is hinged.
            float index=length(vec2((a-.0)*1.,(w-.32)*.052));
            rgb+=vec3(1.,.56,.16)*(smoothstep(.013,.007,index)*1.0+.30*exp(-index*60.));
            float rim=smoothstep(1.,1.-px/.052*1.5,w);
            cover=mix(.70,1.,rim);
            rgb*=rim;
        }else{
            // Past the rim: dark, soft, and darker still right beside it.
            float beside=exp(-(r-1.052)*9.);
            float dim=mix(1.,.44-.28*beside,there);
            if(full>.5){
                vec3 c=soft(at,.030*there);
                float grey=dot(c,vec3(.3,.6,.1));
                rgb=mix(c,vec3(grey)*vec3(.86,.97,1.05),.45*there)*dim;
            }else{
                rgb=vec3(0.);
                cover=1.-dim;
            }
        }
    }
    // From the lower left, where the arm is: a warm blink that never reaches the middle.
    float from=length(at-vec2(-1.55,-.85));
    vec3 blink=vec3(1.,.62,.26)*fire*(.75*exp(-from*from*2.6)+.35*smoothstep(.10,.0,abs(r-1.02))*exp(-from*1.3));
    rgb+=blink;
    // Colours here are already multiplied by their cover.
    gl_FragColor=vec4(rgb,cover);
}
