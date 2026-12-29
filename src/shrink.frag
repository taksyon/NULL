#version 120
// Halve a picture. The first step (target.z = 1) also keeps only what is bright
// enough to dazzle.
uniform sampler2D frame;
uniform vec3 target,source;
vec3 at(vec2 uv){
    vec3 c=min(texture2D(frame,uv).rgb,vec3(12.));
    if(target.z<.5)return c;
    float l=max(c.r,max(c.g,c.b));
    c*=smoothstep(.45,1.6,l);
    // Tiny sparks would flicker while moving, so very bright spots count less.
    return c/(1.+.25*l);
}
void main(){
    vec2 uv=gl_FragCoord.xy/target.xy;
    vec2 px=1./source.xy;
    vec3 sum=at(uv)*4.;
    sum+=at(uv+px)+at(uv-px)+at(uv+vec2(px.x,-px.y))+at(uv-vec2(px.x,-px.y));
    gl_FragColor=vec4(sum/8.,1.);
}
