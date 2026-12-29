#version 120
// The last step: from the finished picture to the window.
// At full size this is fast approximate anti-aliasing after Timothy Lottes: find
// edges by contrast and blend along them. Flat areas are left alone and stay
// sharp. A smaller picture is also stretched here, with a curve that keeps fine
// lines crisper than plain blending does.
uniform sampler2D frame;
uniform vec3 source,target;     // sizes of the picture and of the window
float luma(vec3 c){return dot(c,vec3(.299,.587,.114));}
// Catmull-Rom interpolation. Five smooth samples stand in for sixteen pixels.
vec3 crisp(vec2 uv){
    vec2 at=uv*source.xy,mid=floor(at-.5)+.5,f=at-mid;
    vec2 w0=f*(-.5+f*(1.-.5*f)),w1=1.+f*f*(-2.5+1.5*f);
    vec2 w2=f*(.5+f*(2.-1.5*f)),w3=f*f*(-.5+.5*f);
    vec2 w12=w1+w2;
    vec2 p0=(mid-1.)/source.xy,p3=(mid+2.)/source.xy,p12=(mid+w2/w12)/source.xy;
    vec4 sum=vec4(texture2D(frame,p12).rgb,1.)*w12.x*w12.y;
    sum+=vec4(texture2D(frame,vec2(p12.x,p0.y)).rgb,1.)*w12.x*w0.y;
    sum+=vec4(texture2D(frame,vec2(p0.x,p12.y)).rgb,1.)*w0.x*w12.y;
    sum+=vec4(texture2D(frame,vec2(p3.x,p12.y)).rgb,1.)*w3.x*w12.y;
    sum+=vec4(texture2D(frame,vec2(p12.x,p3.y)).rgb,1.)*w12.x*w3.y;
    return max(sum.rgb/sum.a,vec3(0.));
}
void main(){
    vec2 px=1./source.xy;
    vec2 uv=gl_FragCoord.xy/target.xy;
    bool stretched=source.x<target.x-.5;
    vec3 mid=stretched?crisp(uv):texture2D(frame,uv).rgb;
    float m=luma(mid);
    float nw=luma(texture2D(frame,uv+vec2(-px.x,-px.y)).rgb);
    float ne=luma(texture2D(frame,uv+vec2(px.x,-px.y)).rgb);
    float sw=luma(texture2D(frame,uv+vec2(-px.x,px.y)).rgb);
    float se=luma(texture2D(frame,uv+vec2(px.x,px.y)).rgb);
    float low=min(m,min(min(nw,ne),min(sw,se)));
    float high=max(m,max(max(nw,ne),max(sw,se)));
    if(high-low<max(.03,high*.11)){
        gl_FragColor=vec4(mid,1.);
        return;
    }
    // Direction along the edge, longer for shallow angles.
    vec2 dir=vec2(-((nw+ne)-(sw+se)),(nw+sw)-(ne+se));
    float soften=max((nw+ne+sw+se)*.03125,.0078);
    float scale=1./(min(abs(dir.x),abs(dir.y))+soften);
    dir=clamp(dir*scale,vec2(-8.),vec2(8.))*px;
    vec3 a=.5*(texture2D(frame,uv-dir*.1667).rgb+texture2D(frame,uv+dir*.1667).rgb);
    vec3 b=.5*a+.25*(texture2D(frame,uv-dir*.5).rgb+texture2D(frame,uv+dir*.5).rgb);
    float l=luma(b);
    gl_FragColor=vec4(l<low||l>high?a:b,1.);
}
