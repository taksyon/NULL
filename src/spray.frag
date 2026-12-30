#version 120
// A drop of blood or water in the air. In front a head that keeps no exact shape, behind it
// the thread it is still pulling out of the wound: some hang on a hair, some on a rope. An
// eye sees the head smeared over the way it went meanwhile: thick and dense where it is now,
// thin and pale where it was. The thread lies along that way and stays nearly as it is.
varying vec4 at,colour;
varying vec3 drawn;
uniform float plain;    // 1 without the bright picture: LOW quality
void main(){
    float went=drawn.x,thread=drawn.y,soft=at.z;
    float water=step(1.,at.w),luck=fract(at.w);
    // It trembles, the thread more towards its end.
    float x=at.x,s=clamp((x-went*.5)/max(thread+went*.5,.01),0.,1.);
    float y=at.y+sin(x*.55+luck*40.)*.30*s;
    // Nothing that is torn out of a wound is smooth: knots and necks, on each side others.
    float side=y<0.?0.:2.1;
    float knots=.6*sin(x*.71+luck*61.+side)+.4*sin(x*1.63+luck*113.+side*1.7);
    // Where it has been for a moment only, just its middle is still to be seen.
    float ago=clamp(x/max(went,.01),0.,1.),fast=smoothstep(.5,3.,went);
    float slim=1.-fast*(.08+.62*ago)*(1.-.30*knots);
    float beyond=x<0.?x*(1.-.35*fast):max(x-went,0.);
    float turn=atan(y,-beyond+.001);
    float d=length(vec2(beyond,y/slim))*(1.+(.13*sin(turn*2.+luck*50.)+.08*sin(turn*3.+luck*90.))/(1.+went*.4));
    float head=(1.-smoothstep(1.-soft,1.,d))*(1.-fast*ago*(.30+.30*ago-.22*knots))*min(1.,6./(went*.5+3.));
    float rope=smoothstep(.45,.80,luck);
    float w=mix(mix(.40,.04,sqrt(s)),mix(.80,.16,s),rope)*(.85+.35*knots);
    float line=(1.-smoothstep(w*(1.-soft),w+.03,abs(y)))*smoothstep(1.,.7,s)*step(0.,x);
    float cover=max(head,line*(.9-.25*rope*s))*colour.a;
    if(cover<.004)discard;
    // Light goes through its rim and is held back in the middle.
    float rim=min(1.,min(d*d,1.4*abs(y)/max(w,.01)));
    vec3 body=mix(mix(vec3(.21,.0010,.0120),vec3(.50,.0030,.0330),rim),vec3(.55,.62,.70)*(.35+.65*rim),water);
    // One bright point where it mirrors a lamp, somewhere above. Flying it becomes a line.
    vec2 up=vec2(-sin(drawn.z),cos(drawn.z))*.42;
    float shine=smoothstep(.30,.04,length(vec2(beyond,(y-up.y*slim)*(1.+fast)+min(up.x,0.)*(1.-fast))))*(1.-.7*soft)*(1.-.6*ago)*(.8+.5*knots*fast)/(1.+went*.12);
    // It stays crimson in every light and only its bright line has the colour of the lamp.
    vec3 light=mix(vec3(dot(colour.rgb,vec3(.4,.4,.2))),colour.rgb,mix(.35,1.,water));
    vec3 rgb=body*light+colour.rgb*shine*mix(.50,1.4,water);
    // Water shows the whole sky upside down, and there is always some neon in that. Blood
    // is red even where there is no light.
    rgb+=mix(vec3(.026,.0002,.0019)*(.6+.4*rim),vec3(.055,.070,.088)*(.4+rim+3.*shine),water);
    if(plain>.5)rgb=pow(rgb/(1.+.55*rgb),vec3(1./2.2));
    gl_FragColor=vec4(rgb,1.)*cover;
}
