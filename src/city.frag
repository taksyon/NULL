#version 120
#extension GL_EXT_texture_array : require
// The towers around the platform with their windows, balconies and screens, and the bridges to
// them. None of this is close enough to need the full lighting of lighting.glsl: the light of
// the city is worked out once at start-up (cityglow.rs).
varying vec3 p,n;
varying vec4 col;
varying vec4 tag;
varying vec4 more;
uniform vec3 eye,weather,quality;
uniform sampler2D wear;             // tiling grunge
uniform sampler2DArray paints;      // the materials of the interiors
uniform vec4 looks[12];             // see hall.frag
uniform sampler2D fall;             // the light that falls on the fronts
#define ROWS 32
uniform vec4 style[ROWS];           // how the fronts are made: four rows each, see skyline.rs
// SHARED_HAZE
// CITY_AIR
// c to the power of 2.2, near enough, without a single logarithm.
vec3 linearColor(vec3 c){return c*c*(.60+c*(.52-.12*c));}
float hash(vec2 q){vec3 t=fract(vec3(q.xyx)*.1031);t+=dot(t,t.yzx+33.33);return fract((t.x+t.y)*t.z);}
float line(float d,float w){return 1.-smoothstep(w,w+max(.0015,fwidth(d)),abs(d));}
float calm(){return gl_LightSource[7].ambient.x;}   // 1 for eyes that do not take flicker well

// --- rooms -----------------------------------------------------------------
// Colour of the lamp in a room: bulbs, cheap tubes, cold tubes. `warm` leans to the first.
vec3 bulb(float k,float warm){
    k=pow(k,.5+1.6*warm);
    return k<.46?vec3(1.,.585,.25):k<.70?vec3(1.,.79,.53):k<.86?vec3(.80,1.,.80):vec3(.64,.83,1.);
}
// A room somebody lives in, looked into through the point q of its window. `slope`: how far the
// line of sight moves sideways and up for every metre it goes in.
vec3 dwelling(vec2 q,vec2 slope,vec2 size,vec4 luck){
    float deep=2.9+1.8*luck.x;
    vec2 s=slope+vec2(1e-4);
    vec2 t=(step(vec2(0.),s)*size-q)/s;
    float far=min(deep,min(t.x,t.y));
    vec3 at=vec3(q+s*far,far);
    vec3 lamp=vec3(size.x*(.30+.4*luck.y),size.y-.42,deep*(.35+.3*luck.z));
    vec3 to=lamp-at;
    float fall_=1./(.55+dot(to,to));
    // Wallpaper, ceiling, floor.
    vec3 c=mix(vec3(.80,.66,.47),vec3(.56,.66,.62),step(.55,luck.w))*(.75+.35*luck.x);
    if(far==t.y)c=s.y>0.?vec3(.86):vec3(.20,.13,.08);
    else{
        // Shelves, a wardrobe, a door, pictures: blocks of different brightness.
        float u=far==t.x?at.z+9.:at.x;
        vec2 g=vec2(u/.78+luck.z*7.,at.y/1.05);
        float k=hash(floor(g)+luck.xy*37.);
        c*=k<.42?.22+.9*k:1.;
        c*=1.-.5*step(.62,k)*step(.12,fract(g.x))*step(fract(g.x),.80)*step(.2,fract(g.y))*step(fract(g.y),.75);
    }
    vec3 sum=c*fall_*2.3;
    // The lamp itself, if it is in view.
    vec3 ray=vec3(s,1.)*inversesqrt(1.+dot(s,s));
    vec3 w=lamp-vec3(q,0.);
    float b=dot(w,ray),h=max(dot(w,w)-b*b,0.);
    sum+=(3.2*smoothstep(.040,.018,h)+.10/(.05+4.*h))*step(b*ray.z,far+.02);
    return sum;
}
// An open floor of offices. The ceiling is what one sees from below, with its rows of lamps.
// `px`: metres in one pixel.
vec3 workplace(vec2 at,float floor_,vec2 slope,float high,float luck,float px){
    vec2 s=slope+vec2(1e-4);
    float y=s.y>0.?(high-floor_)/s.y:-floor_/s.y;
    float deep=4.6+4.*luck,far=min(deep,y);
    vec3 q=vec3(at.x+s.x*far,floor_+s.y*far,far);
    float near_=1.-smoothstep(.02,.07,px);
    vec3 sum;
    if(far<deep){
        if(s.y>0.){
            vec2 g=vec2(q.x/2.4,q.z/1.9+.3),c=fract(g);
            float lamp_=step(.16,c.x)*step(c.x,.84)*step(.40,c.y)*step(c.y,.58);
            // One in seven is broken.
            float works=step(.14,hash(floor(g)+luck*77.));
            vec2 to=(c-.5)*vec2(2.4,1.9);
            // Tiles in a grid, lit by the lamps between them.
            float tile=1.-.35*near_*step(.93,max(fract(q.x/.6),fract(q.z/.6)));
            sum=vec3(.13+.20*works/(1.+3.*dot(to,to)))*tile+2.8*lamp_*works;
        }else sum=vec3(.09,.085,.08)*(.6+.4*cos(6.2832*q.z/1.9));
    }else{
        // The far wall, brightest below the lamps, with what offices put in front of it.
        float g=q.x/2.6+luck*9.,id=floor(g),u=(g-id)*2.6;
        float k=hash(vec2(id,luck*41.)),wash=(.20+.80*smoothstep(-.4,high,q.y))*(.80+.20*cos(6.2832*q.x/2.4));
        vec3 c=vec3(.50,.49,.46)*(.72+.35*fract(k*13.));
        if(k<.34){
            // Shelves full of folders.
            vec2 b=vec2(u/.075,q.y/.36);
            float book=mix(.40,.16+.62*hash(floor(b)+id*3.),near_);
            float inside_=step(.2,u)*step(u,2.3)*step(q.y,2.15);
            c=mix(c,vec3(.44,.40,.35)*book*(1.-.6*step(fract(b.y),.10)),inside_);
        }else if(k<.56){
            // A door, and the notice board next to it.
            c=mix(c,vec3(.17,.12,.09),step(abs(u-.62),.46)*step(q.y,2.08));
            vec2 b=vec2(u-1.9,q.y-1.55);
            float board=step(abs(b.x),.52)*step(abs(b.y),.38);
            c=mix(c,vec3(.24,.17,.11)+.42*near_*step(.45,hash(floor(b/vec2(.16,.21))+id)),board);
        }else if(k<.74){
            // Panes, and a dark room behind them.
            c=mix(c,vec3(.05,.055,.06),step(.12,fract(u/.87))*step(.95,q.y)*step(q.y,2.35));
        }
        sum=c*wash*1.35;
    }
    // Desks in front of it. Of a screen one sees the back, or its light on a chair.
    float z=2.1+1.2*fract(luck*7.);
    vec2 b=vec2(at.x+s.x*z,floor_+s.y*z);
    if(far>z&&b.y<1.95){
        float id=floor(b.x/1.7),h=hash(vec2(id,luck*91.)),u=b.x-(id+.5)*1.7;
        float desk=step(b.y,.74)*step(.52,b.y)+step(abs(abs(u)-.70),.03)*step(b.y,.74);
        float screen=step(abs(u+.2),.29)*step(abs(b.y-1.02),.18)*step(.3,h);
        float chair=step(length((b-vec2((id+.5)*1.7+.42,.98))*vec2(1.,.62)),.21);
        // Somebody works late.
        float man=step(.86,h)*max(smoothstep(.115,.095,length((b-vec2((id+.5)*1.7+.42,1.27))*vec2(1.,.84))),
            smoothstep(.26,.23,abs(u-.42)+.34*max(0.,b.y-.98))*step(b.y,1.12));
        sum*=1.-.88*max(clamp(desk+screen+chair,0.,1.),man);
        sum+=vec3(.20,.34,.46)*.8*screen*step(.80,h);
    }
    return sum;
}
// What a pane sees in direction r when nothing shines behind it: clouds, and the big screens.
vec3 mirrored(vec3 at,vec3 r){
    vec3 sum=nightAir(r)*(.7+1.5*smoothstep(.40,.68,texture2D(wear,r.xz/(abs(r.y)+.2)*.11,2.).r)*step(0.,r.y));
    for(int i=0;i<5;i++){
        vec3 w=glowAt[i].xyz-at;
        float b=dot(w,r),h=dot(w,w)-b*b;
        sum+=glowTint[i].rgb*step(0.,b)*smoothstep(75.,30.,h)*.10*glowTint[i].w;
    }
    return sum;
}

// The windows of the neighbours in the same pane, bent by glass that is never quite flat.
// Nothing is looked up. They only have to be where one expects them.
vec3 neighbours(vec3 at,vec3 r){
    float level=max(length(r.xz),.12);
    vec2 to=r.xz/level;
    float side=atan(to.x,to.y)*7.64;            // 48 towers all around
    float id=floor(side),u=fract(side),h=hash(vec2(id,3.));
    float away=34.+46.*h;
    float y=at.y+r.y/level*away,top=-6.+58.*hash(vec2(id,7.));
    // Between them one sees the glow of the streets, above them the sky.
    if(u<.10+.16*h||y>top)return vec3(0.);
    vec2 g=vec2(u*away*.131/2.9,y/3.2),f=fract(g);
    float k=hash(floor(g)+id*17.);
    float shape=smoothstep(.12,.30,f.x)*smoothstep(.88,.70,f.x)*smoothstep(.22,.34,f.y)*smoothstep(.86,.74,f.y);
    return bulb(fract(k*31.),.6)*shape*step(.86,k)*(.06+.40*fract(k*57.))
        *(.5+.5*smoothstep(.03,.06,abs(f.x-.5)))*(.65+.35*step(fract(k*83.),f.y))-nightAir(r)*.45;
}

// --- walls -----------------------------------------------------------------
// One of the photographed materials in a tint of its own, with soot and the marks of rain.
// `px`: metres in one pixel. From far away only the tint is left of the photograph.
vec3 plaster(float kind,vec3 tint,vec2 st,float dirty,float px){
    vec3 base=tint*.95;
    float run=texture2D(wear,vec2(st.x*.17,st.y*.012)).r;
    float near_=1.-smoothstep(.016,.042,px);
    if(near_>0.){
        vec4 look=looks[int(kind+.5)];
        vec4 paint=texture2DArray(paints,vec3(st.x/look.x,-st.y/look.x,kind));
        vec3 seen=tint*mix(vec3(dot(paint.rgb,vec3(.30,.59,.11))),paint.rgb,look.y)*(look.z*mix(.45,1.,paint.a));
        base=mix(base,seen,near_);
        run+=.32*near_*(texture2D(wear,vec2(st.x*.9,st.y*.035)).r-.5);
    }
    float soot=texture2D(wear,st*.021).r;
    float dirt=clamp(.75*smoothstep(.40,.66,soot)+.30*smoothstep(.45,.70,run),0.,.92)*dirty;
    return linearColor(mix(base,base*vec3(.24,.215,.19),dirt));
}
// About as much light as cityglow.rs works out. Some old cards do not get the exact numbers.
vec3 aboutLight(vec3 at,vec3 N){
    return vec3(.044,.043,.058)*(.7+.3*N.y)+vec3(.92,.42,.165)*min(exp(-(at.y+58.)/21.),1.9)*(.6-.4*N.y);
}
// Light from the lightning on a surface that faces N.
vec3 struck(vec3 N){return stormLight()*(.05+.55*max(dot(N,stormSide()),0.)+.05*N.y);}

// A front. All measures in metres.
vec3 front(vec3 v,vec3 N,vec3 T,float dist){
    int k=int(tag.y+.5)*4;
    vec4 A=style[k],B=style[k+1],C=style[k+2],D=style[k+3];
    float bay=more.z>.1?more.z:3.2,high=A.x;
    vec2 at=vec2(dot(p,T)-tag.z,p.y);
    // Exactly what was handed over, in sixteenths. The card is a hair off between the corners,
    // and random numbers made from random numbers would turn that into sand.
    float seed=floor(tag.w*16.+.5)/16.;
    vec2 cell=floor(vec2(at.x/bay,at.y/high));
    vec2 f=at-cell*vec2(bay,high);
    vec3 light=(more.z>.1?texture2D(fall,more.xy).rgb:aboutLight(p,N))*.5;
    vec2 slope=vec2(dot(-v,T),-v.y)/max(dot(v,N),.07);
    vec4 luck=vec4(hash(cell+seed),hash(cell*1.7+seed+9.2),hash(cell*2.3+seed+31.),hash(cell*3.1+seed+57.));
    vec3 tint=col.rgb;
    float px=max(fwidth(at.x),fwidth(at.y));
    // Is somebody in? Offices are lit in groups or by whole floors, homes one by one.
    float on;
    if(D.x<1.5&&D.x>.5){
        float group=hash(vec2(floor(cell.x/6.+hash(vec2(cell.y,seed))*6.),cell.y*1.3+seed));
        float all_=step(1.-C.z*.35,hash(vec2(cell.y*2.1,seed+3.)));
        on=max(all_*step(.12,luck.x),step(1.-C.z,group))*step(.08,luck.y);
        luck.x=group;luck.w=hash(vec2(group,seed));
    }else on=step(1.-C.z,luck.x);
    float bright=on*(.10+1.05*luck.y*luck.y);
    vec3 lamp=bulb(luck.w,D.y);
    // One lit home in eleven likes it pink, violet or blue.
    if(D.x<.5||D.x>1.5)lamp=mix(lamp,luck.z<.4?vec3(1.,.20,.42):luck.z<.75?vec3(.50,.26,1.):vec3(.16,.52,1.),step(.91,fract(luck.z*7.+luck.w*3.)));

    vec2 lo=vec2(A.y*bay,B.x),hi=vec2(A.z*bay,B.y);
    bool corridor=D.x>1.5&&D.x<2.5;
    if(corridor&&f.y>=lo.y&&f.y<=high-.24){
        // An open corridor along the front, with doors and windows of small flats behind it, and a
        // tube under the ceiling every few metres. Over the parapet one looks into it.
        float deep=A.w,ceil_=high-.24;
        float y=slope.y>0.?(ceil_-f.y)/slope.y:-f.y/min(slope.y,-1e-4);
        float s=min(deep,y);
        vec3 q=vec3(at.x+slope.x*s,f.y+slope.y*s,s);
        // The nearest tube. Some are dead, some flicker, and every floor bought its own.
        float every=bay*2.;
        float n_=floor(q.x/every),x=(q.x-(n_+.5)*every),next_=n_+sign(x);
        // Three of them share a fuse, and where one has blown it stays dark for the winter.
        float row_=cell.y*2.3+seed;
        float fuse=step(.32,hash(vec2(floor(n_/3.),row_))),fuse2=step(.32,hash(vec2(floor(next_/3.),row_)));
        float state=hash(vec2(n_,cell.y*1.9)+seed),power=fuse*step(.26,state)*(.55+.6*fract(state*7.));
        power*=1.-(1.-calm())*step(.94,state)*step(.4,fract(sin(floor(weather.x*9.)*12.9+n_)*437.5));
        vec3 colour=fract(state*5.)<.55?vec3(.78,1.,.80):fract(state*5.)<.8?vec3(.70,.88,1.):vec3(1.,.72,.40);
        vec3 to=vec3(max(abs(x)-.6,0.),ceil_-.10-q.y,deep*.45-s);
        float got=power/(.22+dot(to,to));
        // The light of the neighbours.
        float state2=hash(vec2(next_,cell.y*1.9)+seed);
        got+=fuse2*step(.26,state2)*.8/(.22+to.y*to.y+to.z*to.z+(every-abs(x))*(every-abs(x)));
        vec3 wall=vec3(.30,.33,.30)*(.55+.45*hash(vec2(cell.y,seed)));
        if(s==y){
            wall=slope.y>0.?vec3(.40):vec3(.10);
            // The tube itself, in its tray.
            float tube_=step(abs(x),.60)*step(abs(s-deep*.45),.035)*step(0.,slope.y);
            return wall*(got*.34*colour+light*.4)+colour*tube_*power*3.5;
        }
        // The back wall: a door and a window for each flat.
        float flat_=floor(q.x/bay),u=q.x-flat_*bay;
        vec4 who=vec4(hash(vec2(flat_,cell.y)+seed),hash(vec2(flat_,cell.y)*1.9+seed),hash(vec2(flat_,cell.y)*2.7+seed),0.);
        float grime=texture2D(wear,q.xy*.23).r;
        wall*=.45+.9*grime;
        float door=step(.35,u)*step(u,1.22)*step(q.y,2.06),pane=step(1.65,u)*step(u,bay-.35)*step(1.0,q.y)*step(q.y,2.1);
        wall=mix(wall,mix(vec3(.10,.045,.035),vec3(.045,.075,.085),step(.5,who.x))*(.6+.8*who.y),door);
        vec3 sum=wall*(1.-pane)*(got*.36*colour+light*.35);
        float home=step(.66,who.z);
        float cloth=.35+.65*smoothstep(.2,.7,sin(q.x*31.+3.*sin(q.x*7.+who.x*9.))*.5+.5);
        sum+=pane*(vec3(.006)*got+home*bulb(who.y,.8)*(.16+.5*who.x*who.x)*cloth);
        // Things people leave outside their door.
        float junk=step(q.y,.35+.75*who.z)*step(.55,hash(vec2(floor(q.x/.55),cell.y)+seed))*step(1.4,u);
        return sum*(1.-.72*junk);
    }

    vec3 base=plaster(C.x,tint*C.y,at,D.z,px);
    // Joints between the storeys, and dirt that ran down from the sill of every window.
    base*=1.-.55*line(min(f.y,high-f.y),.018);
    float under=smoothstep(lo.x-.10,lo.x+.02,f.x)*smoothstep(hi.x+.10,hi.x-.02,f.x)*step(f.y,lo.y);
    float tongue=smoothstep(.40,.62,texture2D(wear,vec2(at.x*1.1+luck.x,at.y*.05)).g*.4+texture2D(wear,vec2(at.x*.8,at.y*.02)).b*.6);
    base*=1.-.62*under*tongue*smoothstep(lo.y+.3,lo.y-1.5,f.y+.25);
    vec3 rgb=base*light;

    if(corridor){
        // The parapet: painted long ago, sheets of different age.
        base*=.62+.6*hash(vec2(cell.x*.5,cell.y)+seed);
        return base*(light+vec3(.020,.017,.012)*step(f.y,lo.y));
    }

    if(D.x>3.5&&D.x<4.5){
        // A capsule: one steel box with a round window.
        vec2 c=f-vec2(bay,high)*.5;
        vec2 rim_=abs(c)-vec2(bay,high)*.5+.07;
        float gap_=smoothstep(.0,.05,max(rim_.x,rim_.y));
        base*=1.-.9*gap_;
        base*=1.-.35*line(abs(c.y)-high*.36,.012)-.3*line(abs(c.x)-bay*.38,.012);
        rgb=base*light;
        float r=length(c);
        float R=B.w;
        rgb+=base*vec3(.030)*smoothstep(R+.18,R+.06,r)*step(R,r);       // a flange around it
        if(r>R)return rgb;
        vec2 q=c+slope*A.w;
        if(length(q)>R){
            float along=(R-r)/max(length(q)-r,1e-3);
            return base*light*(.35+.4*along)+lamp*bright*.30*along*vec3(.5);
        }
        vec3 inside=dwelling(q+vec2(bay,high)*.5,slope,vec2(bay,high),luck)*lamp*bright;
        // Half the people have pulled the round blind.
        float shut=step(.45,luck.z)*step(q.y,R*(2.2*fract(luck.z*13.)-.6));
        inside=mix(inside,lamp*bright*.22*(.8+.2*sin(q.y*60.)*(1.-smoothstep(.02,.05,px))),1.-shut);
        vec3 R_=reflect(-v,normalize(N+T*(luck.x-.5)*.05+vec3(0.,(luck.y-.5)*.05,0.)));
        float fres=.05+.85*pow(1.-max(dot(N,v),0.),4.);
        return inside*(1.-fres)+mirrored(p,R_)*fres;
    }
    if(D.x>2.5&&D.x<3.5){
        // Machine floors: blank panels, and louvres with something hot behind a few of them.
        float open=step(1.-C.w,luck.z);
        if(open<.5||any(lessThan(f,lo))||any(greaterThan(f,hi))){
            vec2 panel=abs(fract(vec2(at.x/(bay*.5),at.y/(high*.5)))-.5)*vec2(bay,high)*.5;
            rgb*=1.-.5*line(max(panel.x-bay*.25,panel.y-high*.25)+.012,.012);
            return rgb*(.75+.5*hash(floor(vec2(at.x/(bay*.5),at.y/(high*.5)))+seed));
        }
        float slat=fract(f.y/.24);
        slat=mix(.25+.9*slat,.7,smoothstep(.05,.14,px));
        float hot=on*(.35+.65*luck.y)*smoothstep(hi.y,lo.y,f.y);
        return base*light*slat*.8+vec3(1.,.36,.10)*hot*.16*(1.-slat*.8);
    }

    // A window in a wall. Is this spot part of the opening?
    float inside_=step(lo.x,f.x)*step(f.x,hi.x)*step(lo.y,f.y)*step(f.y,hi.y);
    if(D.w>.9&&inside_<.5){
        // Towers of glass: also what hides the floors is a pane, with black paint behind it.
        vec2 g=vec2(hash(cell*3.7+seed),hash(cell*5.3+seed))-.5;
        vec3 R=reflect(-v,normalize(N+T*g.x*.03+vec3(0.,g.y*.03,0.)));
        rgb=rgb*.45+max(mirrored(p,R)+neighbours(p,R)*step(px,.3),vec3(0.))*(.045+.90*pow(1.-max(dot(N,v),0.),4.))*(1.1+.3*g.x);
    }
    float fine=1.-smoothstep(.10,.30,px);
    // Lamplight on the sill and on the wall around the opening.
    vec2 off=max(max(lo-f,f-hi),0.);
    float near_=dot(off,off);
    rgb+=base*lamp*bright*.05/(.12+near_*3.)*(1.-inside_);
    if(fine<=0.){
        // From far away a window is a soft point of light, and what is left of it depends on
        // how far somebody has pulled down the blind or drawn the curtain.
        vec2 a=lo,z=hi;
        float kind=fract(luck.z*5.),amount=fract(luck.z*17.);
        float dim=.55+.9*fract(luck.w*23.);
        if(kind<.38)z.y=mix(hi.y,lo.y,.85*amount);
        else if(kind<.72){a.x=mix(lo.x,hi.x,.45*amount);z.x=mix(hi.x,lo.x,.45*fract(amount*7.));}
        else dim*=.45;
        vec2 mid=(a+z)*.5,size=(z-a)*.5,whole=(hi-lo)*.5,centre=(lo+hi)*.5,soft=vec2(px*.6);
        vec2 e=smoothstep(size+soft,max(size-soft,vec2(0.)),abs(f-mid));
        vec2 E=smoothstep(whole+soft,max(whole-soft,vec2(0.)),abs(f-centre));
        float big=max(px*px,.01);
        float glass_=E.x*E.y*min(1.,4.*whole.x*whole.y/big);
        if(glass_>.01)rgb=mix(rgb,mirrored(p,reflect(-v,N))*(.05+.8*pow(1.-max(dot(N,v),0.),4.))+lamp*bright*.05,glass_);
        return rgb+lamp*bright*.44*dim*e.x*e.y*min(1.,4.*size.x*size.y/big);
    }
    if(inside_<.5)return rgb;
    float recess=A.w;
    vec2 q=f+slope*recess;
    vec2 miss=max(lo-q,q-hi);
    if(max(miss.x,miss.y)>0.){
        // The side of the opening. Which one, and how far in?
        vec2 room_=mix(f-lo,hi-f,step(vec2(0.),slope))/max(abs(slope),vec2(1e-4));
        float s=min(room_.x,room_.y)/recess;
        float turn=room_.y<room_.x?(slope.y>0.?1.25:.62):.85;
        vec3 side=base*light*turn*(1.-.45*s);
        return side+base*lamp*bright*(.10+.55*s*s);
    }
    // Frame and bars.
    vec2 rel=q-lo,span_=hi-lo;
    float w=B.z;
    float bars=step(min(min(rel.x,span_.x-rel.x),min(rel.y,span_.y-rel.y)),w);
    vec2 count=vec2(floor(B.w),floor(fract(B.w)*10.+.5));
    vec2 pane_=rel/span_*count,cut_=abs(fract(pane_+.5)-.5)*span_/count;
    bars=max(bars,step(cut_.x,w*.5)*step(.5,pane_.x)*step(pane_.x,count.x-.5));
    bars=max(bars,step(cut_.y,w*.5)*step(.5,pane_.y)*step(pane_.y,count.y-.5));
    vec3 frame=mix(vec3(.030,.032,.036),vec3(.19,.185,.17),step(.6,fract(seed*.37)))*(.7+.5*luck.w);
    if(bars>.5)return frame*(light+vec3(.004))+frame*lamp*bright*.06;
    // The glass. No two panes hang quite straight, so that each mirrors another bit of the city.
    vec2 tilt=vec2(hash(floor(pane_)+cell*3.1+seed),hash(floor(pane_)+cell*2.3+seed+5.))-.5;
    vec2 wave=sin(at.yx*vec2(1.7,1.3)+tilt*19.+1.4*sin(at*vec2(.8,1.1)+tilt.yx*31.))*.0045*D.w;
    vec3 R=reflect(-v,normalize(N+T*(tilt.x*.045+wave.x)+vec3(0.,tilt.y*.045+wave.y,0.)));
    float fres=.045+.90*pow(1.-max(dot(N,v),0.),4.);
    vec3 glass=max(mirrored(p,R)+neighbours(p,R),vec3(0.))*fres*(D.w+.35);
    if(on<.5){
        // Nobody in, or asleep: a trace of curtain, and once in a while only a television.
        float cloth=step(.5,luck.z)*(.6+.4*sin(q.x*29.+luck.w*30.));
        vec3 sleep_=base*light*.10*cloth;
        float tv=step(.955,luck.y)*step(D.x,.5);
        if(tv>0.){
            float t=weather.x*mix(1.,.22,calm())+luck.z*50.;
            float cut=floor(t*.37+.3*sin(t*.21)),glow=.35+.65*hash(vec2(cut,luck.z));
            glow*=.82+.18*sin(t*2.3+luck.x*9.);
            vec3 hue=mix(vec3(.30,.48,1.),vec3(.75,.72,.85),hash(vec2(cut,3.)));
            sleep_+=hue*glow*.085*(1.1-.35*q.y/high)*(.4+.6*cloth);
        }
        return glass+sleep_;
    }
    vec3 seen;
    if(D.x>.5){
        seen=workplace(vec2(at.x+slope.x*recess,0.),q.y,slope,high-.35,luck.w,px);
        // Slats, pulled down as far as somebody liked, and brightest below the lamps.
        float down=hi.y-span_.y*(.06+.95*luck.z)*step(.55,luck.z+.25*luck.y)+(fract(luck.y*41.)-.5)*.05*(f.x-bay*.5);
        float slat=.55+.45*step(.5,fract(q.y/.055));
        slat=mix(slat,.72,smoothstep(.012,.03,px));
        slat*=(.10+.24*smoothstep(lo.y,hi.y,q.y))*(.82+.18*cos(6.2832*(at.x+slope.x*.8)/2.4));
        // A few of them hang askew or have been bent apart by somebody who looked out.
        slat+=.30*smoothstep(.20,.05,length((q-lo-span_*vec2(fract(luck.y*17.),.45))*vec2(1.,2.6)))*step(.8,fract(luck.y*29.));
        seen=mix(seen,vec3(slat),step(down,q.y)*step(luck.z,.96));
        seen*=.62;
    }else{
        seen=dwelling(q,slope,vec2(bay,high-.2),luck);
        // What hangs between the glass and the room, a hand behind the pane.
        vec2 c=q+slope*.12;
        float kind=fract(luck.z*5.),amount=fract(luck.z*17.);
        float folds=.60+.40*sin(c.x*(26.+9.*luck.x)+2.*sin(c.x*5.3+luck.w*9.));
        folds=mix(folds,.62,smoothstep(.03,.09,px));
        vec3 cloth=mix(vec3(1.),mix(vec3(1.,.62,.40),vec3(.62,.85,.72),fract(luck.z*29.)),.6);
        // A lamp behind cloth is brightest where it hangs.
        vec2 to=(c-vec2(bay*(.30+.4*luck.y),high-.8))*vec2(.9,.7);
        vec3 lit=cloth*folds*(.10+.55/(1.+dot(to,to)*1.6));
        float x=(c.x-lo.x)/span_.x,y=(c.y-lo.y)/span_.y;
        if(kind<.30){
            // A blind, down to its own height.
            float slat=.72+.28*step(.5,fract(c.y/.06));
            slat=mix(slat,.86,smoothstep(.015,.035,px));
            seen=mix(seen,lit/max(folds,.2)*.5*slat,step(1.-amount*1.2,y));
        }else if(kind<.72){
            // Curtains, drawn as far as they go.
            float left=.12+.40*amount,right=1.-(.10+.45*fract(amount*7.));
            seen=mix(seen,lit,max(step(x,left),step(right,x)));
        }else if(kind<.90)seen=mix(seen,lit*1.15,.86);
        // One in eight: somebody stands there, and shifts their weight, or walks past.
        if(fract(luck.x*61.)>.87){
            float t=weather.x*(.10+.10*luck.y)+luck.w*60.;
            float go=mix(.5+.03*sin(t*4.),abs(fract(t*.35)-.5)*3.2-.3,step(.5,fract(luck.x*171.)));
            vec2 b=vec2(c.x-lo.x-go*span_.x,c.y-.15);
            float body=max(smoothstep(.105,.085,length((b-vec2(0.,1.50))*vec2(1.,.82))),
                smoothstep(.235,.205,abs(b.x)+.30*max(0.,b.y-1.12))*step(b.y,1.38));
            seen*=1.-.90*body;
        }
        // Bottles, pots and boxes on the sill.
        float thing=hash(vec2(floor(q.x/.17),cell.y*3.)+cell.x*7.+seed);
        float tall=.05+.30*fract(thing*7.);
        seen*=1.-.85*step(.62,thing)*step(q.y,lo.y+w+tall)*step(.12,fract(q.x/.17));
    }
    // Rain and years on the glass take some of the light and blur the rest.
    float film=texture2D(wear,q*vec2(.9,.35)+luck.xy).r;
    seen*=.80+.35*film;
    return glass+seen*lamp*bright*.62*(1.-fres);
}

// LED_WALL
// What lies on a roof: x how dark, y how wet and smooth, z how white. `top`: sheets of roofing
// felt from 1 on, and behind the point how many pigeons sit above.
vec3 roofing(vec2 q,float top,float px){
    vec3 sum=vec3(1.,0.,0.);
    if(top>=1.){
        // Sheets a metre wide, each laid a little over the next and sealed with tar.
        float strip=floor(q.x),along=(q.y+hash(vec2(strip,3.))*8.)/8.;
        float tone=hash(vec2(strip,floor(along)));
        vec2 rim=vec2(fract(q.x),fract(along));
        rim=min(rim,1.-rim)*vec2(1.,8.);
        float wobble=(texture2D(wear,q*.9).r-.5)*.09;
        float seam=smoothstep(.070+px,.030,min(rim.x,rim.y)+wobble)*step(px,.25);
        // Squares where it has leaked, brushed over with more tar.
        vec2 g=q/2.7,id=floor(g),f=abs(fract(g)-.5-(vec2(hash(id),hash(id+7.))-.5)*.4);
        float patch_=step(.70,hash(id+3.))*step(f.x+wobble*.4,.10+.12*hash(id+5.))*step(f.y-wobble*.4,.09+.14*hash(id+9.));
        // Cracks like the skin of a crocodile where the sun got at it, long ago.
        float crack=smoothstep(.60,.75,texture2D(wear,q*.11).g)*smoothstep(.55,.35,texture2D(wear,q*1.7).r)*step(px,.05);
        sum=vec3((.70+.55*tone)*(1.-.70*seam)*(1.-.45*patch_)*(1.-.4*crack),.55*seam+.35*patch_,0.);
    }
    float mess=fract(top);
    if(mess>.01&&px<.09){
        // Pigeons sit in the same places all their life. Splashes of two sizes below them.
        float where=smoothstep(.44,.66,texture2D(wear,q*.083).b)*mess;
        float ragged=(texture2D(wear,q*2.7).r-.5)*.16;
        for(int i=0;i<2;i++){
            float size=i==0?.21:.095;
            vec2 g=q/size,id=floor(g);
            float luck=hash(id+float(i)*31.);
            vec2 off=fract(g)-.5-(vec2(hash(id+11.),hash(id+23.))-.5)*.5;
            float r=length(off*vec2(1.,.75+.5*luck))+ragged;
            sum.z=max(sum.z,step(luck,where*.95)*smoothstep(.27,.13,r)*(.45+.55*hash(id+41.)));
        }
        sum.z=max(sum.z,where*.16)*smoothstep(.09,.03,px);
    }
    return sum;
}

void main(){
    vec3 v=eye-p;
    float dist=length(v);
    v/=dist;
    vec3 N=normalize(n);
    vec3 rgb;
    vec3 T=abs(N.y)>.7?vec3(1.,0.,0.):normalize(vec3(N.z,0.,-N.x));
    bool struck_=stormLight().b>0.;
    if(tag.x<.5){                   // a front
        rgb=front(v,N,T,dist);
        if(struck_)rgb+=linearColor(col.rgb*.4)*struck(N);
    }else if(tag.x<1.5){            // concrete, sheet metal, brick
        // Seen from the nearest of three sides. A pipe has no flat side of its own.
        vec3 an=abs(N);
        vec2 st=an.y>.7?p.xz:an.x>an.z?p.zy:p.xy;
        float dirty=1.;
        if(tag.w<-.5){              // a pipe: along it and around it, and no streaks from rain
            float axis=floor(-tag.w),r=fract(-tag.w);
            st=axis<1.5?vec2(p.x,atan(N.z,N.y)*r):axis<2.5?vec2(p.y,atan(N.x,N.z)*r):vec2(p.z,atan(N.x,N.y)*r);
            dirty=.4;
        }
        float px=max(fwidth(st.x),fwidth(st.y));
        vec3 base=plaster(tag.y,col.rgb,st,dirty,px);
        vec3 light=(more.w>.5?more.rgb:aboutLight(p,N))*.6+vec3(.0012,.0014,.002);
        // Water stands on whatever is level, and mirrors the sky.
        float pool=0.,smooth_=0.;
        vec3 M=N;
        if(N.y>.7){
            if(tag.z>0.)pool=smoothstep(.44,.56,texture2D(wear,p.xz*.075).r+.10*texture2D(wear,p.xz*.31).r)*tag.z;
            if(tag.w>.01){
                vec3 on=roofing(p.xz,tag.w,px);
                base=mix(base*on.x,vec3(.30,.29,.255),on.z*(1.-.7*pool));
                smooth_=on.y;
                M=normalize(N+vec3(smooth_*.10*(texture2D(wear,p.xz*.7).r-.5),0.,0.));
            }
            base*=1.-.45*pool;
        }
        rgb=base*light;
        if(struck_)rgb+=base*struck(N);
        // What is level and wet mirrors the city, the rest only where one looks along it.
        // What would be too little for the eye is not worked out.
        float ahead=1.-max(dot(N,v),0.);
        float fres=(.03+.85*ahead*ahead*ahead*ahead)*(.22+.78*max(pool,smooth_));
        fres=1.1*(fres*(N.y>.7?1.:.35*smoothstep(.6,.75,ahead))-.004);
        if(fres>0.)rgb+=mirrored(p,reflect(-v,M))*fres;
    }else if(tag.x<2.5){            // light
        float power=tag.y;
        // A last number above 0 makes it breathe that many times a second.
        if(tag.z>0.){
            float beat=.5+.5*sin(6.2832*(weather.x*tag.z+tag.w));
            power*=.06+.94*beat*beat;
        }
        // Milky glass and paper are brightest where one looks straight at them.
        float facing=max(dot(N,v),0.);
        rgb=linearColor(col.rgb)*2.2*power*(.26+.84*facing*facing);
        if(tag.w>500.){
            // The door of a balcony: a curtain in folds, not quite closed, lit from
            // the ceiling behind it, with the shadow of a table at the bottom.
            float u=dot(p,T),y=p.y-tag.w+1000.,h=hash(floor(vec2(p.y*.29,(p.x+p.z)*.1)));
            float folds=.74+.26*sin(u*31.+2.2*sin(u*6.3+h*9.));
            float shut=smoothstep(.12,.18,abs(fract(u*.47+h)-.5));
            float room=mix(.30,1.3,smoothstep(.1,2.,y))*(1.-.6*step(y,.72)*step(.4,fract(u*.9+h*3.)));
            rgb*=mix(1.5*room,folds*mix(.45,1.05,smoothstep(0.,1.9,y)),shut);
        }
    }else rgb=screenLight(tag.zw,tag.y,linearColor(col.rgb),max(dot(N,v),0.))+vec3(.0025,.003,.004);
    // The air in between.
    rgb=rgb*clearAt(dist)+airUpTo(dist)*threads(-v,dist);
    // High up it is cloud. What is lost in it has to be exactly the sky of heaven.frag.
    if(p.y>CEILING-34.){
        float c=cloudAt(p.xz,1.5).x;
        float lost=smoothstep(CEILING-26.,CEILING+30.,p.y+(c-.5)*44.);
        if(lost>0.)rgb=mix(rgb,airLayer(6.).rgb*threads(-v,400.)+airLayer(7.).rgb,lost);
    }
    gl_FragColor=vec4(quality.x>0.?rgb:pow(rgb/(1.+.55*rgb),vec3(1./2.2)),1.);
}
