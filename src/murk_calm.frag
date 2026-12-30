#version 120
// Calm the picture of murk.frag: average four neighbours along one direction, but only
// those at about the same distance, so that no haze leaks around the edge of a thing.
uniform sampler2D frame,nooks;
uniform vec3 target;        // size. z: 0 sideways, 1 up and down
void main(){
    vec2 uv=gl_FragCoord.xy/target.xy;
    vec2 go=(target.z<.5?vec2(1.,0.):vec2(0.,1.))/target.xy;
    float mid=texture2D(nooks,uv).y;
    vec3 sum=texture2D(frame,uv).rgb;
    float all=1.;
    for(int i=0;i<4;i++){
        float off=i<2?float(i)-2.:float(i)-1.;
        vec2 at=uv+go*off;
        // Haze changes slowly with depth, so this may be more generous than soothe.frag.
        float w=(abs(off)>1.5?.5:1.)*max(0.,1.-abs(texture2D(nooks,at).y-mid)/(.12*mid+.05));
        sum+=texture2D(frame,at).rgb*w;
        all+=w;
    }
    gl_FragColor=vec4(sum/all,0.);
}
