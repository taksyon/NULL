#version 120
// One stroke of the arc: white-hot in the middle, violet where it cools down. `ends` are
// its two ends in pixels, `size` half its thickness at both ends and how much it is
// glowing metal instead (0..1), `power` the brightness at both ends.
// Or, if `air` is 1, a piece of the glow around it, as wide as power.z.
varying vec4 ends,power;
varying vec3 size;
uniform float air;
uniform float full;     // 1: light, developed later like a film. 0: colours of the display.
void main(){
    vec2 way=ends.zw-ends.xy,to=gl_FragCoord.xy-ends.xy;
    float t=clamp(dot(to,way)/max(dot(way,way),1e-4),0.,1.);
    float d=length(to-way*t);
    float r=mix(size.x,size.y,t),e=mix(power.x,power.y,t);
    if(air>.5){
        // All the light this piece of the line throws into the air in front of the eye.
        // The sum over many pieces is that of one long line, however it is cut.
        float wide=power.z*.14,far=max(0.,1.-d*d/(power.z*power.z));
        float all=length(way),sum;
        if(all<.5)sum=wide*wide/(d*d+wide*wide);
        else{
            float s=dot(to,way)/all,h2=max(0.,dot(to,to)-s*s),q=sqrt(h2+wide*wide);
            sum=(atan((all-s)/q)+atan(s/q))*wide/q*.318;
        }
        vec3 tint=mix(mix(vec3(.10,.11,.85),vec3(.42,.42,1.),sum),vec3(1.,.34,.07),size.z);
        // Without the film the glow would look like paint. There it is weaker and paler.
        if(full<.5)tint=mix(tint,vec3(.5,.5,.85),.4)*.22;
        gl_FragColor=vec4(tint*(e*sum*far*far),0.);
        return;
    }
    float x=d/r;
    float core=exp(-x*x*.9);
    float rim=exp(-x*.95);
    // The less current, the cooler and the more violet it is.
    vec3 white=mix(mix(vec3(.46,.42,1.),vec3(.88,.90,1.),smoothstep(.12,.75,e)),mix(vec3(1.,.20,.03),vec3(1.,.72,.34),smoothstep(.02,.30,e)),size.z);
    vec3 cool=mix(vec3(.27,.22,1.),vec3(1.,.30,.05),size.z);
    vec3 light=white*(core*e*13.)+cool*(rim*e*3.);
    if(full<.5)light=pow(light/(1.+.55*light),vec3(1./2.2));
    gl_FragColor=vec4(light,0.);
}
