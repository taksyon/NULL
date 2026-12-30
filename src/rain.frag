#version 120
// A streak of falling water, or the crown where one has hit something (downpour.rs).
varying vec3 p;
varying vec2 q;
varying vec4 light;
varying float kind;
uniform vec3 quality;
uniform sampler2D roofs;    // how high the highest cover is above every spot
uniform vec4 lot;           // the ground that picture covers: corner, size
void main(){
    float a;
    if(kind<1.5){
        // Roofs keep it out.
        vec2 at=(p.xz-lot.xy)/lot.zw;
        float cover_=all(greaterThan(at,vec2(0.)))&&all(lessThan(at,vec2(1.)))?texture2D(roofs,at).r:-60.;
        if(p.y<cover_)discard;
        a=(1.-q.x*q.x)*(1.-q.y*q.y);
    }else{
        // Droplets on their way out of the crown.
        float age=kind-2.;
        vec2 c=vec2(abs(q.x),q.y);
        float ring=length((c-vec2(.25+.45*age,.12))*vec2(1.,1.6));
        float jump=length(c-vec2(.18+.62*age,.15+1.9*age*(1.05-age)));
        a=smoothstep(.20,.05,ring)*(1.-age)*.55+smoothstep(.16,.04,jump)+.5*smoothstep(.13,.03,length(c-vec2(0.,.2+2.6*age*(.95-age))));
    }
    a*=light.w;
    vec3 rgb=light.rgb*a;
    // Without the last passes nothing else turns light into display colours. This is what a
    // streak adds to a picture that is already dark.
    if(quality.x<=0.)rgb=pow(rgb/(1.+.55*rgb)+.03,vec3(1./2.2))-.203;
    gl_FragColor=vec4(rgb,a*.16);
}
