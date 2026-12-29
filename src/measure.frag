#version 120
// How bright is this picture? Drawn into a single pixel, which post.rs mixes with
// the value from before. Averaging the logarithm keeps one neon tube from
// counting as much as a whole dark room.
uniform sampler2D frame;
uniform vec3 target;        // target.z: how much of the new value to take
void main(){
    float sum=0.,weights=0.;
    for(int y=0;y<12;y++)for(int x=0;x<16;x++){
        vec2 uv=(vec2(float(x),float(y))+.5)/vec2(16.,12.);
        // The middle of the picture matters most.
        vec2 off=uv-.5;
        float weight=1.-1.4*dot(off,off);
        vec3 c=texture2D(frame,uv).rgb;
        // One broken pixel would stay in the memory of the eye for ever.
        if(!(c.r+c.g+c.b>=0.&&c.r+c.g+c.b<100000.))continue;
        sum+=weight*log(clamp(dot(c,vec3(.25,.6,.15)),.002,4.));
        weights+=weight;
    }
    gl_FragColor=vec4(vec3(exp(sum/max(weights,.001))),target.z);
}
