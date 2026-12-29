#version 120
// Neon signs (neon.rs): the light of glass tubes, added to what is behind them.
// The picture holds the distance to the edge of a tube, the glow around it, which of
// two colours it has, and how much of it burns (tools/draw_signs.py).
varying vec3 p;
varying vec4 col;
varying vec3 other;
varying vec4 tag;
uniform vec3 eye,weather,quality;
uniform sampler2D signs;
uniform vec3 cut;                   // x: 1 to leave out all but the bright parts
uniform float live[9];              // which circuits have power
// SHARED_HAZE
vec3 linearColor(vec3 c){return pow(max(c,vec3(0.)),vec3(2.2));}
void main(){
    int code=int(tag.w+.5);
    int circuit=code/4;
    bool flat_=code-circuit*4>1,tubes=code-code/2*2==1;
    vec4 s=texture2D(signs,tag.xy);
    float power=tag.z*live[circuit],t=weather.x;
    // Neon hums at the frequency of the grid, too fast to see, and now and then the
    // voltage sags for everybody.
    power*=.97+.03*sin(t*31.+p.x);
    // A loose contact: the sign stutters, and sometimes stays off for a second.
    if(col.a>0.){
        float k=col.a*40.;
        float bad=clamp((sin(t*2.1+k)+sin(t*41.+k)*.6+1.3)*1.4,.06,1.);
        bad*=smoothstep(-.96,-.93,sin(t*.37+k));
        power*=bad;
    }
    vec3 tint=mix(linearColor(col.rgb),linearColor(other),s.b);
    float texel=fwidth(tag.x)*2048.;    // of the picture, per pixel of the screen
    float soft=clamp(texel*.035,.02,.5);
    vec3 rgb;
    float solid=0.;
    if(flat_){
        // Letters with an even face.
        float body=mix(smoothstep(.5-soft,.5+soft,s.r),s.a,smoothstep(1.5,3.,texel));
        solid=body;
        rgb=tint*(.03+1.7*power)*body;
    }else if(!tubes){
        rgb=tint*s.g*power*.42;
    }else{
        float body=smoothstep(.5-soft,.5+soft,s.r);
        // The gas is brightest along the middle, where one looks through most of it.
        float heart=smoothstep(.52,.70,s.r);
        float burns=smoothstep(.25,.6,s.a);
        vec3 gas=tint*2.4+(tint+.35)*heart*1.5;
        // From far away single tubes blur into their average.
        vec3 near=gas*body*burns,far=tint*s.a*3.4;
        rgb=mix(near,far,smoothstep(1.4,3.2,texel))*power;
        // Glass without light in it: grey, with a glint along the top.
        float dark=1.-burns*smoothstep(.05,.4,power);
        solid=body*mix(.25,.85,dark)*smoothstep(3.2,1.4,texel);
        rgb+=body*dark*vec3(.010,.012,.015)*(1.+2.*heart);
        // A little of the glow lies in the air in front of the wall, too.
        rgb+=tint*s.g*power*.10;
    }
    if(cut.x>.5&&max(rgb.r,max(rgb.g,rgb.b))<.25)discard;
    vec3 v=eye-p;
    float haze=hazeAt(length(v));
    rgb*=1.-haze;
    if(quality.x<=0.)rgb=pow(rgb/(1.+.55*rgb),vec3(1./2.2));
    gl_FragColor=vec4(rgb,solid*(1.-haze));
}
