#version 120
#extension GL_EXT_texture_array : require
#extension GL_EXT_gpu_shader4 : require
// Interiors, streets and machines. Vertices carry a surface type instead of
// texture coordinates: photographed materials are projected onto the faces from
// the world position, and screens, server lights or plasma are drawn by formula.
#define BAKED
// SHARED_LIGHT
varying vec3 p,n,local;
varying vec4 col;
varying vec2 tag,spot;
uniform vec3 eye,weather;           // weather.x is the clock
uniform vec3 power;                 // x: 1 while this place has electricity
uniform sampler2D wear;             // tiling grunge
uniform sampler2DArray paints;      // colour, cavity
uniform sampler2DArray finishes;    // normal xy, roughness, metal
uniform vec4 looks[12];             // metres per repeat, colour kept, 1/brightness, relief
uniform sampler2DArray heights;     // 1 at the surface, 0 at the bottom of the joints
uniform float deep[12];             // how far down that is, in metres

float hash(vec2 q){vec3 t=fract(vec3(q.xyx)*.1031);t+=dot(t,t.yzx+33.33);return fract((t.x+t.y)*t.z);}
// A line of half width w at d=0, softened to one pixel.
float line(float d,float w){return 1.-smoothstep(w,w+max(.0015,fwidth(d)),abs(d));}

// --- relief ---------------------------------------------------------------
// Walls are flat boxes. To make bricks, tiles and ribs stand out, follow the line
// of sight below the surface until it meets the height map, and show what lies
// there. `down` says how the place on the texture changes for every metre of
// depth, `lod` which of the smaller copies of the map is the right one.
float heightAt(vec2 st,float kind,float lod){return texture2DArrayLod(heights,vec3(st,kind),lod).r;}
float sink(inout vec2 st,vec2 down,float depth,float kind,float lod){
    float steps=clamp(length(down)*depth*180.,8.,26.);  // long ways need more steps
    float h=1.,at=1.,last=1.,above=0.;
    vec2 stride=down*depth/steps;
    for(int i=0;i<26;i++){
        h=heightAt(st,kind,lod);
        if(h>=at)break;
        above=at-h;
        last=at;
        at-=1./steps;
        st+=stride;
    }
    // The meeting point lies between the last two steps.
    float over=max(h-at,0.);
    float back=at<1.?over/max(over+above,1e-4):0.;
    st-=stride*back;
    return at+back/steps;
}
// Whether the light from direction `l` (along T, B and N) reaches the bottom of a joint.
float reliefShade(vec2 st,float at,vec3 l,float depth,float scale,float kind,float lod){
    vec2 stride=vec2(l.x,-l.y)/max(l.z,.12)*depth/scale*(1.-at)/6.;
    float dark=0.;
    for(int i=1;i<6;i++){
        float k=float(i)/6.;
        dark=max(dark,(heightAt(st+stride*float(i),kind,lod)-mix(at,1.,k))*(1.-.5*k));
    }
    return 1.-smoothstep(.02,.30,dark);
}

// Rows of tiny status lights and drive bays on the front of a server.
vec3 leds(vec2 uv,vec3 tint){
    vec2 bay=vec2(.6,.045);
    vec2 cell=floor(uv/bay);
    vec2 f=fract(uv/bay);
    float seam=smoothstep(0.,.12,f.y)*smoothstep(0.,.02,f.x);
    // The front panels only reflect the room, so they go dark with it.
    vec3 rgb=nearby*vec3(.05,.06,.075)*(.6+.8*hash(cell))*seam;
    vec2 dots=vec2(24.,1.);
    vec2 id=floor(f*dots);
    vec2 g=(fract(f*dots)-.5)*vec2(.025,.045);
    float h=hash(id+cell*7.3);
    float blink=step(.45,fract(h*9.+weather.x*(.25+h*1.7)));
    float dot_=smoothstep(.0075,.0045,length(g));
    float used=step(.72,h)*step(id.x,9.);
    vec3 c=mix(tint,vec3(1.,.45,.12),step(.95,hash(id+cell)));
    // Far away the dots melt into an even glow instead of flickering.
    float far=smoothstep(.006,.03,fwidth(uv.x));
    rgb+=c*power.x*mix(dot_*used*blink*2.6,.05*used,far);
    return rgb;
}
// A terminal with lines of text and a few graphs.
vec3 screen(vec2 uv,vec3 tint){
    vec2 q=uv/vec2(.021,.026);
    vec2 cell=floor(q);
    vec2 f=fract(q);
    float page=floor(weather.x*.35+hash(floor(uv*1.3))*9.);
    float word=step(.32,hash(vec2(floor(cell.x*.5)+page,cell.y)));
    float margin=step(hash(vec2(cell.y,page)),.75);
    float ink=word*margin*step(.25,f.y)*step(.18,f.x);
    ink=mix(ink,.35*word,smoothstep(.2,.9,fwidth(q.y)));
    vec3 rgb=tint*(.10+.62*ink);
    rgb+=vec3(1.,.35,.45)*step(.93,hash(vec2(cell.y,3.+page)))*ink*.5;
    rgb*=.92+.08*sin(uv.y*900.+weather.x*8.);
    return rgb*1.5*power.x;
}
// Boxes, books and bottles on shelves of 40 cm.
vec3 shelf(vec2 uv,vec3 tint,out float rough){
    float row=floor(uv.y/.4);
    float y=fract(uv.y/.4);
    float slot=floor(uv.x/.085+hash(vec2(row,1.))*7.);
    float x=fract(uv.x/.085+hash(vec2(row,1.))*7.);
    float h=hash(vec2(slot,row));
    float tall=.45+.42*h;
    float body=step(y,tall)*smoothstep(0.,.08,x)*smoothstep(1.,.92,x)*step(.12,hash(vec2(slot,row+5.)));
    vec3 c=mix(vec3(.30,.20,.13),mix(vec3(.12,.22,.27),vec3(.42,.36,.27),fract(h*7.)),fract(h*13.));
    float label=step(.5,h)*line(y-tall*.6,.05)*step(.2,x)*step(x,.8);
    rough=.75;
    vec3 rgb=mix(tint*.07,c*(.7+.4*x)+label*.35,body);
    return mix(rgb,vec3(.13,.09,.06),step(.94,y));
}

// A room behind a window, worked out from the direction of view alone. The back
// wall, ceiling and side walls shift against the frame as one walks past.
vec3 roomBehind(vec3 v,vec3 N,vec3 T,vec3 light){
    vec3 size=vec3(3.,4.,2.6);                              // width, height, depth
    vec2 at=vec2(dot(p,T),p.y);
    vec2 id=floor(at/size.xy);
    vec3 o=vec3(at-id*size.xy,0.);
    vec3 d=vec3(dot(-v,T),-v.y,max(.02,dot(v,N)));
    d.xy+=step(abs(d.xy),vec2(1e-4))*2e-4;
    vec3 t=(step(vec3(0.),d)*size-o)/d;
    float far=min(t.z,min(t.x,t.y));
    vec3 q=o+d*far;
    float h=hash(id+floor(dot(p,N)));
    vec3 c;
    if(far==t.y)c=d.y>0.?vec3(.55)+3.*smoothstep(.5,.1,abs(q.x-1.5))*smoothstep(.9,.5,abs(q.z-1.3)):vec3(.10);
    else{
        // Shelves, posters and doors: blocks of different brightness.
        float u=far==t.z?q.x:q.z+7.;
        vec2 g=vec2(u/.62+h*5.,q.y/.8);
        float k=hash(floor(g)+id*7.);
        c=mix(vec3(.20,.17,.14),vec3(.36,.33,.30),k)*(.35+.65*smoothstep(.0,.06,fract(g.x)))*(.45+.4*q.y/size.y);
        c*=1.-.65*step(q.y,1.1)*step(.4,k);
    }
    c*=1.-.24*q.z/size.z;
    // Blinds, pulled down to a different height everywhere.
    float down=4.*(.42+.58*hash(id+3.));
    float slat=smoothstep(.25,.4,abs(fract(at.y/.07)-.5));
    slat=mix(slat,.5,smoothstep(.01,.04,fwidth(at.y)));
    float blind=step(down,o.y)*step(.35,h);
    return light*mix(c,vec3(.26)*slat,blind*.85);
}

// Lamps with a loose contact. The same as Lamp::stutter in level.rs.
float stutter(float k){
    float t=weather.x;
    float wave=sin(t*2.3+k*9.)+sin(t*5.9+k*4.)+sin(t*37.+k)*.8;
    return clamp((wave+1.5)*1.6,.08,1.);
}
// How run-down a storey is: worst below ground, best at the top. Also gives the
// height above its floor.
float neglect(out float up){
    if(p.y<-.2){up=p.y+6.;return 1.15;}
    float i=floor((p.y+.02)/5.);
    if(p.x>43.){up=p.y-i*5.;return 1.05;} // Lethe House: nobody is paid to clean it
    if(p.y<4.7){up=p.y-.3;return .85;}
    up=p.y-i*5.;
    return i<1.5?.8:i<2.5?.7:i<3.5?.95:i<4.5?.5:.4;
}
// Everything the cleaners never get to. Changes colour and finish of a surface.
void age(inout vec3 base,inout float rough,inout float metal,vec2 uv,bool flatFace,vec4 grunge,float outside){
    float up;
    float amount=mix(neglect(up),1.1,outside);
    vec4 broad=texture2D(wear,uv*.061+vec2(.37,.11));
    vec4 fine=texture2D(wear,uv*.71);
    float shine=0.;                 // spills that never dried up
    // Dirt gathers where walls meet floors and under everything that stands.
    float nook=1.-smoothstep(.35,.97,corner);
    float dirt=nook*(.45+.7*grunge.g);
    if(flatFace){
        // Trodden-in grime with darker spills. Two turned layers hide the
        // direction the grunge texture has.
        vec2 q=mat2(.8,-.6,.6,.8)*uv;
        float worn=texture2D(wear,q*.093).r+.5*(texture2D(wear,q.yx*.31).g-.5);
        dirt+=.62*smoothstep(.40,.68,worn);
        float spill=smoothstep(.56,.68,texture2D(wear,q*.043+vec2(.6,.2)).r+.22*(grunge.g-.5));
        dirt+=.30*spill;
        shine=spill*.65*step(.5,n.y);
    }else{
        // Splashes at the foot, and streaks where water ran down.
        float run=texture2D(wear,vec2(uv.x*.31,uv.y*.035)).r+.30*(texture2D(wear,vec2(uv.x*1.7,uv.y*.08)).g-.5);
        float streak=smoothstep(.50,.70,run)*smoothstep(-1.,3.4,up);
        dirt+=.60*smoothstep(.8,.0,up)*(.35+grunge.r);
        dirt+=.70*streak+.38*smoothstep(.48,.72,broad.r);
        rough=mix(rough,.9,streak*.5);
    }
    dirt=clamp(dirt*amount,0.,.86);
    // Grime is dull. What is left of the polish shows in between.
    if(flatFace)rough=mix(rough,.80,smoothstep(.12,.55,dirt)*.8);
    rough=mix(rough,.24,shine);
    vec3 grime=base*vec3(.21,.185,.15)+vec3(.012,.010,.007);
    base=mix(base,grime,dirt);
    // Bare metal rusts from the seams and wherever the paint is gone.
    float worn=broad.r*.62+fine.r*.30+nook*.30+(up<.5?.10*(1.-up*2.):0.);
    float rust=metal*smoothstep(.56,.78,worn)*amount*.8;
    base=mix(base,mix(vec3(.13,.060,.032),vec3(.25,.125,.06),fine.g),rust);
    rough=mix(rough,.93,rust);
    metal*=1.-rust*.9;
}

// Walls are painted in two tones, the way it is done where many people pass: a
// tough gloss up to the hip, plaster above it, and a line between the two that
// belongs to the storey. Trolleys have scraped it and the damp lifts it off.
// The top storeys and their guests are spared.
void dado(inout vec3 base,inout float rough,inout vec2 slope,vec2 uv,float gray,vec4 grunge){
    float up;
    neglect(up);
    float i=floor((p.y+.02)/5.);
    bool home=p.x>43.;
    if((!home&&i>3.5)||up<0.||up>1.3)return;
    // In Lethe House it is what was left in the pot, a little darker.
    vec3 gloss=col.rgb*vec3(.50,.47,.45),mark=col.rgb*.32;
    if(!home){
        gloss=i<.5?vec3(.145,.20,.21):i<1.5?vec3(.175,.225,.28):i<2.5?vec3(.165,.235,.20):vec3(.115,.13,.15);
        mark=i<.5?vec3(.52,.40,.14):i<1.5?vec3(.42,.46,.49):i<2.5?vec3(.40,.10,.085):vec3(.53,.31,.10);
    }
    const float TOP=1.12;
    // Nobody pulled a straight line along the whole building.
    float edge=TOP+.006*(grunge.r-.5);
    float under=1.-smoothstep(-.002,.002,up-edge);
    float line_=(home?.4:1.)*(smoothstep(-.002,.002,up-edge)-smoothstep(-.002,.002,up-edge-(home?.02:.06)));
    float coat=max(under,line_);
    // Flakes: more of them low down, at the seams and where things knock.
    float damp=texture2D(wear,uv*vec2(.19,.23)+.31).r;
    float chip=texture2D(wear,uv*1.35+.17).g*.55+texture2D(wear,uv*3.7).r*.20+damp*.45;
    chip+=.10*smoothstep(.35,.0,up)+.05*smoothstep(.10,.0,abs(up-.86))+.05*(1.-corner);
    float off=smoothstep(.70,.725,chip);
    // Long black scrapes at the height of a trolley.
    float scrape=smoothstep(.60,.72,texture2D(wear,vec2(uv.x*.21,uv.y*5.3)).g)*smoothstep(.17,.02,abs(up-.80));
    vec3 paint=mix(gloss,mark,line_)*(.78+.44*gray);
    paint*=1.-.45*scrape;
    // The rim of a flake catches the light and shows the coat below it.
    float rim=smoothstep(.675,.70,chip)-off;
    paint=mix(paint,paint*1.5+.03,rim*.6);
    float cover=coat*(1.-off);
    base=mix(base*mix(1.,.72,coat),paint,cover);
    rough=mix(rough,.34+.25*grunge.b+.2*scrape,cover);
    slope*=mix(1.,.55,cover);
}

void main(){
    vec3 v=eye-p;
    float dist=length(v);
    v/=dist;
    vec3 N=normalize(n);
    float kind=tag.x,shelter=tag.y;
    nearby=room.rgb;
    lookUp(spot);
    vec3 a=abs(N);
    bool flatFace=a.y>.7;
    // Face coordinates in metres. T and B are the directions of u and v.
    vec3 T=flatFace?vec3(1.,0.,0.):normalize(vec3(N.z,0.,-N.x));
    vec3 B=cross(N,T);
    vec2 uv=flatFace?p.xz:vec2(a.x>.6?p.z:p.x,p.y);
    vec4 grunge=texture2D(wear,uv*.23);
    vec3 rgb;
    float alpha=1.;                  // see-through kinds return premultiplied colour

    if(kind<11.5){
        int i=int(kind+.5);
        vec4 look=looks[i];
        vec2 st=vec2(dot(p,T),-dot(p,B))/look.x;
        vec2 dx=dFdx(st),dy=dFdy(st);
        float depth=deep[i]*smoothstep(13.,7.,dist);
        if(quality.x>0.&&quality.z==0.&&depth>.0004){
            vec3 l=vec3(dot(v,T),dot(v,B),max(dot(v,N),.16));
            float lod=max(0.,log2(512.*max(length(dx),length(dy)))-.5);
            float at=sink(st,vec2(-l.x,l.y)/(l.z*look.x),depth,kind,lod);
            // Joints lie in the shadow of the lamp that matters most here.
            float best=0.;
            int lamp=0;
            for(int k=0;k<LAMPS;k++){
                vec3 to=lampAt[k].xyz-p;
                float far=dot(to,to);
                float power_=far<lampAt[k].w*lampAt[k].w?seen[k]*dot(lampColor[k].rgb,vec3(1.))*max(dot(to,N),0.)/(far*sqrt(far)+.1):0.;
                if(power_>best){best=power_;lamp=k;}
            }
            if(best>0.&&at<.96){
                vec3 to=normalize(lampAt[lamp].xyz-p);
                seen[lamp]*=mix(1.,reliefShade(st,at,vec3(dot(to,T),dot(to,B),dot(to,N)),depth,look.x,kind,lod),smoothstep(12.,6.,dist));
            }
            // Little of the light in the room finds its way down there either.
            corner*=mix(1.,.55+.45*at,smoothstep(13.,7.,dist));
        }
        vec4 paint=texture2DArrayGrad(paints,vec3(st,kind),dx,dy);
        vec4 finish=texture2DArrayGrad(finishes,vec3(st,kind),dx,dy);
        // The photograph supplies the variation, the tint the average colour.
        float gray=dot(paint.rgb,vec3(.30,.59,.11));
        vec3 base=col.rgb*mix(vec3(gray),paint.rgb,look.y)*look.z;
        base*=mix(.45,1.,paint.a);
        // Broad stains and dirt hide the repetition of the photograph.
        base*=.86+.30*grunge.r;
        // Plastic and cloth use the plaster as well, but nobody painted a line across
        // them. They are marked by adding 3 to the gloss (outfit.rs).
        bool wall=col.a<2.5;
        float rough=clamp(finish.b*(wall?col.a:col.a-3.)*(.85+.3*grunge.a),.09,.97);
        float metal=finish.a;
        vec2 slope=(finish.rg*2.-1.)*look.w;
        if(i==1&&wall){
            // Plaster doubles as office cladding: joints every 1.2 m, and a
            // square grid on ceilings.
            vec2 tile=flatFace?vec2(1.2,1.2):vec2(1.2,8.);
            vec2 g=(abs(fract(uv/tile)-.5)-.5)*tile;
            float joint=max(line(g.x,.004),flatFace?line(g.y,.004):0.);
            if(!flatFace&&shelter>.5)dado(base,rough,slope,uv,gray*look.z,grunge);
            base*=1.-.55*joint;
        }else if(i==2){
            // Polished slabs with hairline joints.
            vec2 g=(abs(fract(uv/1.5)-.5)-.5)*1.5;
            base*=1.-.5*max(line(g.x,.002),line(g.y,.002));
            rough*=.8+.6*grunge.g;
        }
        age(base,rough,metal,uv,flatFace,grunge,step(shelter,.5));
        float wetness=0.;
        if(shelter<.5){
            // Rain: standing water on flat things, streaks on walls.
            // Undersides only drip.
            float wet=N.y<-.7?.12:flatFace?smoothstep(.42,.6,grunge.r):.35+.4*grunge.b;
            wetness=flatFace?wet:0.;
            base*=1.-.3*wet;
            rough=mix(rough,flatFace?.12:.3,wet*.8);
            slope*=1.-.7*wet;
        }
        // Far away one pixel covers many bumps. Their highlights would sparkle, so
        // the bumps turn into roughness.
        float many=smoothstep(.012,.09,max(length(dx),length(dy)));
        slope*=1.-.75*many;
        rough=mix(rough,max(rough,.55),many*(1.-wetness*.6));
        N=normalize(T*slope.x+B*slope.y+N*sqrt(max(.05,1.-dot(slope,slope))));
        rgb=surfaceLight(p,N,v,vec4(base,1.),rough,metal,shelter);
        // Polished floors mirror the lit ceiling at grazing angles.
        float graze=pow(1.-clamp(dot(N,v),0.,1.),5.);
        rgb+=nearby*shelter*graze*(1.-rough)*.8;
    }else if(kind<19.5){            // WINDOW
        vec3 light=linearColor(col.rgb);
        rgb=roomBehind(v,N,T,light*1.1*power.x+vec3(.006,.008,.012));
        // Grime on the pane, and the street mirrored in it.
        float smear=smoothstep(.35,.75,grunge.r);
        rgb*=1.-.55*smear;
        rgb+=surfaceLight(p,N,v,vec4(vec3(.02+.03*smear),1.),.18+.5*smear,0.,shelter);
    }else if(kind<20.5){            // GLOW
        rgb=linearColor(col.rgb)*mix(.012,1.9,power.x);
        // A last value above 2 marks a lamp that flickers.
        if(col.a>1.5)rgb*=stutter(col.a-2.);
    }else if(kind<21.5){            // SCREEN
        rgb=surfaceLight(p,N,v,vec4(.01,.012,.016,1.),.25,0.,shelter)
            +linearColor(col.rgb)*screen(uv,vec3(1.))*.9;
    }else if(kind<22.5){            // LEDS
        rgb=flatFace?vec3(0.):leds(uv,linearColor(col.rgb))
            +surfaceLight(p,N,v,vec4(.10,.115,.13,1.),.45,.6,shelter)
                *mix(smoothstep(0.,.14,fract(uv.y/.045)),.9,smoothstep(.004,.02,fwidth(uv.y)));
    }else if(kind<23.5){            // LEAF
        // Leaves are single sheets: light them from whichever side is seen, and
        // let some light through.
        if(dot(N,v)<0.)N=-N;
        vec3 front=surfaceLight(p,N,v,vec4(col.rgb*(.8+.5*grunge.g),1.),.55,0.,shelter);
        vec3 back=surfaceLight(p,-N,-v,vec4(col.rgb*vec3(1.,1.1,.5),1.),.9,0.,shelter);
        rgb=front+back*.35;
    }else if(kind<24.5){            // SHELF
        float rough;
        vec3 base=shelf(uv,col.rgb,rough);
        rgb=surfaceLight(p,N,v,vec4(base,1.),rough,0.,shelter);
    }else if(kind<25.5){            // PLASMA
        float t=weather.x*.5;
        vec2 q=vec2(atan(p.x-floor(p.x),p.z)*1.5,p.y*.7);
        float f=texture2D(wear,q*.11+vec2(.03*t,-.09*t)).r;
        f*=texture2D(wear,q*.27+vec2(-.05*t,.16*t)).b*2.;
        float face=clamp(dot(N,v),0.,1.);
        rgb=linearColor(mix(col.rgb,vec3(1.,.35,.75),smoothstep(.45,.8,f)))
            *(.25+3.2*f*f)*(.35+face)*mix(.06,1.,power.x);
    }else if(kind<26.5){            // GLASS
        if(dot(N,v)<0.)N=-N;
        float fres=.04+.96*pow(1.-clamp(dot(N,v),0.,1.),5.);
        vec3 r=reflect(-v,N);
        // The night city, or the room, as a soft mirror image.
        vec3 city=mix(vec3(.008,.011,.020),vec3(.045,.036,.060),smoothstep(-.2,.5,r.y));
        float bands=line(fract(r.y*7.+r.x)-.5,.05)*step(.5,hash(floor(vec2(r.x*9.,r.y*7.))));
        city+=(vec3(.05,.45,.6)*max(r.x,0.)+vec3(.6,.06,.2)*max(-r.x,0.))*bands*.4;
        city+=stormLight()*stormFrom(r)*.25;
        vec3 image=mix(city,room.rgb*.7,shelter);
        // Rain and dust keep panes readable as obstacles.
        float dirt=smoothstep(.55,.8,grunge.r)*.04;
        rgb=image*fres*2.+lampLight(p,N,v,vec3(0.),vec3(.04),.2)*.5+dirt*(room.rgb+.05);
        alpha=clamp(.05+fres*.9+dirt,0.,.92);
    }else if(kind<27.5){            // WATER
        float t=weather.x;
        vec2 w1=texture2D(wear,p.xz*.13+t*vec2(.011,.007)).ga-.5;
        vec2 w2=texture2D(wear,p.xz*.31-t*vec2(.013,.019)).ar-.5;
        N=normalize(vec3((w1.x+w2.x)*.13,1.,(w1.y+w2.y)*.13));
        float fres=.03+.97*pow(1.-clamp(dot(N,v),0.,1.),5.);
        rgb=surfaceLight(p,N,v,vec4(.012,.022,.024,1.),.12,0.,shelter)+room.rgb*fres*1.2;
        // An electrified pool crackles.
        float arc=line(fract(w1.x*6.+w2.y*5.+t*2.)-.5,.02)*col.r;
        rgb+=vec3(.5,.8,1.)*arc*5.;
        alpha=.80;
        rgb*=alpha;
    }else if(kind>28.5){            // BEAM
        // Dust drifting through the light of a lamp. `tag.y` runs from the lamp
        // (0) to the floor (1). Where the cone is seen edge-on it is thin.
        float h=tag.y;
        float thick=abs(dot(normalize(n),v));
        float dust=.55+.9*texture2D(wear,vec2(p.x+p.z,p.y)*.17+weather.x*vec2(.006,-.004)).r;
        float glow=thick*thick*(1.-h)*(1.-h)*smoothstep(0.,.05,h)*dust;
        // Fade right in front of the eye instead of cutting off.
        glow*=smoothstep(.2,1.6,dist);
        gl_FragColor=vec4(outputLight(linearColor(col.rgb)*glow*col.a),0.);
        return;
    }else if(shelter>3.5){          // steam: a FLARE of the fourth kind
        // The normal holds the place on the puff, -1 to 1, and a number that makes
        // it different from all others.
        float seed=n.z*6.283;
        vec2 q=mat2(cos(seed),sin(seed),-sin(seed),cos(seed))*n.xy;
        float a=texture2D(wear,q*.13+n.z*7.3+vec2(0.,-.02*weather.x),2.).g;
        float b=texture2D(wear,q*.37-n.z*3.7+vec2(.03*weather.x,0.),1.).r;
        float body=clamp(1.-length(n.xy),0.,1.);
        alpha=col.a*smoothstep(0.,.55,body)*smoothstep(.34,.98,.62*a+.42*b+.42*body);
        // Thin right in front of the eye.
        alpha*=smoothstep(.15,1.3,dist);
        rgb=linearColor(col.rgb)*(.85+.3*n.y)*alpha;
    }else{                          // FLARE
        rgb=linearColor(col.rgb)*2.4;
        alpha=col.a;
        if(shelter>2.5){
            // A soft round glow.
            float r=length(n.xy);
            alpha*=pow(max(0.,1.-r),2.5);
        }else if(shelter>1.5){
            // Flames: the normal carries the position on the sprite, -1 to 1.
            // Round and soft, with a ragged edge that licks upwards.
            float r=length(n.xy*vec2(1.,.8)-vec2(0.,-.15));
            r+=.5*(texture2D(wear,p.xy*.9+vec2(p.z*.7,-weather.x*1.1)).r-.5);
            alpha*=smoothstep(1.,.15,r);
        }
        rgb*=alpha;
    }
    // Haze: the city glow outside, a trace of dust inside.
    shelter=min(shelter,1.);
    float haze=mix(hazeAt(dist),1.-exp(-dist*.0025),shelter);
    vec3 mist=mix(nightAir(-v),nearby*.35,shelter);
    if(kind>25.5)mist*=alpha;
    rgb=mix(rgb,mist,haze);
    // Without the passes at the end, light becomes a display colour right here. That
    // has to happen before it is thinned out, or thin smoke turns white.
    if(kind>25.5&&quality.x<=0.)gl_FragColor=vec4(outputLight(rgb/max(alpha,.002))*alpha,alpha);
    else gl_FragColor=vec4(outputLight(rgb),alpha);
}
