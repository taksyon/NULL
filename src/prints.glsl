// Everything flat that is too fine to be built: labels, screens, the fronts of servers and
// instruments. tools/draw_prints.py paints the pictures, prints.rs puts them in place.
// Included by hall.frag.
uniform sampler2DArray prints;      // colour and light of its own; for some, the finish behind it
uniform vec2 printing;              // x: the pictures are there
uniform vec3 resting;               // x: nothing may blink
#define PITCH .006                  // from hole to hole in a perforated door, in metres

// Which way u and v of a picture lead in the world.
void across(vec2 st,out vec3 T,out vec3 B){
    vec3 a=dFdx(p),b=dFdy(p);
    vec2 s=dFdx(st),t=dFdy(st);
    float way=s.x*t.y-s.y*t.x<0.?-1.:1.;
    T=normalize((a*t.y-b*s.y)*way+vec3(1.e-9,0.,0.));
    B=normalize((b*s.x-a*t.x)*way+vec3(0.,1.e-9,0.));
}
// Without the pictures: what a painter blocks in first. Lines of writing on paper, a joint and
// slots on every unit of a cabinet, and plain paint on everything else.
vec3 blockedIn(vec2 st,float layer){
    vec2 t=st*2048.;
    float blur=max(length(dFdx(t)),length(dFdy(t)));
    if(layer>8.5){
        float down=mod(t.y,20.);
        float ink=step(.35,hash(vec2(floor(t.x/26.),floor(t.y/20.)+layer)))*step(6.,down)*step(down,12.);
        return vec3(.46,.44,.39)*(1.-.5*mix(ink,.2,smoothstep(2.,7.,blur)));
    }
    if(layer>4.5||(layer>2.5&&t.y>1030.&&t.y<1540.))return vec3(.30);
    float down=mod(t.y,96.);
    float joint=smoothstep(0.,5.,down)*smoothstep(96.,91.,down);
    float slot=step(.5,fract(t.x/16.))*step(34.,down)*step(down,78.);
    float seen_=1.-smoothstep(3.,14.,blur);
    float h=hash(vec2(floor(t.x/1024.)+layer,floor(t.y/96.)));
    return vec3(.09+.07*h)*(1.-.6*(1.-joint)*seen_)*(1.-mix(.12,.5*slot,seen_));
}
// Lights that work are busy: each blinks in its own time. The number stands in the place of
// the metal, because no light is made of metal.
float busy(float beat){
    if(beat<.04||resting.x>.5)return 1.;
    float wave=fract(beat*9.+weather.x*(.22+beat*1.5));
    return .10+.90*smoothstep(0.,.06,wave)*(1.-smoothstep(.52,.60,wave));
}
// Long tubes mirrored in glass. The other lamps stand for things that glow all over, such as
// screens, and would only leave a white ball.
vec3 tubes(vec3 N,vec3 v,float rough){
    vec3 sum=vec3(0.);
    for(int i=0;i<LAMPS;i++){
        if(lampAt[i].w<=0.)break;
        if(lampColor[i].w<1.5||seen[i]<=0.)continue;
        vec3 to=lampAt[i].xyz-p;
        sum+=lampColor[i].rgb*seen[i]/(1.+.32*dot(to,to))
            *illuminateTube(N,v,to,lampColor[i].w>2.5?vec3(0.,0.,TUBE):vec3(TUBE,0.,0.),vec3(0.),vec3(.04),rough);
    }
    return sum;
}
void pictured(float kind,vec3 v,vec3 N,float dist,float shelter,vec2 soil,vec4 grunge){
    vec3 rgb=vec3(0.);
    float alpha=1.;
    vec3 T=vec3(1.,0.,0.),B=vec3(0.,0.,1.);
    vec4 paint=vec4(.5,.5,.5,0.),finish=vec4(.6,.5,0.,.5);
    if(kind<30.5||(kind>34.5&&kind<35.5)){       // PRINT, and DECAL: a stain or a scratch on whatever is below
        vec2 st=rim.xy;
        float layer=rim.z;
        bool rich=layer>31.5;
        if(rich)layer-=32.;
        if(dot(N,v)<0.)N=-N;
        if(printing.x>.5){
            paint=texture2DArray(prints,vec3(st,layer));
            if(rich)finish=texture2DArray(prints,vec3(st,layer+1.));
        }else if(rim.w>.5&&kind<31.)paint=vec4(.35*screen(st*1.6,vec3(.5,.85,1.)),1.);
        else paint.rgb=blockedIn(st,layer);
        // The same picture hangs in several places. Each has its own dirt.
        vec3 base=paint.rgb*col.rgb*(.84+.32*grunge.r);
        if(kind>34.5){
            alpha=paint.a*(printing.x>.5?1.:0.);
            rgb=surfaceLight(p,N,v,vec4(base,1.),col.a,0.,shelter)*alpha;
        }else if(rim.w>.5){         // a screen: glass, and light behind it
            vec3 glass=lampLight(p,N,v,vec3(.006),vec3(.03),.62)+tubes(N,v,.2);
            rgb=glass+nearby*(.008+.02*grunge.g)+linearColor(paint.rgb)*col.rgb*1.5*rim.w*power.x;
        }else{
            float glow=paint.a;
            float rough=clamp(finish.r*col.a*(.85+.3*grunge.a),.09,.97);
            if(rich&&quality.x>0.){
                across(st,T,B);
                vec2 slope=(finish.ag*2.-1.)*1.15;
                float many=smoothstep(.8,4.,2048.*max(length(dFdx(st)),length(dFdy(st))));
                slope*=1.-.6*many;
                rough=mix(rough,max(rough,.5),many);
                N=normalize(T*slope.x+B*slope.y+N*sqrt(max(.05,1.-dot(slope,slope))));
                vec3 nx=dFdx(N),ny=dFdy(N);
                rough=sqrt(sqrt(min(1.,rough*rough*rough*rough+min(.18,.30*(dot(nx,nx)+dot(ny,ny))))));
            }
            rgb=surfaceLight(p,N,v,vec4(base*(1.-.85*glow),1.),rough,finish.b*(1.-glow),shelter);
            rgb+=linearColor(paint.rgb)*glow*2.6*busy(finish.b)*power.x;
        }
    }else if(kind<33.5){            // PIT: a tile has been taken up. 60 cm square, 42 cm deep
        const vec3 SIZE=vec3(.6,.6,.42);
        vec3 o=vec3(rim.x*SIZE.x,(1.-rim.y)*SIZE.y,0.);
        across(vec2(rim.x,1.-rim.y),T,B);
        vec3 d=vec3(dot(-v,T),dot(-v,B),max(.02,dot(v,N)));
        d.xy+=step(abs(d.xy),vec2(1e-4))*2e-4;
        vec3 t=(step(vec3(0.),d)*SIZE-o)/d;
        float far=min(t.z,min(t.x,t.y));
        vec3 q=o+d*far;
        vec3 base=vec3(.075,.072,.068)*(.6+.8*texture2D(wear,q.xy*.9+q.z).r);
        if(far==t.z){
            if(printing.x>.5)base=texture2DArrayLod(prints,vec3(col.rg+q.xy/SIZE.xy*vec2(.24,.25),rim.z),max(0.,log2(512.*fwidth(rim.x)+.01))).rgb;
            // They run deeper than any hand can reach.
            base*=.55;
        }else base*=.5+.9*smoothstep(.02,.0,abs(q.z-.05));
        // The deeper, the less of the lamps gets there.
        float sun=1./(1.+22.*q.z*q.z+3.*q.z);
        corner*=sun;
        for(int k=0;k<LAMPS;k++)seen[k]*=sun;
        rgb=surfaceLight(p,far==t.z?N:normalize(N+vec3(.001)),v,vec4(base,1.),.8,0.,shelter);
    }else if(kind>37.5){            // LIQUID: a glass pipe. `rim`: metres to the lamp below and above, which pipe, is it full?
        float number=rim.z,wet=step(.5,rim.w),t=weather.x;
        // How much of it there is behind this spot of the round glass.
        float through=clamp(dot(N.xz,normalize(v.xz+vec2(1e-5,0.))),0.,1.);
        float near_=min(rim.x,rim.y);
        // Glaring next to the lamps, and soon only a glimmer.
        float lamp=2.6*(exp(-rim.x*13.)+exp(-rim.y*13.))+.80*(exp(-rim.x*2.5)+exp(-rim.y*2.5));
        // What is dissolved in it drifts in soft clouds, in each pipe at its own pace.
        float around=atan(N.x,N.z);
        vec2 q=vec2(number*.37+around*.03,p.y*.31-t*(.010+.016*fract(number*.618)));
        float thick=smoothstep(.30,.68,texture2D(wear,q,3.).r*.6+texture2D(wear,q*2.7+.4,3.).b*.4);
        vec3 hue=linearColor(col.rgb);
        // Up close there are threads in it, like ink in water.
        vec2 w=vec2(around*.16+number*.71,p.y*.62-t*.016);
        float thread=(texture2D(wear,w,2.).g-.5)*19.+(texture2D(wear,w*2.3+.6,1.).r-.5)*7.;
        thread=exp(-thread*thread)*smoothstep(12.,4.,dist);
        float bright=(.022+lamp)*(.26+.80*thick+.85*thread)*mix(.08,1.,through*through);
        // Light that has come a long way has nothing left but the colour of the liquid.
        rgb=pow(hue,vec3(1.55-.95*min(1.,lamp*.55)))*bright;
        // Bubbles, on their way up.
        if(dist<9.&&quality.x>0.){
            vec2 c=vec2(around*2.2,(p.y-t*.10*(1.+fract(number*.37)))*17.);
            vec2 id=floor(c),f=fract(c)-.5;
            float h=hash(id+number*7.3),r=.08+.22*fract(h*17.);
            float d=length((f-(vec2(fract(h*31.),fract(h*53.))-.5)*.4)*vec2(1.,.8));
            float there=step(.90,h)*smoothstep(9.,5.,dist);
            rgb*=1.+there*(1.1*smoothstep(r,r*.75,d)-1.4*smoothstep(r*.72,r*.35,d));
        }
        rgb*=wet;
        // The lamp itself: a ring of light around the end of the pipe, with a black seal below it.
        float ring=smoothstep(.008,.012,near_)*smoothstep(.034,.020,near_);
        rgb=rgb*smoothstep(.004,.012,near_)+mix(hue,vec3(1.),.45)*ring*1.9;
        rgb*=mix(.03,1.,power.x);
        // The glass around it, never quite clean, and dull where something has dried up.
        float fres=.04+.96*pow(1.-through,4.);
        float scum=(1.-wet)*smoothstep(.35,.7,grunge.r)*.5+.12*smoothstep(.5,.8,grunge.g);
        rgb+=lampLight(p,N,v,mix(vec3(.006),vec3(.10,.095,.08),scum),vec3(.045),.16+.4*scum)+tubes(N,v,.14);
        rgb+=nearby*(.45*fres+.12*scum);
        rgb*=1.-.55*smoothstep(.34,.0,through);
    }else if(kind>36.5){            // CLEAR: glass. `col.a` is 0 for a flat pane with a frame around it
        if(dot(N,v)<0.)N=-N;
        float nv=clamp(dot(N,v),0.,1.);
        float fres=.04+.96*pow(1.-nv,5.);
        rgb=lampLight(p,N,v,vec3(0.),vec3(.04),.55)+tubes(N,v,.16)*.5;
        vec3 image=nearby*.5;
        if(echoEye.w>0.&&fres>.05&&dist<20.){
            vec3 r=reflect(-v,N);
            vec4 seen_=echoLight(p+N*.02,r,.08,dist);
            image=mix(image,seen_.rgb*.8,seen_.w*smoothstep(.05,.08,fres)*smoothstep(20.,14.,dist));
        }
        // Prints of fingers, and dust along the frame.
        float dirt=.012*smoothstep(.55,.8,grunge.g);
        if(col.a<.5)dirt+=.045*smoothstep(.09,.0,min(min(rim.x,rim.y),min(rim.z,rim.w))+.06*(grunge.g-.5))
            +.03*smoothstep(.56,.80,texture2D(wear,p.xy*.9+p.z*.7).b)*smoothstep(.4,.7,grunge.b);
        else fres=min(1.,fres+.25*pow(1.-nv,2.));   // the wall of a flask is thicker at its rim
        rgb+=image*fres+dirt*nearby;
        alpha=clamp(.015+fres*.85+dirt,0.,.92);
        if(col.a>.2&&col.a<.4){         // one side is silvered. looking_glass.rs shows what is in it
            if(dot(n,v)>0.){rgb+=image*vec3(.62,.70,.66);alpha=.94;}
            else{rgb*=.6;alpha=.34;}
        }
    }else if(kind>35.5){            // SMOOTH: plastic, enamel, steel, cloth and hide
        float mode=floor(col.a*.5+.01);
        float rough=clamp(col.a-2.*mode,.05,1.9);
        float metal=mode>.5&&mode<1.5?1.:0.;
        bool cloth=mode>1.5&&mode<2.5,hide=mode>2.5;
        if(dot(N,v)<0.)N=-N;
        vec3 flat_=N;
        vec3 a=abs(N);
        vec2 q=a.y>.7?p.xz:a.x>.7?p.zy:p.xy;
        vec4 fine=texture2D(wear,q*1.7+.31);
        vec3 base=col.rgb*(.90+.20*grunge.r)*(.94+.12*fine.b);
        rough=clamp(rough*(metal>.5?.66:.92)*(.82+.36*grunge.a),.07,.97);
        // Fingers and cloths leave traces on everything that shines.
        rough=mix(rough,max(rough,.5),.45*smoothstep(.46,.72,fine.g)*(1.-.5*metal));
        // Dust lies on top, dirt gathers in the corners and near the floor.
        float up_;
        float storey_;
        float tired=neglect(up_,storey_);
        float nook=1.-smoothstep(.35,.97,corner);
        float dirt=nook*(.30+.60*grunge.g)+.42*smoothstep(.50,.78,grunge.r)*(.4+fine.r)+.40*smoothstep(.34,.0,up_)*(.3+grunge.g);
        float dust=smoothstep(.75,.98,N.y)*(.25+.6*grunge.b);
        dirt=clamp(dirt*tired,0.,.80);
        base=mix(base,base*vec3(.32,.28,.22)+vec3(.007,.006,.004),dirt);
        base=mix(base,vec3(.115,.108,.095),dust*.20);
        rough=mix(rough,max(rough,.72),clamp(dirt*.6+dust*.5,0.,1.));
        vec2 slope=(texture2D(wear,q*.9+.6).ga-.5)*(metal>.5?.022:.05);
        if(quality.x>0.&&dist<9.){
            float near_=smoothstep(9.,3.,dist);
            if(cloth){
                vec2 w=(texture2D(wear,q*7.1).ga-.5)*.30+(texture2D(wear,q*2.3).rg-.5)*.34;
                slope+=w*near_;
            }else if(hide){
                // Creases where people sat, and cracks that nobody mended.
                vec4 skin_=texture2D(wear,q*2.6+.13),pore=texture2D(wear,q*9.7);
                float crease=smoothstep(.055,.0,abs(skin_.r-.5));
                slope+=((skin_.ga-.5)*.26+(pore.rg-.5)*.22)*near_;
                base*=1.-.10*crease*near_*(.4+grunge.g);
                rough=clamp(rough+.16*crease+.14*(pore.b-.5),.1,.95);
            }else{
                // The paint on sharp edges goes first. An edge is where the surface turns
                // quickly.
                float bend=length(dFdx(n)+dFdy(n))/max(1e-5,length(dFdx(p)+dFdy(p)));
                float edge=smoothstep(110.,210.,bend)*smoothstep(5.,2.,dist)*(1.-metal);
                float chip=edge*smoothstep(.40,.66,fine.r+.3*(grunge.g-.5));
                base=mix(base,mix(base*1.7+.02,vec3(.20,.19,.175),.5),chip*.75);
                rough=mix(rough,.6,chip);
                // Hairlines from forty years of wiping.
                vec4 hair=texture2D(wear,vec2(q.x*.8+q.y*.3,q.y*17.));
                base*=1.+(hair.r-.5)*.16*near_;
                rough=clamp(rough+(hair.g-.5)*.14*near_,.06,.97);
            }
        }
        vec3 X_=normalize(cross(N,abs(N.y)<.9?vec3(0.,1.,0.):vec3(1.,0.,0.)));
        N=normalize(N+X_*slope.x+cross(N,X_)*slope.y);
        vec3 nx=dFdx(N),ny=dFdy(N);
        rough=sqrt(sqrt(min(1.,rough*rough*rough*rough+min(.18,.30*(dot(nx,nx)+dot(ny,ny))))));
        rgb=surfaceLight(p,N,v,vec4(base,1.),rough,metal,shelter);
        if(cloth){
            // Thin cloth lets some of the light through, and its threads catch it at the rim.
            rgb+=surfaceLight(p,-flat_,-v,vec4(base,1.),.95,0.,shelter)*.42;
            rgb+=base*nearby*.25*pow(1.-clamp(dot(flat_,v),0.,1.),3.);
        }else if(echoEye.w>0.&&dist<14.&&rough<.42){
            // What stands around it shows in it.
            float graze=pow(1.-clamp(dot(N,v),0.,1.),5.);
            float f0=mix(.04,dot(linearColor(base),vec3(.33)),metal);
            float mirror=(f0+(1.-f0)*graze)*(1.-smoothstep(.16,.42,rough))*smoothstep(14.,9.,dist);
            if(mirror>.03){
                vec3 r=reflect(-v,N);
                r=normalize(r+flat_*max(0.,.03-dot(r,flat_)));
                vec4 seen_=echoLight(p+flat_*.01,r,rough,dist);
                rgb=max(rgb+(seen_.rgb-nearby*.5)*mirror*seen_.w,rgb*.5);
            }
        }
    }else{                          // MESH: a door of perforated steel. `rim.xy` is in metres
        if(dot(N,v)<0.)N=-N;
        vec2 q=rim.xy/PITCH;
        float fine=max(length(dFdx(q)),length(dFdy(q)));
        q.y/=.8660;
        float row=floor(q.y);
        vec2 f=vec2(fract(q.x+.5*mod(row,2.))-.5,(fract(q.y)-.5)*.866);
        // Seen from the side the holes close, because the sheet is a millimetre thick.
        float face_=clamp(dot(N,v),0.,1.);
        float hole=.40*clamp(1.15*face_+.12,0.,1.);
        float solid=smoothstep(hole-.09,hole+.09,length(f*vec2(1.,.40/max(hole,.05)*.5+.5)));
        solid=mix(solid,1.-3.63*.40*hole,smoothstep(.12,.45,fine));
        // The frame around it.
        solid=max(solid,step(min(min(rim.x,rim.z),min(rim.y,rim.w)),.035));
        alpha=solid;
        vec3 base=col.rgb*(.7+.6*grunge.r);
        rgb=surfaceLight(p,N,v,vec4(base,1.),clamp(.46*col.a*(.8+.5*grunge.g),.1,.95),.35,shelter)*alpha;
    }
    // Haze, like for everything else.
    shelter=min(shelter,1.);
    float haze=mix(hazeAt(dist),1.-exp(-dist*.0025),shelter);
    vec3 mist=mix(nightAir(-v),nearby*.35,shelter)*alpha;
    rgb=mix(rgb,mist,haze);
    if(alpha<.999&&quality.x<=0.)gl_FragColor=vec4(outputLight(rgb/max(alpha,.002))*alpha,alpha);
    else gl_FragColor=vec4(outputLight(rgb),alpha);
}
