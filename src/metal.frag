#version 120
// Weapons, gear and the simple people: worn steel, leather, the lights of the launcher,
// rain and blood on the blade.
#define CLEAN    // neither do weapons
#define OWN_SHADE // the launcher throws a shadow on the hand that fires it (ownshade.rs)
// SHARED_LIGHT
// SHARED_VEIL
// SHARED_CRIMSON
uniform vec3 cameraAngles,cameraPos;
varying vec3 vn,vp,p,n;
varying vec4 col;
varying vec2 meshUV;
uniform sampler2D wear,hideColor,hideSurface;
uniform bool imported;
uniform float blood;     // on the steel of the player's blade, 0..1
uniform vec2 whirl;      // the same blade flipped: how much light it catches, and where along it
float red=0.;            // and how much of this pixel it covers
float keen=0.;           // the honed last millimetre of the blade, 0..1
float along=0.;          // 0 at the guard of the blade, 1 at its point
// How much of the lamps' light lands on the wet street and the walls that polished steel
// mirrors (MIRROR), how bright the honed edge is in it (LINE), and the glint that a single
// lamp leaves on that edge (GLINT).
const float MIRROR=.22,LINE=1.1,GLINT=2.2;
// The light that the lamps and the neon of this place throw on a spot, from whatever side:
// steel that faces the ground or a wall shows the ground or the wall, and those are lit by
// them. `from` is the blade itself, which says in whose room we are. `glint` is what one
// lamp leaves on a thin round edge that runs along `way`: a short bright place where the
// lamp, the edge and the eye agree. It moves along the edge as the fist moves.
vec3 lampsAround(vec3 from,vec3 spot,vec3 way,vec3 v,out vec3 glint){
    vec3 sum=vec3(0.);
    glint=vec3(0.);
    for(int i=0;i<LAMPS;i++){
        float reach=lampAt[i].w;
        if(reach<=0.)break;
        if(any(lessThan(from,lampLow[i]))||any(greaterThan(from,lampHigh[i])))continue;
        vec3 delta=lampAt[i].xyz-spot;
        float d2=dot(delta,delta);
        float fade=clamp(1.-d2*d2/(reach*reach*reach*reach),0.,1.);
        float strength=fade*fade*2.49/(.6+d2);
        if(strength<.0002)continue;
        vec3 L=delta*inversesqrt(max(.0001,d2));
        strength*=sends(lampColor[i].w,L.y);
        sum+=lampColor[i].rgb*strength;
        float off=dot(way,normalize(normalize(lampAt[i].xyz-from)+v));
        glint+=lampColor[i].rgb*strength*pow(max(1.-off*off,0.),40.);
    }
    return sum;
}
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
// Outdoors the rain leaves drops on the steel, and some of them run down. Returns the
// slope of the water's surface in xy, and in z how much of this spot is covered.
vec3 drops(vec2 at){
    vec3 sum=vec3(0.);
    for(int i=0;i<2;i++){
        vec2 q=at*(i==0?95.:210.);
        vec2 cell=floor(q);
        vec3 dice=fract(sin(vec3(dot(cell,vec2(127.1,311.7)),dot(cell,vec2(269.5,183.3)),
                                 dot(cell,vec2(419.2,371.9))))*43758.5453);
        vec2 off=fract(q)-.5-(dice.xy-.5)*.5;
        off.y*=.75;                        // stretched a little by their weight
        float r=.10+.20*dice.z*dice.z;
        float d=length(off)/r;
        if(dice.x>.66 && d<1.) sum=vec3(off/r*d,smoothstep(1.,.8,d));
    }
    return sum;
}
// The player's blade. razor() in arsenal.rs: +y is the tip, +z the cutting edge.
// Dark along the back, ground bright towards the edge, and used a lot.
void steel(inout vec3 base,inout vec3 N,inout float rough,inout float metal,float wet){
    float t=max((p.y-.066)/.544,0.);
    float z=p.z+.022*t*t;                  // straightens the curve
    vec2 at=vec2(p.y,z);
    vec4 fine=texture2D(wear,at*vec2(1.3,9.));
    vec4 wide=texture2D(wear,at*vec2(2.1,3.4)+.37);
    // Where the grinding begins. It wanders like the line on a hardened blade.
    float line=.0052+.0016*(wide.r-.5)+.0009*sin(p.y*74.+3.*wide.g);
    float ground=smoothstep(line-.0007,line+.0009,z);
    // The last millimetre, honed again and again.
    float edge=smoothstep(.0118,.0130,z+.0022*t);
    base=mix(vec3(.150,.162,.180),vec3(.46,.49,.52),ground);
    base=mix(base,vec3(.70,.73,.75),edge);
    keen=edge;
    along=min(t,1.);
    // Scratches: long ones from the sheath, short ones across from other blades.
    float along=smoothstep(.60,.78,fine.b);
    float slant=(p.y*.55+z)*900.;
    float nick=smoothstep(.93,1.,sin(slant+6.*wide.b))*smoothstep(.62,.80,wide.g);
    base+=vec3(.13,.14,.15)*(along*.7+nick)*(1.-.5*ground);
    rough=mix(.44,.27,ground)-.09*edge+.18*(fine.g-.5);
    // Grease from gloves, and something dark that dried near the edge.
    float smear=smoothstep(.50,.72,wide.a);
    rough+=.17*smear;
    float dried=smoothstep(.60,.74,wide.r+.10*(fine.r-.5))*smoothstep(-.004,.010,z);
    base=mix(base,vec3(.060,.026,.020),dried*.62);
    rough=mix(rough,.72,dried*.8);
    metal=mix(.96,.25,dried*.7);
    if(blood>0.){
        // Fresh blood: a wet film along the edge, drawn out across the steel in streaks.
        float high=clamp((z+.015)/.031,0.,1.);
        float runs=texture2D(wear,at*vec2(7.,.9)+.61).b*.55+wide.g*.65+.25*(fine.r-.5);
        red=smoothstep(.0,.10,blood*(.42+.50*high)+runs-1.12)*smoothstep(.12,.42,t+.25*(wide.b-.5));
        // Bright where it is thin, dark where it gathers.
        float thick=smoothstep(.36,.62,texture2D(wear,at*vec2(4.,1.7)+.17).r*.6+fine.b*.4);
        base=mix(base,mix(vec3(.42,.003,.058),vec3(.13,.001,.019),thick),red*.95);
        rough=mix(rough,.17,red);
        metal=mix(metal,.05,red);
    }
    // Grinding marks run across the blade and break the reflection into streaks.
    vec3 across=normalize(gl_NormalMatrix*vec3(0.,1.,0.));
    N=normalize(N+across*((fine.b-.5)*.10+(texture2D(wear,at*vec2(23.,1.1)).g-.5)*.13*ground));
    vec3 drop=drops(at)*wet;
    N=normalize(N+(across*drop.x+normalize(gl_NormalMatrix*vec3(0.,0.,1.))*drop.y)*.75*drop.z);
    rough=mix(rough,.06,drop.z);
    rough=clamp(rough,.07,.85);
}
// The launcher on the wrist (launcher.rs). It says itself what a part is made of:
// 2 steel, 3 an edge that is rubbed bright, 4 a lamp, 5 paint, 6 rubber, ceramic or
// dirt, 7 the tip of a round, 8 fire.
void machine(float made,vec2 uv,inout vec3 base,inout float rough,inout float metal){
    vec4 fine=texture2D(wear,uv*13.);
    vec4 wide=texture2D(wear,uv*4.1+.21);
    float dirt=.5*wide.r+.5*fine.g;
    if(made==2.){
        // Dark, dull steel with oil and scratches on it.
        base*=.72+.56*dirt;
        base+=vec3(.10,.105,.11)*smoothstep(.62,.80,fine.b);
        rough=.42+.34*(fine.r-.3);
        metal=.86;
    }else if(made==3.){
        float rub=smoothstep(.34,.60,.6*wide.g+.4*fine.r);
        base*=mix(.58,1.,rub);
        rough=mix(.42,.32,rub);
        metal=.95;
    }else if(made==5.){
        // Paint that is nearly gone: steel shows where it has flaked off.
        float gone=smoothstep(.50,.56,.55*wide.b+.45*fine.r);
        base=mix(base*(.7+.4*dirt),vec3(.20,.22,.24),gone);
        rough=mix(.62,.42,gone);
        metal=.8*gone;
    }else{
        base*=.75+.5*dirt;
        rough=.8;
        metal=0.;
    }
}
void main(){
    vec3 N=normalize(vn), V=normalize(-vp);
    // The player's things during Blackout.
    if(veil.x>0.&&ghost(N,V,veilWay(vp),vec2(p.x+p.y,p.z+p.y*.6),p.y+p.z,dot(col.rgb,vec3(.33))))return;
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
    bool blade=length(col.rgb-vec3(143.,155.,163.)/255.)<.003;
    if(blade) steel(base,N,rough,metal,1.-room.a);
    float made=meshUV.y<-1.5 ? floor(.5-meshUV.y) : 0.;
    if(made>1.) machine(made,uv,base,rough,metal);
    vec3 right=vec3(cos(cameraAngles.x),0.,sin(cameraAngles.x));
    vec3 forward=vec3(right.z*cos(cameraAngles.y),sin(cameraAngles.y),-right.x*cos(cameraAngles.y));
    // The head can be tilted, see headwork.rs.
    right=right*cos(cameraAngles.z)-cross(right,forward)*sin(cameraAngles.z);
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
    rgb+=linearColor(env)*(.016+.06*metal+.18*fres)*(1.-rough)
         *(blade?2.:1.);
    if(blade){
        // Polished steel mirrors the brightest side of the sky as a soft streak. It is
        // only as strong as the light of the place.
        float streak=pow(max(dot(R,normalize(vec3(-.62,.42,-.66))),0.),mix(6.,2.5,rough));
        float here=mix(.55,.16,room.a)+.45*clamp(6.*dot(rgb,vec3(.3,.5,.2)),0.,1.);
        // The sides that look down or sideways mirror the wet street and the walls, which
        // are as bright as the lamps and the neon make them. Without this the flat that faces
        // the eyes at a sprint shows a black sky that is not there.
        vec3 down=toWorld*R,at=cameraPos+toWorld*vp,glint;
        float height=clamp(at.y-cameraPos.y+1.5,.2,1.6);
        vec3 spot=at+down*min(height/max(-down.y,.2),2.5);
        vec3 way=toWorld*normalize(gl_NormalMatrix*vec3(0.,1.,0.));
        vec3 lamps=lampsAround(at,spot,way,toWorld*V,glint);
        // Steel has no colour of its own to give: half of the lamps' colour is left. The sky
        // above the street is in the puddles too, so there is a little even far from a lamp.
        vec3 dusk=mix(vec3(.060,.075,.105),room.rgb,room.a);
        lamps=mix(lamps,vec3(dot(lamps,vec3(.3,.5,.2))),.5)+dusk*.6;
        // The dark back shows less of it than the ground part, and the far end more than
        // the end at the fist, where the hand is in the way of what could be mirrored.
        vec3 mirror=lamps*MIRROR*2.*base*mix(.45,1.,along*along)
            *smoothstep(.30,-.20,down.y)*(.35+.65*fres)*(1.-.7*rough)*(1.-.6*red);
        rgb+=mirror/(1.+16.*mirror);        // a mirror of a dim street, never a lamp
        // The honed edge is a round thing a hair wide. It catches a little of everything
        // and shows as a thin line even when both flats are dark.
        vec3 line=keen*keen*(1.-red)*(lamps*LINE+glint*GLINT);
        rgb+=line/(1.+4.*line);
        if(whirl.x>0.){
            // Flipped, a flat passes the angle at which it throws a lamp at the eye: a short
            // bright run (RUN, as a share of the blade) that travels out to the point, the
            // edge in it brightest. It is the light of this place and no lamp of its own,
            // so in a dark room there is little. Below 0 there is no run, the whole
            // blade is a little lighter (for LOW and for LIGHTNING / SOFT).
            const float RUN=.13,FLASH=1.1;
            float d=(along-whirl.y)/RUN;
            float run=whirl.y<0.?.5:.1+.9*exp(-d*d);
            vec3 caught=(lamps+vec3(.10,.115,.13)*here)*mix(base,vec3(.6),.5)
                *(whirl.x*run*FLASH*(.55+.45*keen)*(1.-.8*red));
            rgb+=caught/(1.+1.3*caught);
        }
        // Steel takes on less of the neon than paint would.
        rgb=mix(rgb,vec3(dot(rgb,vec3(.33,.5,.17))),.38*(1.-red));
        vec3 lit=vec3(2.6,2.95,3.2)*mix(base,vec3(.030),red*.65)*streak*here*(1.15-rough);
        // A flat that lies open to the sky is no white bar: the streak has its place two
        // thirds along the blade and fades towards the fist.
        lit*=mix(.42,1.,smoothstep(.05,.70,along))*(1.-.25*smoothstep(.80,1.,along));
        rgb+=lit/(1.+2.4*lit);             // bright, but never a lamp
        if(red>0.)rgb=mix(rgb,crimson(rgb,vec3(.44,.003,.060),1.3,.5),red);
    }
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

    // How much light gets into the gaps of the launcher. Its lamps shine by themselves.
    if(made>1.)rgb*=made==4. ? .07 : meshUV.x;
    if(made==4.)rgb+=linearColor(col.rgb)*1.8*meshUV.x;
    else if(made==7.)rgb+=linearColor(col.rgb)*.22*meshUV.x;
    // Fire is added to the picture. It has no outline.
    else if(made==8.)rgb=linearColor(col.rgb)*2.2*meshUV.x*pow(abs(dot(N,V)),1.7);
    else if(max(max(col.r,col.b),col.g)>.94)rgb=linearColor(col.rgb)*1.8;
    // The engraved line of the blade glows, but it is no lamp.
    if(length(col.rgb-vec3(63.,180.,171.)/255.)<.003)rgb+=linearColor(col.rgb)*.62;
    gl_FragColor=vec4(outputLight(throughAir(rgb,toWorld*V,length(vp),room.a)),1.);
}
