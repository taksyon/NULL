#version 120
// Halve a picture for the glow. Every part of the picture takes part, with no hard
// limit: a real lens scatters a little of all light. Nine samples in
// overlapping squares keep small lights from flickering while they move.
uniform sampler2D frame;
uniform vec3 target,source;     // target.z = 1 in the first step
vec4 at(vec2 uv){
    vec3 c=min(texture2D(frame,uv).rgb,vec3(12.));
    if(target.z<.5)return vec4(c,1.);
    float l=max(c.r,max(c.g,c.b));
    // A broken value (a division by zero somewhere in the scene) must not spread
    // into a black square.
    if(!(c.r+c.g+c.b>=0.&&c.r+c.g+c.b<1000.))return vec4(0.,0.,0.,1.);
    // Lamps and neon tubes are painted much dimmer than real ones are next to a dark
    // wall. The lens gets to see more of their true strength.
    c*=1.+6.*smoothstep(.9,3.2,l);
    // Dim light scatters less than it should, or black corners would turn milky.
    c*=.35+.65*l/(l+.06);
    // Tiny sparks count less, or each raindrop would sparkle.
    float w=1./(1.+.12*l);
    return vec4(c*w,w);
}
void main(){
    vec2 uv=gl_FragCoord.xy/target.xy;
    vec2 px=1./source.xy;
    vec4 sum=at(uv)*4.;
    sum+=4.*(at(uv+px)+at(uv-px)+at(uv+vec2(px.x,-px.y))+at(uv-vec2(px.x,-px.y)));
    sum+=2.*(at(uv+vec2(2.*px.x,0.))+at(uv-vec2(2.*px.x,0.))
            +at(uv+vec2(0.,2.*px.y))+at(uv-vec2(0.,2.*px.y)));
    gl_FragColor=vec4(sum.rgb/sum.a,1.);
}
