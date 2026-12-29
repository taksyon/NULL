#version 120
// Two materials in one program so that an armoured guard is a single draw call:
//   textured  skin, hair and clothes from the avatar's atlas (col.a = 0)
//   armour    flat colours with procedural wear, matching metal.frag (col.a = 1)
varying vec3 p,n,local;
varying vec2 meshUV;
varying vec4 col;
varying vec4 shade;        // What the person's own arms, legs and head cover. See actor.vert.
varying vec2 region;       // x: on the arms, neck or head, y: on a hand.
uniform vec4 alive;        // Breath, eyes shut, where they look.
uniform sampler2D paint;   // RGB colour, A opacity.
uniform sampler2D finish;  // R roughness, G normal Y, A normal X.
uniform sampler2D wear;    // The engine's tiling grunge map.
uniform vec3 eye;
uniform vec3 torn;         // See actor.vert.
uniform vec3 number;       // x: tells steady.frag who this is, 0 for nobody
varying float slice;
uniform vec4 lantern;      // Middle of a glowing umbrella shaft, and its strength.
uniform vec3 lanternColor;
uniform vec4 dye;          // RGB clothing tint. A is where the body map ends in U.
#define CLEAN    // people carry no scorch marks (lighting.glsl)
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
    float free=1.-clamp(dot(L,shade.xyz)*1.15,0.,.88);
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
        if(hair>.5){
            // Two bands across the strands: a sharp one from the surface, and a wide
            // one in the colour of the hair, from light that went through it.
            vec3 H=normalize(V+L);
            float t1=dot(normalize(strand+N*.10),H),t2=dot(normalize(strand-N*.14),H);
            float a=pow(max(1.-t1*t1,0.),70.),b=pow(max(1.-t2*t2,0.),16.);
            sum+=((hairColor*.22+.006)*a+hairColor*.18*b)*gloss*clamp(nl*.8+.2,0.,1.);
        }else{
            sum+=lobe(N,V,L,f0,rough);
            if(coat>.02&&nl>0.)sum+=coat*lobe(normalize(mix(N,smoothN,.4)),V,L,vec3(.04),coatRough);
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
        if(col.a<.5){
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
    if(col.a<.5){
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
        if(base.a<.34+.18*edge_)discard;
        vec4 f=texture2D(finish,at);
        // Hair cards are single sheets seen from both sides.
        if(dot(N,v)<-.25)N=-N;
        N=towards(N,v);
        smoothN=N;
        vec2 slope=f.ag*2.-1.;
        float rough=f.r;
        float ao=1.-shade.w;
        if(dye.a<.6&&(head||region.x>.2)){
            // Compare with the cheek of the same person to know what is skin.
            vec3 cheek=texture2D(paint,vec2(1.415*dye.a,.37),5.).rgb;
            float like=tone(base.rgb)/max(tone(cheek),.02);
            float warm=(base.r-base.b)/max(base.r,.02)*cheek.r/max(cheek.r-cheek.b,.02);
            float bright=head?.42:mix(.62,.30,region.y);
            skin=smoothstep(bright,bright+.16,like)*smoothstep(.38,.62,warm)*step(base.b,base.r);
            skin*=head?step(h.x,1.):smoothstep(.2,.5,region.x);
        }
        bool mouth=head&&h.x<.215&&h.y>.58;
        if(mouth)skin=0.;
        if(eyeball)skin=0.;
        if(head&&!eyeball&&!mouth&&skin<.5){
            bool card=h.x>1.;
            // Beside hair there is a helmet and a stethoscope on the cards.
            hair=card?step(h.y,.5)*step(.012,base.r-base.b):1.;
            if(!card&&h.y>.6&&base.r-base.b<.05)hair=0.;
        }
        float near=quality.x>0.?smoothstep(3.2,.8,far):0.;
        if(eyeball){
            float r=length(e);
            // The ball sits deep: dark towards the rim, darkest under the upper lid.
            base.rgb*=vec3(.92,.88,.86)*mix(1.,.36,smoothstep(.026,.064,r));
            ao*=mix(.55,1.,smoothstep(-.040,.004,e.y));
            slope*=.3;
            rough=.5;coat=1.6;coatRough=.13;
            smoothN=N;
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
            }else thin=.35*region.y;
            slope+=(pores.ar-.5)*vec2(.42,.38)*near*skin;
            base.rgb*=mix(vec3(1.),vec3(1.,.985,.98)*(.86+.28*pores.g),near*skin);
            rough=mix(rough,.56,.7*skin);
            coat=oil*skin*(.75+.5*pores.r);coatRough=.34;
            thin*=skin;
        }else if(hair>.5){
            hairMean=texture2D(paint,at,4.).rgb;
            hairColor=linearColor(hairMean)+.008;
            // Darker down between the strands, and the strands apart from each other.
            float strands=tone(base.rgb)/max(tone(hairMean),.015);
            base.rgb*=(.80+.35*smoothstep(.04,.30,tone(base.rgb)))*clamp(.45+.55*strands,.5,1.25);
            ao*=clamp(.5+.5*strands,.55,1.);
            rough=.7;
            slope*=1.3;
        }else{
            // Cloth, leather and boots.
            if(meshUV.x<dye.a)base.rgb*=dye.rgb;
            slope*=1.15+.35*smoothstep(4.,1.,far);
            fuzz=smoothstep(.45,.80,rough)*(1.-smoothstep(.0,.6,skin));
            vec4 grain=texture2D(wear,meshUV*vec2(dye.a<.6?2.5:1.5,1.)*2.3);
            if(local.y<.12){
                // Boots: polished once, scuffed since.
                fuzz=0.;coat=.7*smoothstep(.75,.35,grain.r);coatRough=.38;
                rough=.62;
            }
            // Street dirt creeps up from the hems.
            float dirt=smoothstep(.42,.04,local.y+.30*(grain.r-.5))*(.35+.65*smoothstep(.35,.65,grain.g));
            base.rgb=mix(base.rgb,vec3(.155,.135,.115)*(.7+.6*grain.a),.55*dirt);
            fuzz*=1.-dirt*.7;
            // Rain on the shoulders of those without an umbrella.
            float soak=room.a>.95?.5:texture2D(wear,meshUV*vec2(dye.a<.6?2.5:1.5,1.)*.55,2.).r;
            float wet=(1.-room.a)*smoothstep(.10,.95,N.y+.5*(soak-.5))*(lantern.w>0.?.0:1.);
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
        if(hair>.5){
            // The strands hang down along the map, and across the bun and the cards
            // they follow whatever way the picture bends them.
            float light=tone(base.rgb)/max(tone(hairMean),.01);
            vec3 down=vec3(0.,-1.,0.)+.5*(light-1.)*cross(flat_,vec3(0.,1.,0.));
            // Every strand reflects a little differently.
            gloss=(h.x>1.?.55:1.)*clamp(.25+.65*light,.2,1.2)*(1.-.75*smoothstep(.10,.35,length(dFdx(light))+length(dFdy(light))));
            strand=normalize(down-N*dot(down,N)+1e-4);
        }
        vec3 plain=linearColor(base.rgb);
        rgb=surfaceLight(p,N,v,vec4(base.rgb,ao),rough,0.);
        // Lit floors send light back up, most of it to the legs.
        rgb+=room.a*room.rgb*plain*ao*(.5-.5*N.y)*(.30+.30*smoothstep(1.5,.2,local.y));
        float nv=clamp(dot(N,v),0.,1.),rim=1.-nv;
        // Fibres catch what light there is around. None of it is their own.
        rgb+=mix(vec3(.030,.036,.055),room.rgb,room.a)*fuzz*(plain*.8+.02)*rim*rim*rim*ao;
        if(eyeball){
            // The lit ceiling or sky as a small spark in the wet of the eye.
            vec3 r=reflect(-v,smoothN);
            rgb+=mix(vec3(.09,.11,.15),room.rgb,room.a)*.65*smoothstep(.42,.62,r.y)*ao;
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
        // Thin cloth with a lamp behind it, like the inside of an umbrella.
        float lit=clamp(1.-col.a,0.,.5)*2.;
        if(lit>.01){base=mix(base,col.rgb*.10,.8);rough=.8;metal=0.;peak=0.;coat=0.;ao=1.;}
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
    if(lantern.w>0.){
        // The shaft lights its owner's face and hands, but nobody else.
        vec3 to=lantern.xyz-p;
        float d=dot(to,to);
        vec3 own=col.a<.5?linearColor(texture2D(paint,meshUV).rgb):vec3(.05);
        rgb+=own*lanternColor*lantern.w*max(0.,.25+.75*dot(N,to)/sqrt(d))/(1.+14.*d);
    }
    rgb+=vec3(1.,.72,.34)*gone*2.2;
    gl_FragColor=vec4(outputLight(throughAir(rgb,v,length(eye-p),room.a)),1.+number.x);
}
