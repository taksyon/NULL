#version 120
#extension GL_ARB_shader_texture_lod : enable
// What the road mirrors, with the light that belongs to it. See puddle.rs.
//
// The street upside down says what is there and how far away. The picture of the last
// frame says how it is lit, if it was in view. That one also knows people and all the
// things that are too small to be drawn twice.
uniform sampler2D raw,depthMap;
uniform vec3 target;                // size of this picture
uniform vec3 eye,ahead,right,up;    // the camera; right and up reach to the rim of the picture
// SHARED_HAZE
// SHARED_ECHO
void main(){
    vec2 uv=gl_FragCoord.xy/target.xy;
    vec2 n=uv*2.-1.;
    vec3 d=ahead+n.x*right+n.y*up;
    // Above the horizon there is no road. The streaks leave such places out.
    if(d.y>-.0008){gl_FragColor=vec4(0.,0.,0.,-1.);return;}
    float k=-eye.y/d.y;                             // how far along `d` the road is
    vec3 road=vec3(eye.x+d.x*k,.0,eye.z+d.z*k);
    float long_=length(d);
    vec3 r=vec3(d.x,-d.y,d.z)/long_;
    float t=texture2D(depthMap,uv).r;
    float s=t>.99999?400.:max(.05/(1.-t*(1.-.05/250.))-k,0.)*long_;
    vec3 rgb=t>.99999?nightAir(r):texture2D(raw,uv).rgb;
    float dist=k*long_;
    if(echoEye.w>0.){
        float trust=0.;
        vec3 at,lit_=vec3(0.);
        // Somebody may stand in between: people and things are not in the rough picture.
        float go=.10+.012*dist,last=0.,hit=0.,end=min(s-.10,18.);
        for(int i=0;i<13;i++){
            if(go>end)break;
            at=echoSpace(road+r*go);
            if(at.z<.05||at.x<0.||at.x>1.||at.y<0.||at.y>1.)break;
            float behind=at.z-texture2D(echo,at.xy).a;
            if(behind>.03+.004*at.z&&behind<.40+(go-last)*1.2){hit=1.;break;}
            last=go;
            go=go*1.33+.07;
        }
        if(hit>.5){
            float low=last,high=go;
            for(int i=0;i<4;i++){
                go=.5*(low+high);
                at=echoSpace(road+r*go);
                if(at.z>texture2D(echo,at.xy).a)high=go;else low=go;
            }
            at=echoSpace(road+r*high);
            vec4 found=texture2D(echo,at.xy);
            trust=1.-smoothstep(.25,.9,abs(at.z-found.a));
            lit_=found.rgb;
            if(trust>.5)s=high;
        }
        if(trust<.5){
            // The thing itself, if nothing stood in front of it in the last picture.
            at=echoSpace(road+r*min(s,220.));
            if(at.z>.05){
                vec4 found=texture2D(echo,clamp(at.xy,0.,1.));
                float off=s>200.?(found.a>150.&&found.a<800.?0.:9.):abs(at.z-found.a)/(.10+.02*at.z);
                trust=1.-smoothstep(.6,1.6,off);
                lit_=found.rgb;
            }
        }
        // Towards the rim of the picture it fades into the rough colours.
        vec2 edge=smoothstep(vec2(0.),vec2(.06,.08),.5-abs(at.xy-.5));
        rgb=mix(rgb,lit_,trust*edge.x*edge.y);
    }
    if(!(rgb.r+rgb.g+rgb.b<100.))rgb=vec3(0.);
    gl_FragColor=vec4(min(rgb,vec3(8.)),s);
}
