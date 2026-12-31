#version 120
// Several materials in one program so that an armoured guard is a single draw call. The
// fourth number of a corner's colour says which one:
//   textured  skin, hair and clothes from the avatar's atlas (0)
//   parts     plates, straps and weapons of the guards, painted by tools/guard_paint.py (.24),
//             the glass of their visors (.35) and their status lights (.45)
//   armour    flat colours with procedural wear, matching metal.frag (.5 to 1)
//   the suit  of the player has a list of its own, see suit.glsl
varying vec3 p,n,local;
varying vec2 meshUV;
varying vec4 col;
varying vec4 shade;        // What the person's own arms, legs and head cover. See actor.vert.
varying vec2 region;       // x: on the arms, neck or head, y: on a hand.
uniform vec4 alive;        // Breath, eyes shut, where they look.
uniform sampler2D paint;   // RGB colour, A opacity.
uniform sampler2D finish;  // R roughness, G normal Y, B metal, A normal X.
uniform sampler2D before;  // The pictures so far, averaged (steady.rs): what a visor mirrors.
uniform vec2 weather;      // Seconds, and how hard it rains where there is no roof.
uniform sampler2D wear;    // The engine's tiling grunge map.
uniform vec3 eye;
uniform vec3 torn;         // See actor.vert.
uniform vec3 number;       // x: tells steady.frag who this is, 0 for nobody
varying float slice;
uniform vec4 lantern;      // Middle of an umbrella shaft, and its strength. Below zero
                           // it is the status light of a guard, a point.
uniform vec3 lanternColor;
uniform vec3 rim;          // Light along the edges of machines that can be hacked.
uniform vec4 dye;          // RGB clothing tint. A is where the body map ends in U, and 3 for the player.
#define CLEAN    // people carry no scorch marks (lighting.glsl)
#define OWN_SHADE // but shadows of their own arms and heads (ownshade.rs)
#define PERSON   // and light falls on them the way illuminate() below says
// SHARED_LIGHT
// SHARED_SCAN
// SHARED_VEIL

// Tangent-space normal without stored tangents. Screen derivatives of position
// and uv give the directions in which U and V grow, as in prop.frag.
vec3 bumped(vec3 N,vec2 slope){
    vec3 dx=dFdx(p),dy=dFdy(p);
    vec2 sx=dFdx(meshUV),sy=dFdy(meshUV);
    float det=sx.x*sy.y-sy.x*sx.y;
    vec3 t=dx*sy.y-dy*sx.y;
    if(abs(det)<1.e-12 || dot(t,t)<1.e-16) return N;
    vec3 T=normalize(t-N*dot(N,t))*sign(det);
    vec3 B=normalize(cross(N,T));
    if(dot(B,(dy*sx.x-dx*sy.x)*sign(det))>0.)B=-B;
    return normalize(T*slope.x+B*slope.y+N*sqrt(max(.05,1.-dot(slope,slope))));
}

// What the pixel is made of, for illuminate(). main() fills it in.
float skin=0.;             // Light goes in, spreads, and comes out reddish.
float thin=0.;             // Ears, nose and fingers: light even comes out on the other side.
float hair=0.;             // Shines across the strands.
float fuzz=0.;             // Wool and cotton: tiny fibres catch the light at the edges.
float coat=0.,coatRough=.3;// A thin wet, oily or polished layer on top, and how dull it is.
vec3 smoothN;              // Normal without the small bumps.
vec3 strand;               // The way the hairs run.
vec3 hairColor;
float gloss=1.;            // Smooth hair shines, curls hardly do.

// One highlight: how much light from L a surface throws towards V.
vec3 lobe(vec3 N,vec3 V,vec3 L,vec3 f0,float rough){
    float nl=dot(N,L);
    if(nl<=0.)return vec3(0.);
    vec3 H=normalize(V+L);
    float nh=clamp(dot(N,H),0.,1.),nv=max(dot(N,V),.12);   // no sparks along the outline
    float a=rough*rough,a2=a*a;
    float d=nh*nh*(a2-1.)+1.;
    float vis=.5/max(.0001,nl*sqrt(nv*nv*(1.-a2)+a2)+nv*sqrt(nl*nl*(1.-a2)+a2));
    return nl*a2/(3.14159265*d*d)*vis*fresnel(f0,dot(H,V));
}
// Every lamp, flashlight, flash and the moon arrive here, one after another
// (lighting.glsl), so people stand in exactly the light of the wall behind them.
vec3 illuminate(vec3 N,vec3 V,vec3 L,vec3 diffuse,vec3 f0,float rough){
    // The own head, arms and legs in the way.
    float free=1.-clamp(dot(L,shade.xyz)*1.15,0.,.88)*(1.-ownKnown);
    float nl=dot(N,L),nv=clamp(dot(N,V),0.,1.);
    vec3 sum=vec3(0.);
    if(nl<-.35&&thin<.02)return sum;    // nothing reaches this side
    if(diffuse.r+diffuse.g+diffuse.b>0.){
        // Red light wanders furthest under the skin. It blurs the bumps the most and
        // creeps the furthest past the border of light and shadow.
        float soft=dot(smoothN,L);
        vec3 facing=mix(vec3(nl),vec3(mix(nl,soft,.45),mix(nl,soft,.18),mix(nl,soft,.05)),skin);
        vec3 wrap=mix(vec3(.10*fuzz+.30*hair),vec3(.21,.11,.075),skin);
        vec3 lit=max((facing+wrap)/(1.+wrap),0.);
        lit*=mix(vec3(1.),lit,wrap*1.2);
        // From behind through ears, the sides of the nose and fingers.
        lit+=thin*vec3(.85,.17,.07)*(max(-soft,0.)*.35+pow(max(-dot(V,L),0.),3.)*.8);
        sum+=diffuse/3.14159265*lit*(1.-.10*skin);
        if(fuzz>0.){
            float edge=1.-nv;
            sum+=fuzz*(diffuse*.55+.0035)*edge*edge*edge*clamp(nl*.7+.3,0.,1.);
        }
    }
    if(f0.r+f0.g+f0.b>0.){
        if(hair>.02){
            // Two bands across the strands: a sharp one from the surface, and a wide
            // one in the colour of the hair, from light that went through it.
            vec3 H=normalize(V+L);
            float t1=dot(normalize(strand+N*.10),H),t2=dot(normalize(strand-N*.14),H);
            float a=pow(max(1.-t1*t1,0.),70.),b=pow(max(1.-t2*t2,0.),16.);
            sum+=hair*((hairColor*.22+.006)*a+hairColor*.18*b)*gloss*clamp(nl*.8+.2,0.,1.);
        }
        if(hair<.98){
            // Skin throws back a little less than paint and leather do.
            sum+=(1.-hair)*lobe(N,V,L,f0*(1.-.30*skin),rough);
            if(coat>.02&&nl>0.)sum+=(1.-hair)*coat*(1.-.22*skin)*lobe(normalize(mix(N,smoothN,.4)),V,L,vec3(.04),coatRough);
        }
    }
    return sum*free;
}
// At the outline of a body a normal can point away from the eye, which would light
// single pixels from the wrong side. Turn it back until it is just visible.
vec3 towards(vec3 N,vec3 V){
    return normalize(N+V*max(0.,.08-dot(N,V)));
}
float spot(vec2 at,vec2 middle,vec2 size){
    vec2 d=(at-middle)/size;
    return exp(-dot(d,d));
}
float tone(vec3 c){return dot(c,vec3(.3,.55,.15));}
// SHARED_GASH

vec4 dice(vec2 cell){
    return fract(sin(vec4(dot(cell,vec2(127.1,311.7)),dot(cell,vec2(269.5,183.3)),dot(cell,vec2(419.2,371.9)),dot(cell,vec2(57.3,241.7))))*43758.5453);
}
// Rain on something hard: beads that sit there until they are heavy enough, and some that run
// down and leave a wet line. xy: the way their surface leans, z: how much water there is.
vec3 beads(vec2 q,float steep_){
    vec3 sum=vec3(0.);
    for(int i=0;i<2;i++){
        vec2 at=q*(i==0?150.:310.)+float(i)*vec2(3.7,9.1);
        vec4 h=dice(floor(at));
        vec2 d=fract(at)-.5-(h.xy-.5)*.5;
        float r=.12+.28*h.z*h.z,l=dot(d,d)/(r*r);
        sum+=vec3(d/r,1.-l)*step(l,1.)*step(i==0?.45:.35,h.w);
    }
    vec2 at=vec2(q.x*62.,q.y*3.4);
    float lane=floor(at.x);
    vec4 h=dice(vec2(lane,7.));
    at.y+=weather.x*(.10+.55*h.x*h.x)+h.y*31.;
    float busy=step(.55,dice(vec2(lane,floor(at.y))).z)*steep_;
    float f=fract(at.y),x=fract(at.x)-.5+.16*sin(q.y*70.+h.z*6.)+.10*sin(q.y*173.);
    float trail=smoothstep(.10,.16,f)*smoothstep(1.,.3,f)*(1.-smoothstep(.0,.13,abs(x)));
    vec2 d=vec2(x*1.1,(f-.13)*5.5);
    float drop=max(0.,1.-dot(d,d)/.052);
    sum+=busy*vec3(x*6.*trail+d.x*7.*step(.001,drop),d.y*5.*step(.001,drop),trail*.8+drop);
    return sum;
}
// What a polished surface shows of its surroundings. A visor that faces the camera mirrors
// what lies behind the camera, and nobody has a picture of that. But it is the same street or
// the same room, so the last picture is folded over, and turned so far that nobody sees
// himself in his own visor. The eye only asks whether colours and lamps fit the place.
// Where that is not worth the trouble, in low quality above all, and a little everywhere else,
// it is a made-up place: a dark floor, uneven walls, and lamps under the ceiling or windows
// across the street.
vec3 invented(vec3 r,vec3 made){
    float a=atan(r.x,r.z),wall=.60+.28*sin(a*3.+1.)+.16*sin(a*8.);
    float tall=smoothstep(-.22,.03,r.y)*mix(1.,.30,smoothstep(.12,.34,r.y));
    float t=fract(a*1.6);
    float tubes=smoothstep(.29,.34,r.y)*smoothstep(.45,.40,r.y)*smoothstep(.62,.68,t)*smoothstep(1.,.96,t);
    float panes=step(.02,r.y)*step(r.y,.60)*step(.72,fract(a*5.3))*step(.55,fract(r.y*9.));
    vec3 street=made*(.35+.9*wall*tall)+vec3(.30,.13,.09)*panes*wall;
    return mix(street,room.rgb*(.30+.95*wall*tall+6.*tubes),room.a);
}
// `much` is how much of the real place is worth looking up.
vec3 mirrored(vec3 r,float dull,float much){
    vec3 made=mix(nightAir(r)*1.2+vec3(.05,.06,.085)*smoothstep(.1,.7,r.y),room.rgb*(1.2+1.4*smoothstep(.35,.6,r.y)*smoothstep(.95,.7,r.y)),room.a);
    if(quality.x<=0.)return invented(r,made);
    if(much<=0.)return made;
    vec3 e=(gl_ModelViewMatrix*vec4(r,0.)).xyz;
    vec4 here=gl_ModelViewProjectionMatrix*vec4(p,1.);
    // Half a picture away from here. Beyond the edge it goes back the way it came.
    float x=here.x/here.w*.5+.83-e.x*.62;
    vec2 at=vec2(1.-abs(fract(x*.5)*2.-1.),.58+e.y*.40);
    at=at*.98+.01;
    vec2 w=vec2(.0025,.004)*(1.+16.*dull);
    vec3 sum=min(texture2D(before,at).rgb,vec3(8.))*.4;
    sum+=min(texture2D(before,at+w).rgb,vec3(6.))*.15+min(texture2D(before,at-w).rgb,vec3(6.))*.15;
    sum+=min(texture2D(before,at+vec2(w.x,-w.y)).rgb,vec3(6.))*.15+min(texture2D(before,at+vec2(-w.x,w.y)).rgb,vec3(6.))*.15;
    if(dull>.5)return mix(made,sum,.9*much);
    return sum*.80+invented(r,made)*.40;
}
// The display of a telephone (telephone.rs): messages from two sides, and now and then a
// picture. Every few seconds they move up by one.
vec3 display(vec3 N,vec3 v){
    vec2 q=vec2(meshUV.x,1.-meshUV.y);
    float beat=weather.x*.31+lanternColor.r*7.;
    float line=q.y*12.+floor(beat)+smoothstep(.75,1.,fract(beat));
    vec4 h=dice(vec2(mod(floor(line),97.),3.));
    float in_=fract(line),mine=step(.55,h.x),wide=.30+.45*h.y;
    float across=mine>.5?1.-q.x:q.x;
    float bubble=step(.07,across)*step(across,.07+wide)*step(.12,in_)*step(in_,.90);
    float words=bubble*step(.11,across)*step(across,.03+wide*(in_<.5?1.:.7))*step(.28,abs(in_-.5)*2.)*step(abs(in_-.5)*2.,.62)*step(.25,fract(across*23.+h.z*5.+floor(in_*2.)*.4));
    vec3 tint=lanternColor;
    vec3 rgb=tint*.05+tint*bubble*mix(vec3(.16),vec3(.10,.22,.30),mine);
    rgb=mix(rgb,tint*1.1,words);
    if(h.w>.86)rgb=mix(rgb,vec3(.5,.28,.16)+.35*texture2D(wear,q*vec2(.7,.5)+h.xy).rgb,bubble);
    if(q.y<.075)rgb=tint*(.10+.7*step(.82,q.x)*step(.03,q.y)*step(q.y,.05)*step(.4,fract(q.x*28.)));
    return rgb*1.5+mirrored(reflect(-v,N),.1,1.)*fresnel(vec3(.04),dot(N,v));
}
// Plates, straps, visors, lamps and weapons of the guards.
vec3 part(vec3 N,vec3 v){
    if(col.a>.27&&col.a<.30)return display(N,v);
    if(col.a>.40){
        // A small lamp under a dome: white hot in the middle, its colour towards the rim.
        // A few steps away it is less than a pixel, so it gets brighter to stay what it is.
        // How soon it is lost in the dark after that is in torn.z (beacon.rs, presence).
        float face=clamp(dot(N,v),0.,1.),far=length(eye-p);
        // A white one shows what a machine is up to (machines.rs).
        vec3 tint=col.g>.99?lanternColor:linearColor(col.rgb);
        return .006+(tint*(.7+5.*face*face*face)+vec3(1.,.85,.8)*3.*pow(face,10.))*clamp(far*.35,1.,2.1)*(1.-torn.z);
    }
    // In low quality nothing smooths the picture afterwards, and bare edges would sparkle.
    float blur=quality.x>0.?0.:1.3;
    vec4 base=texture2D(paint,meshUV,blur),f=texture2D(finish,meshUV,blur);
    float far=length(eye-p);
    if(blur>0.)f.r=mix(f.r,max(f.r,.55),smoothstep(1.,4.,far));
    N=towards(N,v);
    smoothN=N;
    vec2 slope=f.ag*2.-1.;
    float rough=f.r,metal=f.b,ao=base.a*(1.-shade.w);
    bool glass=col.a>.30;
    float open_=1.-room.a;
    // Which way is this surface built? The unposed body knows, however it stands now.
    vec3 k=abs(cross(dFdx(local),dFdy(local)));
    bool top=k.y>k.x&&k.y>k.z;
    vec2 q=top?local.xz:k.x>k.z?local.zy:local.xy;
    float wet=open_*weather.y*smoothstep(-.75,.35,N.y);
    vec3 water=vec3(0.);
    if(wet>.02&&quality.x>0.&&far<6.){
        float hard=glass?1.:smoothstep(.93,.70,rough);
        water=beads(q,top?0.:1.)*wet*hard*smoothstep(6.,2.5,far);
    }
    if(!glass){
        // Wet cloth is darker, wet paint is only smoother.
        float hard=smoothstep(.90,.72,rough);
        base.rgb*=1.-wet*mix(.42,.12,hard)*(1.-metal);
        coat=(.12+.75*wet)*hard;
        coatRough=mix(.42,.16,wet);
        fuzz=.6*(1.-hard)*(1.-wet);
    }
    vec3 flat_=N;
    float close_=quality.x>0.?smoothstep(1.9,.7,far):0.;
    if(close_>0.&&!glass){
        // At arm's length, behind somebody's back, the picture runs out of pixels. Pores of the
        // paint, dust and hairlines come from the grunge map then.
        vec4 fine=texture2D(wear,q*13.),line=texture2D(wear,q.yx*vec2(3.1,21.)+.3);
        slope+=(fine.ar-.5)*.20*close_*(1.-.5*metal);
        rough=clamp(rough+((fine.g-.5)*.22+(line.b-.5)*.16)*close_,.05,1.);
        base.rgb*=1.+((fine.r-.5)*.26+(line.b-.5)*.12)*close_;
    }
    N=towards(bumped(N,slope),v);
    if(water.z>0.){
        // Drops lie on top, so they do not care for the paint below.
        vec3 across=normalize(cross(vec3(.05,1.,.02),flat_)),up_=cross(flat_,across);
        smoothN=normalize(flat_+(across*water.x+up_*water.y)*.55);
        N=normalize(mix(N,smoothN,.5*min(1.,water.z)));
        coat+=1.2*min(1.,water.z);
        coatRough=.10;
    }
    if(glass){
        // Only the dirt on it is a surface that light falls on. The glass itself is black.
        float dirt=smoothstep(.10,.42,rough);
        coat=2.4*(1.-.7*dirt);coatRough=mix(.07,.34,dirt);
        vec3 rgb=surfaceLight(p,N,v,vec4(base.rgb*(.15+.85*dirt),ao),mix(.20,.65,dirt),0.);
        float nv=clamp(dot(N,v),0.,1.),f5=pow(1.-nv,5.);
        // A thin layer of metal on the outside: dark from within, a mirror from here.
        vec3 film=mix(vec3(.62,.70,.86),vec3(.95,.86,.74),nv)*col.rgb;
        float all=mix(.62,1.,f5)*(1.-.55*dirt)*mix(.45,1.,ao);
        return rgb+mirrored(reflect(-v,N),.25*dirt,1.)*film*all;
    }
    vec3 plain=linearColor(base.rgb);
    vec3 rgb=surfaceLight(p,N,v,vec4(base.rgb,ao),rough,metal);
    rgb+=room.a*room.rgb*plain*ao*(.5-.5*N.y)*(.30+.30*smoothstep(1.5,.2,local.y))*(1.-metal);
    if(quality.x>0.&&far<14.){
        // Oiled steel, wet paint and drops show a blurred picture of the place as well, from
        // a few steps away only its colour.
        float smooth_=clamp(1.15-rough*1.5,0.,1.);
        vec3 f0=mix(vec3(.04),plain,metal);
        vec3 much=fresnel(f0,dot(N,v))*smooth_*smooth_+fresnel(vec3(.03),dot(smoothN,v))*coat*.35;
        if(much.g>.004)rgb+=mirrored(reflect(-v,N),.6,smoothstep(6.,4.,far))*much*ao;
    }
    return rgb;
}
// SHARED_SUIT

void main(){
    vec3 N=normalize(n),v=normalize(eye-p);
    vec3 rgb;
    if(dye.r<0.){
        // Somebody seen through a wall: see scan.glsl.
        gl_FragColor=vec4(outputLight(scanned(N,v,-dye.rgb))*(quality.x>0.?1.:.7),0.);
        return;
    }
    if(veil.x>0.){
        // The player during Blackout. Folds and plates come from the map of the coat.
        vec3 M=N;
        float light=dot(col.rgb,vec3(.33));
        if(dye.a>2.5?col.a<.01:col.a<.5){
            M=bumped(N,(texture2D(finish,meshUV).ag*2.-1.)*1.2);
            light=dot(texture2D(paint,meshUV).rgb,vec3(.5));
        }
        float way=length(local-vec3(.63,.97,.13))/1.35;
        vec2 at=vec2(local.x+local.z,local.y+local.z*.4);
        if(ghost((gl_ModelViewMatrix*vec4(M,0.)).xyz,(gl_ModelViewMatrix*vec4(v,0.)).xyz,way,at,veilClock.z>.5?(abs(local.x)-local.y)*.7:p.y,light))return;
    }
    float gone=0.;
    if(torn.x>0.){
        // Bands of the body are missing, and glow where they come off.
        float band=fract(slice*7.+sin(p.y*160.+torn.y*31.)*.08);
        if(band<torn.x*torn.x*.8)discard;
        gone=smoothstep(torn.x*torn.x*.8+.22*torn.x,torn.x*torn.x*.8,band);
    }
    if(col.a>.15&&col.a<.21&&dye.a<2.5){
        // A rotor: blades while it stands still, a haze while it turns, denser where the
        // blades have just been. It is made of single pixels, others in every picture, and
        // steady.frag turns them into one veil.
        bool turning=alive.y>.5,haze=col.a<.186;
        if(turning!=haze)discard;
        float grain=fract(52.983*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715)))+(quality.x>0.?weather.x*7.13:0.));
        vec2 q=col.rg*2.-1.;
        float out_=max(length(q),.05),smear=pow(abs(q.x)/out_,9.);
        if(haze&&grain>(.13+(alive.y>1.5?.50*smear:.05))*(1.15-.5*out_))discard;
    }
    if(dye.a>2.5)rgb=suit(N,v);
    else if(col.a>.15&&col.a<.186)rgb=surfaceLight(p,dot(N,v)<0.?-N:N,v,vec4(vec3(.055),1.),.45,0.);
    else if(col.a>.15&&col.a<.5)rgb=part(N,v);
    else if(col.a<.5){
        // The map holds the clothes on its left. A head has the next square, and
        // loose strands of hair the rest. Every avatar has its features in the same
        // places there: `h` goes from 0 to 1 across that square.
        bool head=dye.a<.6&&meshUV.x>dye.a;
        vec2 h=head?vec2(meshUV.x/dye.a-1.,meshUV.y):vec2(-9.);
        float far=length(eye-p);
        vec2 at=meshUV;
        vec2 e=h-vec2(.2635,.930);
        vec3 hairMean=vec3(.1);
        float lash=0.;
        bool eyeball=head&&dot(e,e)<.0056&&h.x>.205;
        if(eyeball){
            float lid=mix(-.075,.075,alive.y);
            if(alive.y>.01&&(e.y<lid||alive.y>.9)){
                // Shut: the ball shows the skin of the lid, and the lashes where the
                // lids meet.
                lash=1.-smoothstep(.0,.010,abs(e.y-min(lid,.014)));
                lash=.30+.70*lash;
                at=vec2(1.43*dye.a,.236);
                eyeball=false;
            }else at-=alive.zw*vec2(dye.a,1.);
        }
        vec4 base=texture2D(paint,at);
        base.rgb*=1.-.85*lash;
        // Gaps between strands. A bit of noise at their edge makes the hair softer.
        float edge_=fract(52.983*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))));
        float whole=base.a;
        if(head&&h.x>1.&&quality.x>0.&&far<5.){
            // The picture knows tufts. Up close every tuft ends in single hairs of its own length.
            vec2 q=vec2(h.x*31.,h.y*1.3+h.x*.7);
            float hairs=texture2D(wear,q).r+texture2D(wear,q*vec2(2.7,1.6)+.4).g-1.;
            whole+=hairs*.9*smoothstep(.02,.2,whole)*smoothstep(5.,2.,far);
            // And no sheet of hair ends along a straight line (`fray` in actor.rs).
            whole*=smoothstep(.0,.5,1.-8.5*col.a+hairs*.5);
        }
        if(dye.a<1.5&&whole<.34+.18*edge_)discard;
        if(head&&h.x>1.){
            // Strands end in the colour of what lies below them (roots.rs), and none of them is
            // much brighter than the hair around it, or the head looks as if it were taped.
            float root=tone(col.rgb),own=tone(texture2D(paint,at,4.).rgb);
            base.rgb*=mix(1.,clamp(root/max(own,.02),.35,1.6),.55);
            base.rgb=mix(col.rgb,base.rgb,.25+.65*smoothstep(.34,.95,whole));
        }
        vec4 f=texture2D(finish,at);
        // Hair cards are single sheets seen from both sides.
        if(dot(N,v)<-.25)N=-N;
        N=towards(N,v);
        smoothN=N;
        vec2 slope=f.ag*2.-1.;
        float rough=f.r;
        float ao=1.-shade.w;
        if(dye.a>1.5){
            // What lies on the uniform keeps light off it (tools/pack_guards.py, `shade`).
            ao*=col.g;
            skin=smoothstep(.30,.42,base.r)*smoothstep(.22,.40,(base.r-base.b)/max(base.r,.02))*smoothstep(.2,.5,region.x);
            // Fingertips that look out of black gloves are as dirty as those.
            base.rgb=mix(base.rgb,(base.rgb*.45+.55*tone(base.rgb))*vec3(.62,.60,.60),skin);
        }
        if(dye.a<.6&&(head||region.x>.2)){
            // Compare with the cheek of the same person to know what is skin.
            vec3 cheek=texture2D(paint,vec2(1.415*dye.a,.37),6.).rgb;
            // Strands on a sheet get the light of what is below them: a grey head is as bright
            // as skin, and white strips on it would look like tape.
            bool strip=head&&h.x>1.;
            vec3 judged=strip?col.rgb:base.rgb;
            float like=tone(judged)/max(tone(cheek),.02);
            float warm=(judged.r-judged.b)/max(judged.r,.02)*cheek.r/max(cheek.r-cheek.b,.02);
            // Hands have corners of their own in the picture, above for men and below for women.
            // Whatever else hangs on a wrist is a cuff, however warm its colour may be.
            vec2 corner=abs(vec2(meshUV.x/dye.a,meshUV.y)-.5);
            float palm=head?0.:region.y*step(.26,corner.x)*smoothstep(.25,.30,corner.y);
            float bright=head?.42:mix(.62,.30,palm);
            float pale=.22*palm;
            skin=smoothstep(bright,bright+.16,like)*smoothstep(.38-pale,.62-pale,warm)*step(base.b,base.r);
            // A pale sleeve is brighter than any palm of a dark hand.
            skin*=head?(strip?step(h.y,.5):1.):smoothstep(.2,.5,region.x)*smoothstep(2.3,1.8,like);
            // Hands and faces were photographed one by one. It is the same person, though.
            base.rgb=mix(base.rgb,cheek*clamp(like,.3,1.05),.6*skin*palm);
        }
        bool mouth=head&&h.x<.215&&h.y>.58;
        if(mouth)skin=0.;
        if(eyeball)skin=0.;
        if(head&&!eyeball&&!mouth&&skin<.5){
            bool card=h.x>1.;
            // Beside hair there is a helmet and a stethoscope on the cards.
            hair=card?step(h.y,.5)*step(.012,base.r-base.b):1.;
            if(!card&&h.y>.6&&base.r-base.b<.05){
                // A slide or a band in the hair. Striped ones look like a slit in the head.
                hair=0.;
                base.rgb=vec3(.02+.16*tone(base.rgb));
            }
            // It grows out of the skin: a hairline is no border.
            hair*=1.-smoothstep(.0,.5,skin);
        }
        float near=quality.x>0.?smoothstep(3.2,.8,far):0.;
        if(eyeball){
            float r=length(e);
            // The ball sits deep: dark towards the rim, darkest under the upper lid.
            base.rgb*=vec3(.92,.88,.86)*mix(1.,.36,smoothstep(.026,.064,r));
            ao*=mix(.55,1.,smoothstep(-.040,.004,e.y));
            // The cornea bulges in front of the iris, more than the few corners of the mesh
            // know. That is why every lamp around shows as a spark in an eye that lives. The
            // spark grows with distance, or it would fall between the pixels.
            slope=slope*.3+vec2(e.x,-e.y)*(r<.034?13.:13.*.034/r*smoothstep(.060,.034,r));
            rough=.5;coat=3.6;coatRough=clamp(.17+.055*far,.2,.45);
            smoothN=normalize(bumped(N,slope));
        }else if(skin>.01){
            vec4 pores=near>0.?texture2D(wear,(head?h:meshUV*2.4)*13.):vec4(.5);
            float oil=.2;
            slope*=1.3;    // wrinkles
            if(head){
                float nose=spot(h,vec2(.5,.335),vec2(.035,.05)),brow=spot(h,vec2(.5,.20),vec2(.13,.05));
                float lips=spot(h,vec2(.495,.405),vec2(.055,.02));
                float ears=spot(h,vec2(.232,.35),vec2(.05,.09))+spot(h,vec2(.762,.35),vec2(.05,.09));
                float flush_=spot(h,vec2(.385,.35),vec2(.05,.05))+spot(h,vec2(.61,.35),vec2(.05,.05));
                float socket=spot(h,vec2(.428,.268),vec2(.045,.026))+spot(h,vec2(.568,.268),vec2(.045,.026));
                oil=.16+.65*nose+.30*brow+.8*lips;
                thin=min(1.,ears+.45*nose);
                ao*=1.-.38*min(1.,socket);
                base.rgb*=mix(vec3(1.),vec3(1.02,.96,.95),min(1.,flush_+.8*nose+.6*ears));
            }else thin=(dye.a<1.5?.35:.08)*region.y;
            slope+=(pores.ar-.5)*vec2(.42,.38)*near*skin;
            base.rgb*=mix(vec3(1.),vec3(1.,.985,.98)*(.86+.28*pores.g),near*skin);
            rough=mix(rough,.56,.7*skin);
            coat=oil*skin*(.75+.5*pores.r);coatRough=.34;
            if(head){
                // Lips are moist, and so is the edge of the lower lid.
                float moist=spot(h,vec2(.495,.408),vec2(.050,.013));
                coat+=.9*moist*skin;coatRough=mix(coatRough,.21,moist);
            }
            thin*=skin;
        }
        if(hair>.01){
            hairMean=texture2D(paint,at,4.).rgb;
            hairColor=linearColor(hairMean)+.008;
            // Darker down between the strands, and the strands apart from each other.
            float strands=tone(base.rgb)/max(tone(hairMean),.015);
            base.rgb*=mix(1.,(.80+.35*smoothstep(.04,.30,tone(base.rgb)))*clamp(.45+.55*strands,.5,1.25),hair);
            ao*=mix(1.,clamp(.5+.5*strands,.55,1.),hair);
            rough=mix(rough,.7,hair);
            slope*=1.+.3*hair;
        }else if(!eyeball&&skin<=.01){
            // Cloth, leather and boots.
            if(meshUV.x<dye.a){
                // The same clothes in another colour. Trousers lie at the sides of the picture,
                // like sleeves, but not on the arms. They are only lighter or darker, and so
                // are shoes.
                float other=smoothstep(.0,.3,distance(dye.rgb,vec3(1.)));
                bool legs=local.y<.14||local.y<1.04&&region.x<.3&&abs(meshUV.x/dye.a-.5)>.2;
                vec3 fresh=mix(base.rgb,vec3(tone(base.rgb)),.7)*dye.rgb;
                base.rgb=mix(base.rgb,legs?base.rgb*mix(.6,1.1,fract(dye.r*5.+dye.b*3.)):fresh,other);
            }
            slope*=1.15+.35*smoothstep(4.,1.,far);
            fuzz=smoothstep(.45,.80,rough)*(1.-smoothstep(.0,.6,skin));
            vec4 grain=texture2D(wear,meshUV*vec2(dye.a<.6?2.5:1.5,1.)*2.3);
            if(local.y<.12){
                // Boots: polished once, scuffed since.
                fuzz=0.;coat=.7*smoothstep(.75,.35,grain.r);coatRough=.38;
                rough=.62;
            }
            // Threads, as soon as a pixel is small enough to show them. Closer than an arm's length
            // no picture of a whole suit has enough detail of its own.
            vec2 suit=meshUV*(dye.a<.6?vec2(1./dye.a,1.):vec2(4.,2.));   // one picture of a body
            float thread=1000.*max(length(dFdx(suit)),length(dFdy(suit)));
            float seen=quality.x>0.?smoothstep(.42,.18,thread)*smoothstep(.55,.75,rough)*step(.12,local.y):0.;
            seen*=1.-.6*smoothstep(.25,.55,tone(base.rgb));    // a shirt is finer than a suit
            if(seen>0.){
                vec2 w=vec2(sin((suit.x+suit.y)*6300.),sin((suit.x-suit.y)*6300.));
                slope+=w*.11*seen;
                base.rgb*=1.+.14*w.x*w.y*seen;
            }
            // Street dirt creeps up from the hems.
            float dirt=smoothstep(.42,.04,local.y+.30*(grain.r-.5))*(.35+.65*smoothstep(.35,.65,grain.g));
            base.rgb=mix(base.rgb,vec3(.155,.135,.115)*(.7+.6*grain.a),.55*dirt);
            fuzz*=1.-dirt*.7;
            // Rain on the shoulders of those without an umbrella.
            float soak=room.a>.95?.5:texture2D(wear,meshUV*vec2(dye.a<.6?2.5:1.5,1.)*.55,2.).r;
            float wet=(1.-room.a)*smoothstep(.10,.95,N.y+.5*(soak-.5))*(lantern.w>.5?.0:1.);
            base.rgb*=1.-.42*wet;
            fuzz*=1.-wet;
            // Thick matt cloth soaks it up. Everything else gets a shining film.
            coat=max(coat,.40*wet*smoothstep(.95,.87,rough));coatRough=mix(coatRough,.36,wet);
        }
        float steep=dot(slope,slope);
        if(steep>.8)slope*=sqrt(.8/steep);
        ao*=1.-.30*min(1.,steep*2.);
        vec3 flat_=N;
        N=towards(bumped(N,slope),v);
        if(hair>.01){
            // The strands hang down along the map, and across the bun and the cards
            // they follow whatever way the picture bends them.
            float light=tone(base.rgb)/max(tone(hairMean),.01);
            vec3 down=vec3(0.,-1.,0.)+.5*(light-1.)*cross(flat_,vec3(0.,1.,0.));
            // Every strand reflects a little differently.
            gloss=(h.x>1.?.55:1.)*clamp(.25+.65*light,.2,1.2)*(1.-.75*smoothstep(.10,.35,length(dFdx(light))+length(dFdy(light))));
            strand=normalize(down-N*dot(down,N)+1e-4);
        }
        if(wound.w!=0.){float none=0.;bloodied(base.rgb,N,rough,none);}
        vec3 plain=linearColor(base.rgb);
        rgb=surfaceLight(p,N,v,vec4(base.rgb,ao),rough,0.);
        // Lit floors send light back up, most of it to the legs.
        rgb+=room.a*room.rgb*plain*ao*(.5-.5*N.y)*(.30+.30*smoothstep(1.5,.2,local.y));
        float nv=clamp(dot(N,v),0.,1.),rim=1.-nv;
        // Fibres catch what light there is around. None of it is their own.
        rgb+=mix(vec3(.030,.036,.055),room.rgb,room.a)*fuzz*(plain*.8+.02)*rim*rim*rim*ao;
        if(eyeball){
            // The lit ceiling or sky as a small spark in the wet of the eye, and whatever glows
            // in the street behind the camera.
            vec3 r=reflect(-v,smoothN);
            rgb+=mix(vec3(.09,.11,.15),room.rgb,room.a)*.65*smoothstep(.42,.62,r.y)*ao;
            if(quality.x>0.&&far<4.)rgb+=mirrored(r,.4,1.)*.07*ao*smoothstep(4.,3.,far);
        }
        if(hair>.01){
            // A sheet of paper with hair on it would shine at its edges like a sheet. Hair does
            // not, so what surfaceLight() mirrored there is taken away again.
            vec3 r=reflect(-v,N);
            vec3 sky_=mix(mix(vec3(.010,.012,.019),vec3(.085,.110,.165),smoothstep(-.25,.9,r.y)),room.rgb*(.75+.5*r.y),room.a);
            rgb=max(rgb-sky_*fresnel(vec3(.04),dot(N,v))*(1.-.78*rough)*ao*.9*hair,vec3(0.));
        }
        if(skin>.01){
            // Blood shows through skin even where there is hardly any light. Without it a face
            // in a dim room is plaster.
            float dim=1.-smoothstep(.015,.20,tone(rgb));
            rgb*=mix(vec3(1.),vec3(1.20,.95,.84),skin*dim*.85);
        }
    }else{
        float peak=max(max(col.r,col.g),col.b);
        vec3 a=abs(normalize(n));
        vec2 uv=abs(local.y)>1.6?local.xz:vec2(local.x+local.z,local.y);
        vec4 grain=texture2D(wear,uv*2.7);
        vec4 scuff=texture2D(wear,uv*vec2(5.,.78));
        smoothN=N;
        float ao=1.-shade.w;
        // Thin scratches down to the bare metal.
        float cut=0.;
        vec4 old=vec4(.5);
        if(quality.x>0.&&length(eye-p)<14.){
            old=texture2D(wear,uv*.83+.21);
            vec2 q=vec2(uv.x*.94-uv.y*.34,uv.x*.34+uv.y*.94);
            float line=abs(texture2D(wear,q*vec2(9.,1.1)+.37).g-.5)*2.;
            cut=(1.-smoothstep(.0,.05,line))*smoothstep(.52,.68,old.r)*.5;
        }
        float brush=scuff.b-.5;
        bool glass=col.r<.05 && col.b>.14; // The visor colour from mesh.rs.
        float metal=smoothstep(.10,.31,col.r)*.8;
        float worn=smoothstep(.58,.83,grain.r+.2*brush);
        vec3 base=col.rgb*(.95+.34*(grain.a-.5)+.24*brush);
        base=mix(base,vec3(.49,.52,.53),min(1.,worn*.3+cut*.45));
        float rough=clamp(.66-.36*metal+.26*(grain.r-.5)+.24*brush-.12*cut,.2,.85);
        // Years of hands, rain and soot, thickest where nobody wipes.
        float soot=smoothstep(.62,.30,old.g+.25*(grain.r-.5));
        base*=1.-.26*soot;
        base=mix(base,vec3(dot(base,vec3(.33))),.25);
        rough=min(.9,rough+.14*soot);
        coat=.40*(1.-worn)*(1.-.6*soot);coatRough=.26+.30*grain.g;   // the lacquer on it
        // Glazed porcelain: warm white, spotless apart from fine cracks.
        bool china=col.r>.7 && col.r-col.b>.06;
        if(china){base=col.rgb*(.93+.07*grain.a)*(1.-.35*smoothstep(.62,.70,scuff.g));rough=.24;metal=0.;coat=1.;coatRough=.16;}
        else if(glass){
            // Dark glass: a polished front, and behind it a second, dimmer surface
            // that shifts against it as one walks past.
            vec3 in_=refract(-v,N,.66);
            float deep=texture2D(wear,uv*3.1+in_.xy*.11).a;
            base=col.rgb*(.25+.5*deep);rough=.4;metal=0.;coat=2.2;coatRough=.13;
        }
        else N=normalize(N+vec3(brush,grain.a-.5,grain.g-.5)*.1);
        // Thin cloth that light comes through, like an umbrella.
        float lit=clamp(1.-col.a,0.,.5)*2.;
        if(lit>.01){base=mix(base,col.rgb*.10,.8);rough=.8;metal=0.;peak=0.;coat=0.;ao=1.;}
        if(wound.w!=0.)bloodied(base,N,rough,metal);
        rgb=surfaceLight(p,N,v,vec4(base,ao),rough,metal)+linearColor(col.rgb)*lit*.55;
        float fres=pow(1.-clamp(abs(dot(N,v)),0.,1.),4.);
        vec3 r=reflect(-v,N);
        // Stand-in for the reflections that small curved metal would show.
        vec3 env=mix(vec3(.035,.055,.10),vec3(.48,.60,.74),smoothstep(-.12,.64,r.y));
        // Indoors there is only the light of the room to reflect.
        rgb+=ao*mix(linearColor(env),room.rgb*(1.1+.9*r.y),room.a)*(.016+.06*metal+(glass?.45:.18)*fres)*(1.-rough);
        // Any channel this bright marks an emissive trim, as in metal.frag.
        if(peak>.94)rgb=linearColor(col.rgb)*1.8*(1.-torn.z);
    }
    if(lantern.w<0.){
        // A guard's status light falls on the plates and the cloth right beside it.
        vec3 to=lantern.xyz-p;
        float d=dot(to,to);
        vec3 own=col.a<.5?linearColor(texture2D(paint,meshUV).rgb)+.012:vec3(.05);
        rgb-=own*lanternColor*lantern.w*max(0.,.12+.88*dot(N,to)/sqrt(d))/(.0016+d)*(1.-torn.z);
    }
    if(lantern.w>0.){
        // A little light from the wet street reaches the face and hands below an umbrella.
        vec3 to=lantern.xyz-p;
        float d=dot(to,to);
        vec3 own=col.a<.5?linearColor(texture2D(paint,meshUV).rgb):vec3(.05);
        rgb+=own*lanternColor*lantern.w*max(0.,.25+.75*dot(N,to)/sqrt(d))/(1.+14.*d);
    }
    // Spilled from the lamp of a machine along its edges, as in litter.frag.
    if(rim.g>0.){
        float slant=1.-clamp(dot(N,v),0.,1.);
        float spill=.12+1.1*exp(-6.5*length(lantern.xyz-p));
        float pale=dot(linearColor(texture2D(paint,meshUV).rgb),vec3(.33));
        rgb+=rim*(.02+slant*slant*slant)*spill*(.25+1.1*pale);
    }
    if(soaked>0.)rgb=bled(rgb);
    rgb+=vec3(1.,.72,.34)*gone*2.2;
    gl_FragColor=vec4(outputLight(throughAir(rgb,v,length(eye-p),room.a)),1.+number.x);
}
