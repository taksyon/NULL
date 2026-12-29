#version 120
#define CLEAN    // neither do weapons
// SHARED_LIGHT
uniform vec3 cameraAngles,cameraPos;
varying vec3 vn,vp,p,n;
varying vec4 col;
uniform sampler2D wear,hideColor,hideSurface;
uniform bool imported;
// Project in model space. Blend at curved seams, flipping the image V
// direction when converting OpenGL normal maps from top-down rows.
void leather(inout vec3 base, inout vec3 N, inout float rough){
    vec3 q=p/.4;
    vec3 w=pow(abs(normalize(n)),vec3(4.));
    w/=dot(w,vec3(1.));
    vec4 tint=texture2D(hideColor,q.zy)*w.x+
              texture2D(hideColor,q.xz)*w.y+
              texture2D(hideColor,q.xy)*w.z;
    vec3 a=texture2D(hideSurface,q.zy).rgb;
    vec3 b=texture2D(hideSurface,q.xz).rgb;
    vec3 c=texture2D(hideSurface,q.xy).rgb;
    vec3 slope=vec3(0.,.5-a.g,a.r-.5)*w.x+
               vec3(b.r-.5,0.,.5-b.g)*w.y+
               vec3(c.r-.5,.5-c.g,0.)*w.z;
    vec3 local=normalize(n);
    slope-=local*dot(local,slope);
    N=normalize(gl_NormalMatrix*(local+3.5*slope));
    rough=clamp(dot(w,vec3(a.b,b.b,c.b)),.3,.95);
    // Dye the hide while preserving the scan's luminance and cavity mask.
    base=vec3(.14,.17,.215)*dot(tint.rgb,vec3(1.,2.,1.))*1.55*tint.a;
}
void main(){
    vec3 N=normalize(vn), V=normalize(-vp);
    vec3 base=col.rgb;
    vec3 axis=abs(normalize(n));
    vec2 uv=axis.y>max(axis.x,axis.z)?p.xz:(axis.x>axis.z?p.zy:p.xy);
    vec4 grain=texture2D(wear,uv*2.7);
    vec4 scuff=texture2D(wear,uv*vec2(5.,.78));
    bool glass=length(base-vec3(8.,23.,44.)/255.)<.003;
    // Drawn half transparent: bottle glass, which is as smooth as anything gets.
    bool bottle=col.a<.75;
    float metal=bottle ? 0. : smoothstep(.10,.31,base.r);
    // Filter the weave as the undersuit recedes below one thread per pixel.
    vec2 weave=vec2(uv.x+uv.y,uv.x-uv.y)*215.;
    float thread=cos(weave.x*6.283)*cos(weave.y*6.283);
    float cloth=1.-smoothstep(.005,.022,length(base-vec3(25.,33.,51.)/255.));
    float visibility=1.-smoothstep(.18,.49,length(fwidth(weave)));
    base*=1.+cloth*(.25*thread*visibility+.34*(grain.g-.5));
    float brush=scuff.b-.5;
    float wearMask=smoothstep(.58,.83,grain.r+.2*brush);
    float rough=clamp(.69-.43*metal+.26*(grain.r-.5)+.24*brush,.16,.85);
    rough=mix(rough,.89,cloth);
    base*=.95+.34*(grain.a-.5)+.24*brush;
    base=mix(base,vec3(.49,.52,.53),wearMask*.32);
    if(bottle){base=col.rgb;rough=.13;}
    else if(!glass) N=normalize(N+vec3(brush,grain.a-.5,grain.g-.5)*.11);
    if(imported && cloth>.99) leather(base,N,rough);
    vec3 right=vec3(cos(cameraAngles.x),0.,sin(cameraAngles.x));
    vec3 forward=vec3(right.z*cos(cameraAngles.y),sin(cameraAngles.y),-right.x*cos(cameraAngles.y));
    mat3 toWorld=mat3(right,cross(right,forward),-forward);
    vec3 normal=toWorld*N;
    vec3 rgb=surfaceLight(cameraPos+toWorld*vp,normal,toWorld*V,vec4(base,1.),rough,metal);
    vec3 R=reflect(-V,N);
    float fres=pow(1.-clamp(abs(dot(N,V)),0.,1.),4.);
    vec3 env=mix(vec3(.035,.055,.10),vec3(.48,.60,.74),smoothstep(-.12,.64,R.y));
    env+=vec3(.08,.60,.82)*pow(max(R.x,0.),8.);
    env+=vec3(.84,.16,.29)*pow(max(-R.x,0.),8.);
    float band=abs(dot(R,normalize(vec3(.38,1.,-.25)))-.49);
    env+=vec3(.82,.9,1.05)*(1.-smoothstep(.014,.02+rough*.31,band));
    // The city glow only reaches things that are outside.
    env*=1.-.75*room.a;
    rgb+=linearColor(env)*(.016+.06*metal+.18*fres)*(1.-rough);
    float phase=R.y*6.+R.x*.65;
    float aa=clamp(fwidth(phase),.015,.3);
    if(bottle){
        // Light falls through it: the far wall of the bottle glows in its own
        // colour, strongest where one looks straight in.
        float through=1.-abs(dot(N,V));
        rgb+=linearColor(env)*(.03+.5*fres)+rgb*1.6*through*through;
    }
    if(glass){
        // Smoked dielectric lens with a reflected bank of strip lights.
        float strips=abs(fract(phase)-.5);
        float light=(1.-smoothstep(.055,.055+aa,strips))*smoothstep(.35,.95,R.z);
        rgb=linearColor(col.rgb*.38+(env+light*vec3(.36,.69,.86))*(.38+.62*fres));
    }

    if(max(max(col.r,col.b),col.g)>.94)rgb=linearColor(col.rgb)*1.8;
    gl_FragColor=vec4(outputLight(throughAir(rgb,toWorld*V,length(vp),room.a)),1.);
}
