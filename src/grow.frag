#version 120
// Double a picture with a soft 3x3 brush. The result is added to the target.
uniform sampler2D frame;
uniform vec3 target,source;     // target.z is the strength
void main(){
    vec2 uv=gl_FragCoord.xy/target.xy;
    vec2 px=1./source.xy;
    vec3 sum=texture2D(frame,uv).rgb*4.;
    sum+=2.*(texture2D(frame,uv+vec2(px.x,0.)).rgb+texture2D(frame,uv-vec2(px.x,0.)).rgb
            +texture2D(frame,uv+vec2(0.,px.y)).rgb+texture2D(frame,uv-vec2(0.,px.y)).rgb);
    sum+=texture2D(frame,uv+px).rgb+texture2D(frame,uv-px).rgb
        +texture2D(frame,uv+vec2(px.x,-px.y)).rgb+texture2D(frame,uv-vec2(px.x,-px.y)).rgb;
    gl_FragColor=vec4(sum/16.*target.z,1.);
}
