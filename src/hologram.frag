#version 120
// The player as a hologram (BLACKOUT), second half: lays the sheet that hologram.rs had
// drawn (see veil.glsl for what is on it) over the picture. What is behind the body
// stays visible, bent a little as through thin glass. Of the body itself remain its
// outline, scan lines, a few folds and edges, and now and then a slice that slips.
uniform sampler2D sheet;   // the player
uniform sampler2D behind;  // the picture without the player
uniform sampler2D deep;    // how far away what is on the sheet is
uniform vec4 size;         // xy: 1 / size of these three. z: pixels per centimetre.
                           // w: how hot the edge is where an attack burns it away
uniform vec4 box;          // the part of the picture with the body, in pixels
uniform vec4 beat;         // x: seconds, y: 1 without flicker, z: 1 for LOW, w: 1 to lay
                           // the solid pieces instead of the hologram
// In FULL the picture's fourth channel gets 0 here: smooth.frag has to look for stairs.
uniform float strong;      // brightness of the whole hologram, normally 1
float luck(vec2 q){
    vec3 t=fract(vec3(q.xyx)*.1031);
    t+=dot(t,t.yzx+33.33);
    return fract((t.x+t.y)*t.z);
}
vec4 on(vec2 at){return texture2D(sheet,at*size.xy);}
bool ghostly(vec4 s){return s.a>1.5;}
bool solid(vec4 s){return s.a>.5&&s.a<1.5;}
// How bright the seam between solid and hologram is here: it breaks up and wanders.
float seam(vec2 from,float cm){
    vec2 q=floor(from/max(cm*1.6,3.));
    float now=luck(q+floor(beat.x*(beat.y>.5?0.:14.))*3.);
    return max(size.w*.7,smoothstep(.35,.95,now));
}
void main(){
    vec2 at=gl_FragCoord.xy;
    float cm=size.z;
    // Here and there a slice of the body slips sideways for one or two pictures.
    float slip=0.;
    if(beat.y<.5)for(int i=0;i<3;i++){
        vec2 k=vec2(floor(beat.x*(i==2?11.:26.))+float(i)*511.,float(i)*7.+2.);
        if(luck(k)>.15)continue;
        float half_=cm*mix(.4,4.2,pow(luck(k+vec2(3.,11.)),2.));
        float far=luck(k+vec2(9.,4.))-.5;
        if(abs(at.y-mix(box.y,box.w,luck(k+vec2(5.,1.))))<half_)slip=(far+sign(far)*.2)*cm*(i==2?6.:12.);
    }
    // Every second or so the picture of the body tears: for a moment wide slices of it slip
    // far, some in the wrong colour. Less far for the hands right in front of the eyes.
    float torn=0.;
    float turn=floor(beat.x/1.3),since=beat.x-(turn+.75*luck(vec2(turn,31.)))*1.3;
    if(beat.y<.5&&since>0.&&since<.12+.16*luck(vec2(turn,37.))){
        float reach=mix(24.,9.,smoothstep(.005,.013,cm*size.y));
        for(int i=0;i<5;i++){
            vec2 k=vec2(floor(beat.x*17.)+float(i)*311.,float(i)*5.+60.);
            float half_=cm*reach*mix(.06,.26,luck(k+vec2(3.,11.)));
            float far=luck(k+vec2(9.,4.))-.5;
            if(abs(at.y-mix(box.y,box.w,luck(k+vec2(5.,1.))))<half_){
                slip=(far+sign(far)*.15)*cm*reach;
                torn=1.+step(.6,luck(k+vec2(2.,8.)));
            }
        }
    }
    vec2 from=at-vec2(slip,0.);
    vec4 s=on(from);
    float d=max(1.,cm*.09);
    vec4 r=on(from+vec2(d,0.)),l=on(from-vec2(d,0.)),u=on(from+vec2(0.,d)),o=on(from-vec2(0.,d));
    vec3 cyan=vec3(.16,.80,1.);
    if(beat.w>.5){
        if(!solid(s))discard;
        // The cut glows where the hologram begins.
        float cut=float(ghostly(r)||ghostly(l)||ghostly(u)||ghostly(o));
        // Only parts of the cut are lit, or it would look like a drawing.
        cut*=seam(from,cm);
        vec3 hot=mix(cyan,vec3(.75,1.,1.),size.w);
        gl_FragColor=vec4(s.rgb+hot*cut*(beat.z>.5?.35+.4*size.w:.10+.75*size.w),beat.z);
        gl_FragDepth=texture2D(deep,from*size.xy).r;
        return;
    }
    gl_FragDepth=0.;
    // How strong the light of the hologram is, next to what is behind it.
    vec3 back=texture2D(behind,at*size.xy).rgb;
    float bright=dot(back,vec3(.3,.55,.15));
    float unit=beat.z>.5?.28+.30*bright:.080+.75*bright/(1.+2.*bright);
    unit*=strong;
    if(!ghostly(s)){
        if(solid(s))discard;
        // Specks that come off the body and rise a little before they go out.
        float wide=max(cm*4.5,9.);
        vec2 cell=floor(at/wide);
        float own=luck(cell+7.),life=beat.x*(.35+.6*own)+own*9.;
        vec2 k=cell+floor(life)*vec2(13.,29.);
        life=fract(life);
        vec2 birth=(cell+vec2(.2+.6*luck(k),.1+.35*luck(k+3.)))*wide;
        vec2 now=birth+vec2((luck(k+5.)-.5)*.3,.5*life)*wide;
        vec2 off=abs(at-now);
        if(luck(k+8.)>.30||max(off.x,off.y)>max(cm*.10,.8)||!ghostly(on(birth)))discard;
        vec3 ink=luck(k+15.)>.84?vec3(1.,.22,.72):cyan;
        gl_FragColor=vec4(back+ink*unit*1.6*(1.-life)*(1.-life),beat.z);
        return;
    }
    // Pixels that drop out, in small swarms.
    vec2 cell=floor(from/max(cm*.42,2.));
    float when=beat.y>.5?0.:floor(beat.x*(5.+7.*luck(cell)));
    float swarm=luck(floor(cell/9.)+floor(beat.x*(beat.y>.5?0.:3.)));
    float there=step(.03+.30*smoothstep(.72,1.,swarm),luck(cell*1.7+when));
    // Seen along its surface the body is there, seen straight on it is nearly not.
    float edge=1.-sqrt(max(0.,1.-dot(s.xy,s.xy)));
    float rim=pow(edge,1.5);
    // Creases of plates and folds, and the outline.
    float crease=0.;
    if(ghostly(r)&&ghostly(l))crease+=length(r.xy-l.xy);
    if(ghostly(u)&&ghostly(o))crease+=length(u.xy-o.xy);
    crease=smoothstep(.35,1.1,crease);
    float border=float(r.a<.5||l.a<.5||u.a<.5||o.a<.5);
    float cut=float(solid(r)||solid(l)||solid(u)||solid(o))*seam(from,cm);
    float light=s.a-2.;
    float glow=(.05+.07*light+.62*rim+.30*crease)*s.b+.42*border;
    // Parts of it are weaker than others, and that wanders.
    vec2 q=from/(cm*11.);
    glow*=.72+.28*sin(q.x*1.3+beat.x*.7+2.*sin(q.y*.9-beat.x*.5));
    glow=glow*there+1.4*cut;
    // Every other second the whole thing nearly fails for an instant.
    if(beat.y<.5&&luck(vec2(floor(beat.x*22.),77.))>.955)glow*=.35;
    // The world behind, bent like through thin glass.
    vec2 bend=s.xy*edge*clamp(cm*.55,2.,9.);
    back.r=texture2D(behind,(at-bend*1.25)*size.xy).r;
    back.g=texture2D(behind,(at-bend)*size.xy).g;
    back.b=texture2D(behind,(at-bend*.75)*size.xy).b;
    // One slice in a while has the wrong colour.
    float row=floor(from.y/max(cm*.8,3.));
    vec3 ink=torn>1.5||luck(vec2(row,floor(beat.x*(beat.y>.5?.5:7.))))>.982?vec3(1.,.24,.74):cyan;
    glow*=1.+.6*min(torn,1.);
    gl_FragColor=vec4(back*(1.-.16*rim*there)+ink*glow*unit,beat.z);
}
