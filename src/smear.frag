#version 120
// One streak of the wet road: the picture half as large, blurred up and down but hardly
// sideways. See puddle.rs.
uniform sampler2D from;
uniform vec2 target;    // size of the result
uniform vec2 reach;     // from one place it looks at to the next, as a part of the picture
void main(){
    vec2 uv=gl_FragCoord.xy/target;
    vec4 sum=vec4(0.);
    float far=0.;
    for(int i=-6;i<=6;i++){
        float x=float(i);
        vec4 c=texture2D(from,uv+reach*x);
        // Nothing above the horizon counts.
        float w=exp(-x*x*.085)*step(0.,c.a);
        sum+=vec4(c.rgb,1.)*w;
        far+=min(c.a,60.)*w;
    }
    gl_FragColor=sum.a>0.?vec4(sum.rgb,far)/sum.a:vec4(0.,0.,0.,-1.);
}
