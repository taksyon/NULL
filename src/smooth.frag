#version 120
// The last step: from the finished picture to the window.
// At full size this is fast approximate anti-aliasing after Timothy Lottes: find
// edges by contrast, follow them to both ends, and blend the stairs in between into
// a line. Flat areas are left alone and get a trace of sharpening instead. A smaller
// picture is also stretched here, with a curve that keeps fine lines crisper than
// plain blending does.
uniform sampler2D frame;
#define KEEN .30                // how much more bite such a picture needs to look the same
uniform vec3 source,target;     // sizes of the picture and of the window
uniform float moment;           // a new number for every picture, moves the grain
uniform float averaged;         // 1: alpha says how calm steady.frag has made a pixel
uniform float grown;            // 1: steady.frag has made it out of smaller pictures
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
// Fine noise that never looks like a pattern, 0..1.
float speck(vec2 at){
    vec3 p=fract(vec3(at.xyx)*.1031);
    p+=dot(p,p.yzx+33.33);
    return fract((p.x+p.y)*p.z);
}
// The grain of film: a trace of it in dark tones, nothing where there is plenty of light. The
// last bit of it is there for the display: it hides the steps between two dark colours.
vec3 grain(vec3 c){
    vec2 at=floor(gl_FragCoord.xy)+moment*vec2(5.588,3.137);
    float n=speck(at)+speck(at+71.7)-1.;
    float l=luma(c);
    return c+n*(1./255.+.0055*smoothstep(0.,.10,l)*(1.-smoothstep(.18,.60,l)));
}
void main(){
    vec2 px=1./source.xy;
    vec2 uv=gl_FragCoord.xy/target.xy;
    bool stretched=source.x<target.x-.5;
    vec3 mid=stretched?crisp(uv):texture2D(frame,uv).rgb;
    bool calm=averaged*texture2D(frame,uv).a>.8;
    float m=luma(mid);
    vec3 cn=texture2D(frame,uv+vec2(0.,px.y)).rgb,cs=texture2D(frame,uv-vec2(0.,px.y)).rgb;
    vec3 ce=texture2D(frame,uv+vec2(px.x,0.)).rgb,cw=texture2D(frame,uv-vec2(px.x,0.)).rgb;
    float n=luma(cn),s=luma(cs),e=luma(ce),w=luma(cw);
    float low=min(m,min(min(n,s),min(e,w))),high=max(m,max(max(n,s),max(e,w)));
    float range=high-low;
    // Sharpen a little, never beyond what the neighbours show. Where the contrast is
    // strong already, nothing is left to do.
    float bite=(calm?mix(.22,KEEN,grown):.16)*(1.-smoothstep(.10,.45,range));
    vec3 keen=clamp(mid+(mid-.25*(cn+cs+ce+cw))*bite*4./(1.+bite),
        min(mid,min(min(cn,cs),min(ce,cw))),max(mid,max(max(cn,cs),max(ce,cw))));
    // Where many pictures were averaged, there are no stairs left to look for.
    if(calm||range<max(.028,high*.11)){
        gl_FragColor=vec4(grain(keen),1.);
        return;
    }
    float nw=luma(texture2D(frame,uv+vec2(-px.x,px.y)).rgb),ne=luma(texture2D(frame,uv+px).rgb);
    float sw=luma(texture2D(frame,uv-px).rgb),se=luma(texture2D(frame,uv+vec2(px.x,-px.y)).rgb);
    // Does the edge run sideways or upwards?
    float flat_=abs(nw+sw-2.*w)+2.*abs(n+s-2.*m)+abs(ne+se-2.*e);
    float steep=abs(nw+ne-2.*n)+2.*abs(w+e-2.*m)+abs(sw+se-2.*s);
    bool level=flat_>=steep;
    // On which side of this pixel does it lie?
    float a=level?s:w,b=level?n:e;
    float da=abs(a-m),db=abs(b-m);
    float side=da>=db?-1.:1.;
    float edge=.5*(m+(da>=db?a:b)),slope=.25*max(da,db);
    vec2 across=(level?vec2(0.,px.y):vec2(px.x,0.))*side;
    vec2 along=level?vec2(px.x,0.):vec2(0.,px.y);
    // Walk along the edge both ways until it ends, with growing steps.
    vec2 start=uv+across*.5;
    float back=0.,ahead=0.,endBack=0.,endAhead=0.;
    bool doneBack=false,doneAhead=false;
    for(int i=0;i<9;i++){
        float go=i<4?1.:i<6?2.:i<8?4.:8.;
        if(!doneBack){
            back+=go;
            endBack=luma(texture2D(frame,start-along*back).rgb)-edge;
            doneBack=abs(endBack)>=slope;
        }
        if(!doneAhead){
            ahead+=go;
            endAhead=luma(texture2D(frame,start+along*ahead).rgb)-edge;
            doneAhead=abs(endAhead)>=slope;
        }
        if(doneBack&&doneAhead)break;
    }
    // The nearer end says how much of the neighbour this pixel should show.
    bool first=back<ahead;
    float end=first?endBack:endAhead;
    float shift=(end<0.)!=(m-edge<0.)?.5-min(back,ahead)/(back+ahead):0.;
    // Single bright pixels and thin wires are softened too, but only by half.
    float mean=(2.*(n+s+e+w)+nw+ne+sw+se)/12.;
    float lone=smoothstep(0.,1.,min(1.,abs(mean-m)/range));
    shift=max(shift,lone*lone*.5);
    vec3 done=shift<.02?keen:stretched?mix(mid,texture2D(frame,uv+across).rgb,shift)
        :texture2D(frame,uv+across*shift).rgb;
    gl_FragColor=vec4(grain(done),1.);
}
