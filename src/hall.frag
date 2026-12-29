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
varying vec4 rim;                   // metres to the edges of this face, 50 if there is none
uniform vec3 eye,weather;           // weather.x is the clock
uniform vec3 power;                 // x: 1 while this place has electricity
uniform sampler2D wear;             // tiling grunge
uniform sampler2DArray paints;      // colour, cavity
uniform sampler2DArray finishes;    // normal xy, roughness, metal
uniform vec4 looks[12];             // metres per repeat, colour kept, 1/brightness, relief
uniform sampler2DArray heights;     // 1 at the surface, 0 at the bottom of the joints
uniform float deep[12];             // how far down that is, in metres
// SHARED_ECHO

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

// --- wear -----------------------------------------------------------------
// Which photographs may be turned upside down without anybody noticing. Tiles,
// bricks, planks and ribs would no longer line up.
bool shapeless(int i){return i==0||i==1||i==3||i==10;}
// Rings where raindrops hit standing water: one drop per cell and beat.
vec2 drops(vec2 q,float size){
    vec2 sum=vec2(0.);
    for(int k=0;k<2;k++){
        vec2 at=q/size+float(k)*vec2(.37,.71);
        vec2 id=floor(at);
        float h=hash(id+float(k)*31.);
        float beat=weather.x*1.6+h*7.;
        float age_=fract(beat);
        vec2 to=fract(at)-.5-.3*(vec2(hash(id+floor(beat)),hash(id.yx-floor(beat)))-.5);
        float r=length(to);
        float wave=sin((r-age_*.42)*62.)*smoothstep(.09,.0,abs(r-age_*.42))*(1.-age_)*(1.-age_);
        sum+=to/max(r,.02)*wave;
    }
    return sum;
}
// Nothing has a perfectly sharp edge. Corners are a little round and catch the
// light, paint is knocked off there, and concrete and plaster crumble. `out_` is
// the direction the edge faces. Returns how close it is, and how far it is chipped.
void edges(vec3 N,inout vec3 bend,inout vec3 base,inout float rough,inout float metal,vec2 uv,int i,float fresh){
    // The two directions along the face, in the order fittings.rs builds it.
    vec3 a=abs(N),U=a.zxy,W=a.yzx;
    vec4 step_=fwidth(rim);         // how much of the face one pixel covers
    float d=rim.x,pixel=step_.x;vec3 out_=-U;
    if(rim.y<d){d=rim.y;pixel=step_.y;out_=U;}
    if(rim.z<d){d=rim.z;pixel=step_.z;out_=-W;}
    if(rim.w<d){d=rim.w;pixel=step_.w;out_=W;}
    if(d>.09)return;
    // Thin strips have thin edges.
    float thin=min(rim.x+rim.y,rim.z+rim.w);
    float wide=clamp(thin*.12,.0015,.010);
    // From afar the edge is narrower than a pixel. Then it gets weaker, not wider.
    // Narrower than two pixels it would break up into dashes.
    float round_=max(wide,pixel*2.);
    float seen_=wide/round_;
    float near=1.-smoothstep(0.,round_,d);
    bend+=out_*near*.9*seen_;
    if(thin<.05)return;
    vec4 rag=texture2D(wear,uv*2.3+N.zx*.31);
    vec4 tiny=texture2D(wear,uv*9.1+N.xy*.17);
    float bite=rag.g*.62+tiny.r*.38;
    if(i==8||i==9||i==11){
        // Paint rubbed down to the metal, brightest on the very edge.
        float bare=smoothstep(.40,.62,bite+.30*near-.20*smoothstep(.0,.030,d))*(1.-smoothstep(.006,.034,d))*fresh;
        base=mix(base,vec3(.40,.41,.42)*(.7+.6*tiny.g),bare*.62*mix(.45,1.,seen_));
        rough=mix(rough,.36,bare);
        metal=mix(metal,.9,bare);
    }else if(i==4){
        float bare=smoothstep(.44,.66,bite+.22*near)*(1.-smoothstep(.004,.026,d))*fresh;
        base=mix(base,base*1.55+vec3(.035,.025,.015),bare*.7);
        rough=mix(rough,.75,bare);
    }else if(i<2||i==7||i==5||i==2){
        // A crumbled edge shows the pale, dull core.
        float deep_=(i==0||i==1?.055:.022)*fresh;
        float chip=smoothstep(.0,.10,bite-.46-.36*smoothstep(0.,deep_,d))*step(d,deep_*1.2);
        float lip=chip*(1.-chip)*4.;
        base=mix(base,mix(vec3(.30,.29,.27),vec3(.44,.42,.39),tiny.g),chip*.55);
        base*=1.-.35*lip;
        bend+=out_*chip*.35;
        rough=mix(rough,.92,chip);
    }
}
// Rain washes dirt off ledges and leaves it on the wall below: narrow dark
// tongues that start at the top edge of a face and thin out further down.
float tongues(vec2 uv,vec3 N){
    float top=abs(N.x)>.6?rim.y:rim.w;
    if(top>1.9)return 0.;
    // Water does not run along a ruler: it wanders a little. The blurred copies of
    // the pattern keep the tongues as wide as a hand; sharp ones looked like wood.
    float way=uv.x+.05*(texture2D(wear,uv*vec2(.31,.23),2.).b-.5);
    vec4 run4=texture2D(wear,vec2(way*.29,uv.y*.021+.13),2.6);
    float run=run4.g*.72+run4.b*.28;
    float far=.25+2.6*max(0.,texture2D(wear,vec2(way*.29,.37),2.6).r-.25);
    return smoothstep(.44,.60,run)*(1.-smoothstep(0.,far,top));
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
        float run=texture2D(wear,vec2(uv.x*.31,uv.y*.035),1.5).r+.22*(texture2D(wear,vec2(uv.x*1.1,uv.y*.08),1.5).g-.5);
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
    // Slightly blurred copies of the pattern: paint comes off in flakes, not in dots.
    float chip=texture2D(wear,uv*1.35+.17,1.6).g*.62+texture2D(wear,uv*3.7,1.2).r*.13+damp*.45;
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
    // Two walls facing each other must not have the same stains: every wall takes its
    // dirt from another part of the pattern.
    vec2 soil=uv;
    if(spot.x>0.&&max(a.x,a.z)>.99)soil.x+=1.37*floor(dot(p,a)*1.7+.3711)+(N.x+N.z>0.?2.3:0.);
    vec4 grunge=texture2D(wear,soil*.23);
    vec3 rgb;
    float alpha=1.;                  // see-through kinds return premultiplied colour

    if(kind<11.5){
        int i=int(kind+.5);
        vec4 look=looks[i];
        vec2 st=vec2(dot(p,T),-dot(p,B))/look.x;
        vec2 dx=dFdx(st),dy=dFdy(st);
        float depth=deep[i]*smoothstep(13.,7.,dist);
        // Every photograph repeats after two metres. In irregular patches show it
        // upside down instead, from another place. Slabs of marble each get their own piece.
        float other=0.,turn_=1.;
        vec3 slab=vec3(0.);
        bool rich=quality.x>0.;     // low quality does without the finer points
        if(rich&&dist<26.&&shapeless(i)){
            other=texture2D(wear,uv*.17+vec2(.21,.67)).b*.6+texture2D(wear,uv.yx*.053).r*.4;
            other=smoothstep(.45,.53,other)*smoothstep(26.,20.,dist);
            if(i==0)depth*=1.-other;
        }else if(i==2){
            vec2 id=floor(uv/1.5)+floor(p.y*.2+.1)*vec2(17.,5.);
            slab=vec3(hash(id),hash(id+41.3),hash(id*1.9+7.7));
            turn_=slab.z>.5?1.:-1.;
            st=st*turn_+slab.xy;
            dx*=turn_;dy*=turn_;
        }
        if(quality.x>0.&&quality.z==0.&&depth>.0004){
            vec3 l=vec3(dot(v,T),dot(v,B),max(dot(v,N),.16));
            float lod=max(0.,log2(512.*max(length(dx),length(dy)))-.5);
            float at=sink(st,vec2(-l.x,l.y)/(l.z*look.x),depth,kind,lod);
            // Joints lie in the shadow of the lamp that matters most here.
            float best=0.;
            int lamp=0;
            for(int k=0;k<LAMPS;k++){
                if(lampAt[k].w<=0.)break;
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
        vec4 paint=vec4(0.),finish=vec4(0.);
        if(other<.996){
            paint=texture2DArrayGrad(paints,vec3(st,kind),dx,dy);
            finish=texture2DArrayGrad(finishes,vec3(st,kind),dx,dy);
        }
        if(other>.004){
            vec2 st2=vec2(.437,.291)-st;
            vec4 paint2=texture2DArrayGrad(paints,vec3(st2,kind),dx,dy);
            vec4 finish2=texture2DArrayGrad(finishes,vec3(st2,kind),dx,dy);
            finish2.rg=1.-finish2.rg;
            paint=mix(paint,paint2,other);
            finish=mix(finish,finish2,other);
        }
        if(turn_<0.)finish.rg=1.-finish.rg;
        // The photograph supplies the variation, the tint the average colour.
        float gray=dot(paint.rgb,vec3(.30,.59,.11));
        vec3 base=col.rgb*mix(vec3(gray),paint.rgb,look.y)*look.z;
        base*=mix(.45,1.,paint.a);
        // Broad stains and dirt hide the repetition of the photograph.
        base*=.86+.30*grunge.r;
        // Whole areas are a little warmer or colder, darker or paler than others.
        vec4 vast=texture2D(wear,uv*.019+vec2(.71,.23));
        base*=vec3(1.)+(vast.r-.5)*vec3(.34,.30,.24)+(vast.b-.5)*vec3(.10,.0,-.10);
        // Plastic and cloth use the plaster as well, but nobody painted a line across
        // them. They are marked by adding 3 to the gloss (outfit.rs).
        bool wall=col.a<2.5;
        float rough=clamp(finish.b*(wall?col.a:col.a-3.)*(.85+.3*grunge.a),.09,.97);
        float metal=finish.a;
        vec2 slope=(finish.rg*2.-1.)*look.w;
        // Slabs are never laid quite level: the mirror image breaks at the joints.
        if(i==2){slope+=(slab.xy-.5)*.012;base*=.90+.20*slab.y;rough=clamp(rough*(.8+.45*slab.x),.09,.97);}
        // Right in front of the eye the photograph runs out of detail. Add pores,
        // dust and hair-fine scratches.
        float close=rich?smoothstep(2.6,.7,dist):0.;
        if(close>0.){
            vec4 pore=texture2D(wear,uv*3.7+.19),grit=texture2D(wear,uv.yx*13.3);
            float soft=i==3||i==10?.5:1.;
            slope+=close*soft*((grit.rg-.5)*.20+(pore.gb-.5)*.12);
            base*=1.+close*soft*((grit.b-.5)*.34+(pore.r-.5)*.16);
            rough=clamp(rough+close*soft*((pore.a-.5)*.22+(grit.g-.5)*.12),.09,.97);
        }
        if(i==1&&wall){
            // Plaster doubles as office cladding: joints every 1.2 m, and a
            // square grid on ceilings.
            vec2 tile=flatFace?vec2(1.2,1.2):vec2(1.2,8.);
            vec2 g=(abs(fract(uv/tile)-.5)-.5)*tile;
            float joint=max(line(g.x,.004),flatFace?line(g.y,.004):0.);
            if(!flatFace&&shelter>.5)dado(base,rough,slope,soil,gray*look.z,grunge);
            base*=1.-.55*joint;
        }else if(i==2){
            // Polished slabs with hairline joints.
            vec2 g=(abs(fract(uv/1.5)-.5)-.5)*1.5;
            base*=1.-.5*max(line(g.x,.002),line(g.y,.002));
            rough*=.8+.6*grunge.g;
        }
        vec3 clean=base;
        age(base,rough,metal,soil,flatFace,grunge,step(shelter,.5));
        // Cloth on a line is washed now and then. Walls are not.
        if(!wall&&i==3)base=mix(base,clean,.7);
        vec3 bend=vec3(0.);
        if(wall&&spot.x>0.){
            float up_;
            float tired=mix(neglect(up_),1.1,step(shelter,.5));
            edges(N,bend,base,rough,metal,soil,i,tired);
            if(!flatFace&&rich){
                float run=tongues(soil,N)*tired*(shelter<.5?1.:.6);
                base*=1.-.60*clamp(run,0.,1.)*vec3(.92,1.,1.08);
                rough=mix(rough,.85,clamp(run,0.,1.)*.4);
            }else if(N.y<-.7){
                // Years of warm dust above every lamp.
                float soot=0.;
                for(int k=0;k<4;k++){
                    if(lampAt[k].w<=0.)break;
                    vec3 to=p-lampAt[k].xyz;
                    if(to.y<0.||to.y>1.8)continue;
                    soot=max(soot,smoothstep(1.5,.1,length(to.xz)+.8*(grunge.g-.5))*(1.-to.y/1.8));
                }
                base*=1.-.55*soot;
            }
        }
        float wetness=0.;
        if(shelter<.5){
            // Rain: standing water on flat things, streaks on walls.
            // Undersides only drip.
            // A puddle ends at a clear line. Around it the ground is merely damp.
            float level_=grunge.r+.10*(texture2D(wear,uv*.9).g-.5);
            float pool=N.y>.7?smoothstep(.535,.565,level_):0.;
            float wet=N.y<-.7?.12:flatFace?max(.55*smoothstep(.36,.54,level_),pool):.35+.4*grunge.b;
            wetness=flatFace?wet:0.;
            base*=1.-.3*wet;
            rough=mix(rough,flatFace?.12:.3,wet*.8);
            slope*=1.-.7*wet;
            if(pool>0.){
                slope*=1.-.9*pool;
                bend*=1.-pool;
                if(dist<11.)slope+=drops(uv,.34)*.13*pool*smoothstep(11.,5.,dist);
            }
        }
        // Far away one pixel covers many bumps. Their highlights would sparkle, so
        // the bumps turn into roughness.
        float many=smoothstep(.012,.09,max(length(dx),length(dy)));
        slope*=1.-.75*many;
        rough=mix(rough,max(rough,.55),many*(1.-wetness*.6));
        // What is polished, or still wet, is also smooth.
        if(N.y>.7&&metal<.5)slope*=.25+.75*smoothstep(.24,.50,rough);
        N=normalize(T*slope.x+B*slope.y+N*sqrt(max(.05,1.-dot(slope,slope)))+bend);
        // The same for bumps the eye can no longer tell apart: how much the
        // direction changes from one pixel to the next widens the highlight.
        vec3 nx=dFdx(N),ny=dFdy(N);
        rough=sqrt(sqrt(min(1.,rough*rough*rough*rough+min(.18,.30*(dot(nx,nx)+dot(ny,ny))))));
        rgb=surfaceLight(p,N,v,vec4(base,1.),rough,metal,shelter);
        // Polished floors mirror the lit ceiling at grazing angles.
        float graze=pow(1.-clamp(dot(N,v),0.,1.),5.);
        rgb+=nearby*shelter*graze*(1.-rough)*.8;
        // And whatever stands or shines in front of them.
        if(echoEye.w>0.&&rough<.62&&dist<30.&&(N.y>.5||(N.y>-.5&&(metal>.4||i==2)))){
            float nv=clamp(dot(N,v),0.,1.);
            float f0=mix(.04,dot(linearColor(base),vec3(.33)),metal);
            float mirror=(f0+(1.-f0)*pow(1.-nv,5.))*(1.-smoothstep(.30,.62,rough))*smoothstep(30.,22.,dist);
            if(mirror>.02){
                vec3 r=reflect(-v,N);
                // Bumps can point the mirrored line into the surface itself.
                vec3 flat_=normalize(n);
                r=normalize(r+flat_*max(0.,.03-dot(r,flat_)));
                vec4 seen_=echoLight(p+flat_*.01,r,rough,dist);
                vec3 glint=mix(vec3(1.),linearColor(base)/max(.02,dot(linearColor(base),vec3(.33))),metal);
                rgb=max(rgb+(seen_.rgb*glint-nearby*.5)*mirror*seen_.w,rgb*.5);
            }
        }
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
        vec3 image=mix(city,room.rgb*.45,shelter);
        // From inside, a pane at night mirrors the lamps and people of the room. Without
        // that picture (or outside of it) an even veil of light has to do.
        if(echoEye.w>0.&&shelter>.5&&fres>.05&&dist<30.){
            vec4 seen_=echoLight(p+N*.02,r,.10,dist);
            image=mix(image,seen_.rgb*.5,seen_.w*smoothstep(.05,.08,fres)*smoothstep(30.,22.,dist));
        }
        // Rain and dust keep panes readable as obstacles.
        float dirt=smoothstep(.55,.8,grunge.r)*.04;
        // Smears of a cloth in wide arcs, a grey border the cloth never reaches,
        // and drops that hang on the outside or run down.
        float wipe=texture2D(wear,vec2(length(uv-floor(uv/2.6)*2.6-vec2(1.3,-.6))*1.9,uv.x*.09)).g;
        dirt+=.030*smoothstep(.50,.72,wipe)*smoothstep(.30,.62,texture2D(wear,uv*.37).b);
        dirt+=.05*smoothstep(.16,.0,min(min(rim.x,rim.y),min(rim.z,rim.w))+.10*(grunge.g-.5));
        if(shelter<.5&&!flatFace&&dist<14.){
            vec2 q=uv/vec2(.052,.075);
            vec2 id=floor(q),f=fract(q)-.5;
            float h=hash(id);
            f-=.5*(vec2(hash(id+9.1),hash(id+3.7))-.5);
            float r=length(f*vec2(1.,.8))/(.05+.22*pow(hash(id+17.3),3.));
            float drop_=step(.70+.2*grunge.b,h)*smoothstep(1.,.75,r)*smoothstep(14.,6.,dist);
            N=normalize(N+(T*f.x+vec3(0.,1.,0.)*f.y)*3.*drop_);
            image*=1.+.9*drop_*smoothstep(-.1,.25,f.y);
            fres=mix(fres,max(fres,.15),drop_);
        }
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
        if(col.r>.5){
            // The arcs on it are drawn by arclight.rs. The water itself only glows a
            // little around the place where the current goes in, and shimmers elsewhere.
            float strike=col.g>.5?0.:floor(t*20.);
            float some=texture2D(wear,p.xz*.11+fract(strike*vec2(.3173,.7131)),3.).r;
            float near_=glareAt.w>0.?exp(-1.3*length(p.xz-glareAt.xz)):0.;
            rgb+=vec3(.20,.22,1.)*col.b*(.010*some+.16*near_);
        }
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
        // Up close the grain of the picture would show as dark crumbs, so that it is
        // taken from a smaller copy the nearer the puff is.
        float near=-log2(max(length(fwidth(q))*1024.,1.e-3));
        float a=texture2D(wear,q*.13+n.z*7.3+vec2(0.,-.02*weather.x),clamp(near+6.9,2.,9.)).g;
        float b=texture2D(wear,q*.37-n.z*3.7+vec2(.03*weather.x,0.),clamp(near+5.6,1.,8.)).r;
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
            // Nor does it end in a straight line where nothing hides its root.
            alpha*=smoothstep(-1.,-.5,n.y);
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
