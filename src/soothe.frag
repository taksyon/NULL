#version 120
// Calm the picture of nooks.frag: average four neighbours along one direction, but only
// those at about the same distance, so that no gloom leaks around the edge of a thing.
uniform sampler2D frame;
uniform vec3 target,source;     // target.z: 0 sideways, 1 up and down
void main(){
    vec2 uv=gl_FragCoord.xy/target.xy;
    vec2 go=(target.z<.5?vec2(1.,0.):vec2(0.,1.))/source.xy;
    vec2 mid=texture2D(frame,uv).xy;
    float sum=mid.x,all=1.;
    for(int i=0;i<4;i++){
        float off=i<2?float(i)-2.:float(i)-1.;
        vec2 s=texture2D(frame,uv+go*off).xy;
        float w=(abs(off)>1.5?.5:1.)*max(0.,1.-abs(s.y-mid.y)/(.03*mid.y+.02));
        sum+=s.x*w;
        all+=w;
    }
    gl_FragColor=vec4(sum/all,mid.y,0.,1.);
}
