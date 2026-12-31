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
uniform vec3 eye,weather;           // weather.x is the clock, y: 1 if nothing may flicker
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

// SHARED_SURFACES
// SHARED_LAID
// SHARED_WATER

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
    if(weather.y>.5)return .60+.32*sin(t*.8+k*4.);      // nothing flickers fast (lamps.rs)
    float wave=sin(t*2.3+k*9.)+sin(t*5.9+k*4.)+sin(t*37.+k)*.8;
    return clamp((wave+1.5)*1.6,.08,1.);
}
// SHARED_LAMPGLASS
// How run-down a storey is: worst below ground, best at the top. Also gives the
// height above its floor.
float neglect(out float up,out float storey){
    storey=p.y<-.2?-1.:floor((p.y+.02)/5.);
    up=p.y-storey*5.;
    if(storey<0.){up=p.y+6.;return 1.15;}
    if(p.x>43.)return 1.05;         // Lethe House: nobody is paid to clean it
    if(p.z>-21.){                   // the houses around the start are not as high
        storey=floor((p.y+.02)/4.);
        up=p.y-storey*4.;
        return 1.;
    }
    if(storey<.5){up=p.y-.3;return .85;}
    return storey<1.5?.8:storey<2.5?.7:storey<3.5?.95:storey<4.5?.5:.4;
}
// SHARED_PRINTS

// The film on floors: how rough it may be until nothing is left of it, and where it is whole.
// Then the share it mirrors at the flattest angle, and how soon that begins.
#define FILM_DULL .78
#define FILM_CLEAR .45
#define FILM_DAMP .16           // below ground everything is a little wet
#define FILM_MOST .75
#define FILM_FLAT 2.4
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
    if(kind>29.5&&kind<38.5){pictured(kind,v,N,dist,shelter,soil,grunge);return;}    // prints.glsl
    vec3 rgb;
    float alpha=1.;                  // see-through kinds return premultiplied colour

    if(kind<11.5){
        int i=int(kind+.5);
        bool rich=quality.x>0.;     // low quality does without the finer points
        // A quarter or more above a whole number: a floor of boards or slabs (laid.glsl), each piece
        // cut from another part of the photograph. Below it: does without mirror images. A
        // sixteenth above: a table top that somebody wipes (rooms/joinery.rs).
        float laid=fract(kind+.5)-.5,wiped=laid>.04&&laid<.1?.8:0.;
        // Glazed china, lacquer, polished silver and fine cloth have neither the grain of the
        // photograph nor pores, and nobody puts them on a table dirty.
        float sleek=i==9?1.-smoothstep(.27,.30,col.a):i==1&&col.a>2.5&&laid<.1?1.-smoothstep(3.27,3.30,col.a)+smoothstep(4.30,4.32,col.a)*step(col.a,5.5):0.;
        // Plastic and cloth use the photographs of plaster and carpet as well, but nobody
        // drilled holes into them or painted a line across. They are marked by adding 3 to
        // the gloss (outfit.rs). Paper is marked by 6 and a number that says what is on it.
        // Tiles are made in several sizes. The tens say which one it is (METRO in fittings.rs).
        float make=i==5||i==6?floor(col.a*.1+.01):0.,shine=col.a-10.*make;
        // Nobody polishes plaster. Whatever asks for that is the top of a table or a housing.
        bool board=i==1&&shine<.85;
        if(board)shine+=3.;
        bool wall=shine<2.5,sheet=shine>5.5;
        float gloss=wall?shine:sheet?.9:shine-3.;
        bool floor_=N.y>.7,roof_=N.y<-.7,indoors=shelter>.5;
        float up,storey;
        float tired=mix(neglect(up,storey),1.1,step(shelter,.5));
        // Down there a floor that shines more than any dry one is a puddle, see water.glsl.
        float pond=0.,sheet_=-1.;
        if(floor_&&wall&&indoors&&storey<0.&&(i==0||i==5)&&gloss<.51){sheet_=max(0.,1.-2.*gloss);gloss=1.;}
        bool start=p.x<43.&&p.z>-21.&&storey>-.5;
        bool home=p.x>43.||start&&storey>.5;    // where people live
        float edge=min(min(rim.x,rim.y),min(rim.z,rim.w));
        // On something round T and B turn with the surface. A place counted along them would race
        // around it by as many metres as the thing is away from the middle of the world, and a pot
        // would look like a row of planks. So look at it straight from the nearest of six sides.
        // A pane faces one side everywhere. A pipe does so along a single line.
        vec3 turns=fwidth(n);
        bool round_=edge>40.&&(max(a.x,max(a.y,a.z))<.9995||turns.x+turns.y+turns.z>1e-5);
        vec3 U=T,W=B;
        if(round_){
            // Where one side meets the next, the dirt changes. That line may not be straight.
            float line_=dot(p,vec3(5.3,7.7,4.1)),near=a.z*(1.+.26*sin(line_+2.*sin(line_*2.7)));
            U=flatFace?vec3(1.,0.,0.):a.x>near?vec3(0.,0.,-sign(N.x)):vec3(sign(N.z),0.,0.);
            W=flatFace?vec3(0.,0.,-sign(N.y)):vec3(0.,1.,0.);
        }
        vec3 px_=dFdx(p),py_=dFdy(p);
        vec2 q=vec2(dot(p,U),dot(p,W)),w=q;
        // On a door the place is counted from its own edges, or its scratches would stay behind
        // when it opens (piece() in hall.rs).
        bool moves=spot.x<=0.&&edge<40.;
        float foot=abs(N.x)>.6?rim.x:rim.z;
        if(moves&&!flatFace){
            q=w=vec2(abs(N.x)>.6?(N.x>0.?rim.w:rim.z):(N.z>0.?rim.x:rim.y),foot)+vec2(19.,7.)*spot.y;
            measure(dFdx(q),dFdy(q));
        }else measure(vec2(dot(px_,U),dot(px_,W)),vec2(dot(py_,U),dot(py_,W)));
        // Every wall takes its dirt from another part of the pattern.
        float number=0.;
        if(moves&&!flatFace){
            // Hands reach for its edges, at the height of a hand.
            float side=abs(N.x)>.6?min(rim.z,rim.w):min(rim.x,rim.y),high=foot-1.18;
            trace=exp(-side*side*9.-high*high*7.);
        }
        if(!flatFace&&!round_&&spot.x>0.&&(wall||edge<40.)){
            number=floor(dot(p,N)*1.7+.3711);
            // Rounded, because a hash turns the last bit of a number into another result.
            w.x+=9.*hash(vec2(number,floor(N.x*3.+N.z+.5)));
        }
        close_=rich?smoothstep(2.8,.8,dist):0.;
        // Part of the building, not of a table.
        float tall=abs(N.x)>.6?rim.x+rim.y:rim.z+rim.w,top=abs(N.x)>.6?rim.y:rim.w;
        bool big=wall&&spot.x>0.&&!round_&&min(rim.x+rim.y,rim.z+rim.w)>1.2;
        bool room_=big&&indoors&&!home;
        bool earth=i==3&&wall&&col.a>2.;        // in a planter, see EARTH in fittings.rs
        // What lies at the height of a table and is no wider than one.
        bool table=floor_&&!earth&&up>.35&&up<1.3&&min(rim.x+rim.y,rim.z+rim.w)<2.2;
        // Stains are large, and on a pot one would see them jump from one of its sides to the next.
        // So they are thrown at round things from a single direction.
        calm=round_&&!flatFace?vec2(dot(p.xz,vec2(.8,.6)),p.y):w;
        Soil s;
        s.m=stains(0.,calm,vec2(.966,.259),1.9);
        s.wide=stains(0.,calm,vec2(-.309,.951),6.3);
        // The other two only where somebody asks for them: a mask costs as much as a photograph.
        s.dirt=s.flake=vec4(.5);
        if(!floor_&&!roof_||i==2||i==4||i==9||i==11||min(min(rim.x,rim.y),min(rim.z,rim.w))<.10)
            s.dirt=stains(1.,calm,vec2(1.,0.),i==9&&!big?.65:1.4);      // small things get small knocks
        if(i==1||i==9||i==11||sheet||table)s.flake=stains(2.,calm,vec2(1.,0.),2.1);
        Mat o=Mat(col.rgb,.8*gloss,0.,vec2(0.),0.,0.);
        bool lengthwise=flatFace&&rim.x+rim.y>rim.z+rim.w;      // longer from north to south
        vec3 eyeWay=vec3(dot(v,T),dot(v,B),dot(v,N));
        float dark=0.,pattern=0.;
        if(sheet)printed(vec2(rim.x,rim.w),vec2(rim.x+rim.y,rim.z+rim.w),floor((col.a-6.)*2048.+.5)/2048.,floor_,s,o);
        else if(laid>.1)pattern=1.;
        else if(i==0){
            o.rough=.74*gloss;
            if(floor_)screedFloor(q,trace,indoors?tired:.3,indoors&&!home&&storey>3.5&&big?1.:0.,indoors&&storey<0.?1.:0.,s,o);
            else{
                formwork(w,big,s,o);
                if(big&&indoors&&storey<0.)cornerGuard(N,w,up,true,s,o);
            }
        }else if(i==1&&!wall&&gloss<.92)moulded(w,tired,s,o);
        else if(i==1){
            o.rough=.92*gloss;
            if(roof_&&big){
                if(room_&&storey>.5&&storey<2.5)hungCeiling(q,vec3(-eyeWay.xy,eyeWay.z),tired,s,o,dark);
                else if(room_&&(storey<.5||storey==3.)&&storey>-.5)trayCeiling(q,s,o);
                else plasterCeiling(q,tired,s,o);
            }else if(room_&&storey==1.&&!flatFace&&up+top<1.9)partition(w,up,number,tired,s,o);
            else{
                plasterWall(w,tired,big,s,o);
                if(!flatFace&&wall&&indoors&&tall>1.){
                    dado(w,up,number,storey,home||start&&p.x>6.,tired,s,o);
                    if(storey==2.&&!home)cornerGuard(N,w,up,false,s,o);
                }
            }
        }else if(i==9){
            if(floor_&&room_&&storey==3.)raisedFloor(q,trace,s,o);
            else if(wall&&gloss>2.)zincSheet(w,border(N),eyeWay.xy,tired,roof_,s,o);
            else{
                // Stainless steel (carpenter.rs) is always brushed, however dull it is. And nobody
                // paints a round thing in the grey it has anyway: pots, taps, rails.
                float pale=min(col.r,min(col.g,col.b));
                bool bare=!wall||edge>40.&&pale>.34&&max(col.r,max(col.g,col.b))-pale<.06;
                metalSheet(w,bare?min(gloss,.68):gloss,tired,!indoors,big&&!floor_,lengthwise,flatFace?0.:trace,s,o);
                if(floor_&&!table&&up<.30)trodden(s,o);
            }
        }else if(earth)potSoil(q,s,o);
        else if(i==3&&floor_&&big&&indoors)carpetTiles(q,eyeWay.xy,trace,s,o);
        else if(i==3&&!(floor_&&(big||up<.25)))cloth(w,abs(eyeWay.z),s,o);
        else if(i==4&&floor_&&room_)parquetFloor(q,trace,s,o);
        else if(i==4&&floor_&&big&&indoors)boards(q,lengthwise,trace,tired,s,o);
        else if(i==5&&floor_&&make>.5)terrazzo(q,trace,tired,s,o);
        else if(i==5&&floor_&&big){
            if(room_&&storey==2.)vinylTiles(q,trace,s,o);
            else glazedTiles(q,trace,home,s,o);
        }
        else if(i==6&&!flatFace)wallTiles(make,w,up,number,tired,big,s,o);
        else if(i==11)ribbedSheet(w,eyeWay,T,normalize(n),number,dist,gloss,tired,!indoors,big,rich&&quality.z==0.,s,o);
        else if(i==7)brickWall(w,eyeWay,T,B,normalize(n),up,dist,tired,rich&&quality.z==0.,s,o);
        else pattern=1.;
        if(pattern>0.){
            // Bricks, small tiles, ribs, treads, marble, veneer and leather: the older
            // photographs. Most of them have joints that lie below the surface.
            vec4 look=looks[i];
            // Cloth on chairs and cloth walls is woven finer than a carpet.
            if(i==3&&!wall)look.x*=.4;
            vec2 st=vec2(q.x,-q.y)/look.x;
            if(laid>.1){findPiece(uv,laid<.3);st+=piece.xy*vec2(7.3,3.1);}
            vec2 dx=vec2(qx.x,-qx.y)/look.x,dy=vec2(qy.x,-qy.y)/look.x;
            float depth=deep[i]*smoothstep(13.,7.,dist);
            // Slabs of marble each get their own piece.
            float turn_=1.;
            vec3 slab=vec3(0.);
            if(i==2&&laid<.04){
                vec2 id=floor(uv/1.5)+floor(p.y*.2+.1)*vec2(17.,5.);
                slab=vec3(hash(id),hash(id+41.3),hash(id*1.9+7.7));
                turn_=slab.z>.5?1.:-1.;
                st=st*turn_+slab.xy;
                dx*=turn_;dy*=turn_;
            }
            if(rich&&quality.z==0.&&depth>.0004){
                vec3 l=vec3(eyeWay.xy,max(eyeWay.z,.16));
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
            vec4 paint=texture2DArrayGrad(paints,vec3(st,kind),dx,dy);
            vec4 finish=texture2DArrayGrad(finishes,vec3(st,kind),dx,dy);
            if(turn_<0.)finish.rg=1.-finish.rg;
            // The photograph supplies the variation, the tint the average colour.
            o.base*=mix(vec3(dot(paint.rgb,GRAY)),paint.rgb,look.y)*look.z*mix(.45,1.,paint.a);
            o.base*=.93+.14*s.wide.r;
            o.rough=finish.b*gloss*(.88+.24*s.m.a);
            o.metal=finish.a;
            o.slope=(finish.rg*2.-1.)*look.w;
            if(i==2&&laid<.04){
                // Slabs are never laid quite level: the mirror image breaks at the joints.
                o.slope+=(slab.xy-.5)*.012;
                o.base*=.90+.20*slab.y;
                // Polished once. Where people walk it is dull, and full of fine scratches.
                float dull=floor_?smoothstep(.25,.9,trace+.5*(s.m.r-.5)):.3;
                o.rough=o.rough*(.75+.45*slab.x)+.20*dull+.14*(s.m.r-.5)+.10*smoothstep(.4,.9,s.dirt.a);
                vec2 g=(.5-abs(fract(uv/1.5)-.5))*1.5;
                o.gap=max(o.gap,.75*seams(g,.0016));
                if(floor_)o.slope*=.25+.75*smoothstep(.24,.50,o.rough);
            }
            // These photographs run out of detail early. What is missing right in front of the
            // eye comes from one of the sharp ones: sand in bricks, scratches in polish.
            if(i==7)closer(SCREED,q,1.5,o);
            else if(i==8)closer(ENAMEL,q,.8,o);
            else if(i==4)closer(PARQUET,q,.5,o);
            else closer(PLAIN,q,i==2||i==10?.25:.6,o);
            // Moss grows between the slabs outside.
            if(laid>.1)settle(o.base,o.rough,(abs(dx)+abs(dy))*look.x,i==0?mix(vec3(.040,.046,.022),vec3(.034,.030,.024),grunge.g):o.base*.18,laid<.3);
        }
        if(sleek>0.){
            o.base=mix(o.base,col.rgb,.9*sleek);
            o.rough=mix(o.rough,gloss,sleek);
            o.slope*=1.-.9*sleek;
        }
        Mat clean=o;
        // Now everything the cleaners never get to.
        float nook=1.-smoothstep(.35,.95,corner);
        if(table){if(wall||board)tableTop(q,edge,tired,s,o);}
        else if(floor_){
            floorDirt(q,trace,nook,tired*(big?1.:.6)*(wall?1.:.3),i==3?1.:0.,s,o);
            if(sheet_>=0.)pond=flooded(sheet_,q,s,o);
        }
        else if(!flatFace&&wall&&spot.x>0.){
            float above=indoors?(p.y<-.2?-.1-p.y:4.7-up):top;
            if(big)wallDirt(w,up,above,number,tired,trace,s,o);
            else o.base=mix(o.base,o.base*vec3(.45,.40,.33),clamp(tired*(.55*nook*(.4+s.m.r)+.10*s.m.a),0.,.8));
        }else if(moves&&wall&&!flatFace){
            // What is wiped off a door is wiped down. Shoes hold it open.
            float low=exp(-foot/.20),d=.16*tired*s.m.a+.55*low*(.25+.75*s.m.r)+.34*trace*(.35+.65*s.m.a);
            o.base=mix(o.base,o.base*vec3(.42,.37,.30)+GRIME*.16,clamp(d,0.,.8));
            o.rough=mix(o.rough,min(o.rough,.42),.5*trace*s.m.a);
        }else if(!wall&&!sheet&&i!=9&&spot.x>0.){
            // Plastic turns yellow, and every hand leaves something on it. Cloth hides most of
            // that. Any more, and a blind or a partition would look like a mouldy wall.
            o.base=mix(o.base,o.base*vec3(.72,.63,.50),(i==3?.16:.30)*smoothstep(.35,1.,s.m.a*.6+s.m.r*.4));
        }else if(roof_&&spot.x>0.){
            // Years of warm dust above every lamp.
            float soot=0.;
            for(int k=0;k<4;k++){
                if(lampAt[k].w<=0.)break;
                vec3 to=p-lampAt[k].xyz;
                if(to.y<0.||to.y>1.8)continue;
                soot=max(soot,smoothstep(1.5,.1,length(to.xz)+.5*(s.m.r-.5)+.5*(s.wide.a-.5))*(1.-to.y/1.8));
            }
            o.base*=1.-.50*soot;
            o.base=mix(o.base,o.base*vec3(.45,.40,.34),clamp(.7*nook*tired*(.3+s.m.a),0.,.8));
        }
        wiped=max(wiped,sleek);
        if(wiped>0.){
            o.base=mix(o.base,clean.base,wiped);
            o.rough=mix(o.rough,clean.rough,wiped);
            o.metal=mix(o.metal,clean.metal,wiped);
        }
        vec3 bend=leans;
        if(wall&&(spot.x>0.||moves))worn(N,i,tired,s,bend,o);
        // Deep in a joint it is dark, dull and dirty.
        o.gap=clamp(o.gap,0.,1.);
        vec3 base=o.base*.96*(1.-.86*o.gap);
        float rough=clamp(mix(o.rough,.95,o.gap),.09,.98),metal=clamp(o.metal*(1.-o.gap),0.,1.);
        vec2 slope=o.slope*(1.-o.gap)+(rich&&(spot.x>0.||moves)?steep(o.lift)*(1.-fuzzy):vec2(0.));
        corner*=(1.-.6*o.gap)*(1.-dark);
        if(dark>0.)for(int k=0;k<LAMPS;k++)seen[k]*=1.-dark;
        float wetness=pond;
        bend*=1.-pond;
        if(shelter<.5){
            // Rain: standing water on flat things, streaks on walls.
            // Undersides only drip.
            // A puddle ends at a clear, smooth line: that is where the ground rises above the
            // water. Around it the ground is damp, dark and half glossy.
            float pool=0.,wet=N.y<-.7?.12:.35+.4*grunge.b;
            if(N.y>.7){
                // Few and large: it runs to where the roof has sagged.
                vec4 far=smeared(0.,uv,vec2(.81,.59),19.,.45),near=smeared(0.,uv,vec2(-.42,.91),4.7,.05);
                float level_=far.a*.72+.28*far.r+.16*(near.r-.5)+.022*(s.m.r-.5);
                pool=smoothstep(.582,.590,level_);
                wet=max(.56+.30*smoothstep(.40,.58,level_),pool);
            }
            wetness=flatFace?wet:0.;
            // Low quality has no mirror images, so there a pool is simply darker.
            base*=1.-(.42+(rich?0.:.30)*pool)*wet;
            rough=mix(rough,flatFace?.10:.3,wet*.8);
            slope*=1.-.7*wet;
            if(pool>0.){
                slope*=1.-.9*pool;
                bend*=1.-pool;
                if(dist<11.)slope+=drops(uv,.34)*.13*pool*smoothstep(11.,5.,dist);
            }
        }
        // Far away one pixel covers many bumps. Their highlights would sparkle, so
        // the bumps turn into roughness.
        float many=smoothstep(.02,.16,pixel);
        slope*=1.-.75*many;
        rough=mix(rough,max(rough,.55),many*(1.-wetness*.6));
        N=normalize(T*slope.x+B*slope.y+N*sqrt(max(.05,1.-dot(slope,slope)))+bend);
        // The same for bumps the eye can no longer tell apart: how much the
        // direction changes from one pixel to the next widens the highlight.
        vec3 nx=dFdx(N),ny=dFdy(N);
        rough=sqrt(sqrt(min(1.,rough*rough*rough*rough+min(.18,.30*(dot(nx,nx)+dot(ny,ny))))));
        // The grooves of a brush stretch a highlight across them. They are too fine to draw, so the
        // surface leans towards the strongest lamp instead. What is spread over more places is
        // weaker in each of them.
        vec3 lit=N;
        // The image of a lamp in a waxed floor is wide and dim. Only water shows it as it is.
        float dull=floor_&&metal<.5?max(rough,mix(.32,.10,wetness)):rough;
        if(brushed>0.){
            vec3 way=lengthwise?T:W;
            lit=normalize(N+way*clamp(dot(mirrored(N,v)-N,way),-.8,.8)*brushed*(1.-o.gap));
            dull=mix(dull,sqrt(dull*.74),brushed);
        }
        rgb=surfaceLight(p,lit,v,vec4(base,1.),dull,metal,shelter);
        if(doorBar.w!=0.)rgb+=(linearColor(base)+.05)*besideBar(N);
        // Polished floors mirror the lit ceiling at grazing angles.
        float graze=pow(1.-clamp(dot(N,v),0.,1.),5.);
        // Not so the narrow side of a board. Seen from the side it is thinner than a pixel, and
        // every highlight would turn it into a row of bright dashes.
        float slim=wall?smoothstep(.04,.20,min(rim.x+rim.y,rim.z+rim.w)):.25;
        rgb+=nearby*shelter*graze*(1.-rough)*.8*(1.-dark)*slim;
        // And whatever stands or shines in front of them. The steel of furniture is too small and
        // too scratched for that, and upright stone shows it only at a slant. Asking anyway took
        // a quarter of a millisecond at the gates of the lobby.
        bool lies=N.y>.5;
        // Floors under a roof were polished or are damp: a thin, smooth layer on top of what is
        // rough. From above one hardly sees it. The flatter one looks, the more of the room lies
        // in it upside down: lamps, windows, and people who seem to stand on their own feet.
        float film=lies&&floor_&&i!=3?shelter*smoothstep(FILM_DULL,FILM_CLEAR,rough-(p.y<-.2?FILM_DAMP:0.)):0.;
        if(echoEye.w>0.&&laid>-.1&&(rough<.62||film>0.)&&dist<30.&&(lies||(N.y>-.5&&((wall&&metal>.4)||i==2)))){
            float nv=clamp(dot(N,v),0.,1.);
            float f0=mix(.04,dot(linearColor(base),vec3(.33)),metal);
            float mirror=(f0+(1.-f0)*slim*pow(1.-nv,5.))*(1.-smoothstep(.30,.62,rough))*smoothstep(30.,22.,dist);
            mirror=max(mirror,film*(.02+FILM_MOST*pow(1.-nv,FILM_FLAT))*smoothstep(30.,22.,dist));
            if(mirror>(lies||i!=2?.03:.11)){
                vec3 r=reflect(-v,N);
                // Bumps can point the mirrored line into the surface itself.
                vec3 flat_=normalize(n);
                r=normalize(r+flat_*max(0.,.03-dot(r,flat_)));
                vec4 seen_=echoLight(p+flat_*.01,r,rough*mix(1.,.42,film),dist);
                // A puddle also shows what the last picture does not know.
                if(pond>0.)seen_=vec4(mix(roomAround(p+flat_*.02,r),seen_.rgb,seen_.w),max(seen_.w,pond));
                vec3 glint=mix(vec3(1.),linearColor(base)/max(.02,dot(linearColor(base),vec3(.33))),metal);
                // Outside, the light took the empty sky for what is mirrored here.
                vec3 had=mix(mix(vec3(.010,.012,.019),vec3(.085,.110,.165),smoothstep(-.25,.9,r.y))*corner,nearby*.5,shelter);
                rgb=max(rgb+(seen_.rgb*glint-had)*mirror*seen_.w,rgb*.35);
            }
        }
        rgb*=mix(smoothstep(-.05,.30,dot(normalize(n),v)),1.,slim);
    }else if(kind<19.5){            // WINDOW
        vec3 light=linearColor(col.rgb);
        rgb=roomBehind(v,N,T,light*1.1*power.x+vec3(.006,.008,.012));
        // Grime on the pane, and the street mirrored in it.
        float smear=smoothstep(.35,.75,grunge.r);
        rgb*=1.-.55*smear;
        rgb+=surfaceLight(p,N,v,vec4(vec3(.02+.03*smear),1.),.18+.5*smear,0.,shelter);
    }else if(kind<20.5){            // GLOW
        rgb=linearColor(col.rgb);
        // A last value above 10 belongs to a lamp, one above 2 marks a loose contact.
        // What does not burn shows the light of the room, as far as that has any left.
        if(col.a>9.5)rgb=rgb*burning(p,col.a-10.)+.3*(nearby*power.x+DIM);
        else rgb=strip(rgb,N)*mix(.012,1.9,power.x)*(col.a>1.5?stutter(col.a-2.):1.);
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
        // Where no wind gets to, the waves are wide and smooth.
        float still=step(.5,shelter);
        vec2 w1=texture2D(wear,p.xz*.13+t*vec2(.011,.007),3.4*still).ga-.5;
        vec2 w2=texture2D(wear,p.xz*.31-t*vec2(.013,.019),3.*still).ar-.5;
        vec2 ring=still>0.?ringsAt(p.xz,t):vec2(0.);
        N=normalize(vec3((w1.x+w2.x)*.13+ring.x,1.,(w1.y+w2.y)*.13+ring.y));
        float fres=.03+.97*pow(1.-clamp(dot(N,v),0.,1.),5.);
        // Below ground it mirrors a dark room, not a sky: water.glsl.
        rgb=surfaceLight(p,N,v,vec4(.012,.022,.024,1.-still),.12,0.,shelter)
            +(still>0.?mirroredBelow(p,N,v,dist):room.rgb*1.2)*fres;
        // An electrified pool crackles.
        if(col.r>.5){
            // The arcs on it are drawn by arclight.rs. The water itself only glows a
            // little around the place where the current goes in, and shimmers elsewhere.
            float strike=col.g>.5?0.:floor(t*20.);
            float some=texture2D(wear,p.xz*.11+fract(strike*vec2(.3173,.7131)),3.).r;
            float near_=glareAt.w>0.?exp(-1.3*length(p.xz-glareAt.xz)):0.;
            rgb+=vec3(.20,.22,1.)*col.b*(.010*some+.16*near_);
        }
        // The deeper, the less of its ground can be seen. hall.rs tells how deep it is.
        alpha=clamp(.74+.4*col.a,.80,.95);
        rgb*=alpha;
    }else if(kind>38.5){            // a drinking glass (rooms/stemware.rs)
        // One sees it by its edges, where the eye looks through more of it, and by the lamps in it.
        if(dot(N,v)<0.)N=-N;
        float edge=1.-clamp(dot(N,v),0.,1.);
        float fres=.04+.96*pow(edge,5.);
        float thick=mix(.6*edge*edge*edge,1.,col.a);
        // Without a lamp behind it an edge is rather dark than bright.
        rgb=dot(room.rgb,vec3(.4,.5,.1))*vec3(1.,.97,.92)*(.10*thick+.9*fres)+lampLight(p,N,v,vec3(.02*thick),vec3(.06+.20*col.a),.12);
        alpha=clamp(.02+.45*thick+.5*fres,0.,.9);
    }else if(kind>28.5){            // BEAM
        // Haze around a lamp in low quality (halos in hall.rs). The normal is the way from
        // the lamp in metres, and how long the tube looks from here.
        vec2 q=vec2(n.x-clamp(n.x,-abs(n.z),abs(n.z)),n.y);
        float r=length(q),e=max(0.,1.-r/2.6);
        float glow=e*e*e/(r+.12);
        // A shade keeps the light below.
        if(shelter>.5)glow*=smoothstep(-.3,.9,-q.y/(r+.06));
        gl_FragColor=vec4(outputLight(col.rgb*glow*smoothstep(.2,1.6,dist)),0.);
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
    }else if(shelter>3.1){          // a lamp that shines at the camera: a FLARE of the third kind
        // The normal holds the place on the patch, -1 to 1, and half its size in metres. The
        // glass itself is a small white disc. Around it lies what the lens scatters: weaker
        // with the square of the distance, and drawn out into faint rays by its blades.
        float r=length(n.xy),glass=smoothstep(.028,.006,r*n.z);
        float ray=pow(abs(cos(3.*atan(n.y,n.x)+.5)),36.);
        float glare=.0060/(r*r+.0011)*(1.-r)*max(0.,1.-r)*(1.+.9*ray*smoothstep(.02,.2,r));
        gl_FragColor=vec4(outputLight(col.rgb*(glass+col.a*glare)*smoothstep(.1,.6,dist)),0.);
        return;
    }else{                          // FLARE
        rgb=linearColor(col.rgb)*2.4;
        alpha=col.a;
        if(shelter<1.5)rgb=strip(rgb,N);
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
