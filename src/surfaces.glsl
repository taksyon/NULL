// What floors, walls, ceilings and metal are made of, how they were put together, and what
// happened to them since. hall.frag asks here for the colour, gloss and slope of a pixel.
//
// Three things come together. Sharp photographs supply the grain (skins.rs). Joints, screws,
// repairs and broken tiles are worked out from the position: that keeps them sharp, and no
// two are alike. And photographed masks say where dirt lies first, while the place says how
// much of it there is: `way` is where people walk or what they touch (traces.rs).
//
// All lengths are metres. `q` is the place on the face, across and up. `w` is the same, moved
// by another distance on every wall, so that two walls never carry the same stain.
uniform sampler2DArray skins;       // colour compared with the average, gloss
uniform sampler2DArray bumps;       // their slope
uniform sampler2DArray soils;       // twelve masks in three layers, see below
uniform vec2 coats[9];              // metres per repeat, how much of the contrast is real
const int SCREED=0,PLAIN=1,FORMWORK=2,ENAMEL=3,PILE=4,LINO=5,STEEL=6,PARQUET=7,BRICKS=8;
const vec3 GRAY=vec3(.30,.59,.11);

struct Cut{vec3 tone;float gloss;vec2 slope;};      // a piece of a photograph
// `gap` is 1 deep in a joint. `lift` is how far the surface stands out here, in metres: the
// thickness of a coat of paint is enough to catch the light at its edge.
struct Mat{vec3 base;float rough,metal;vec2 slope;float gap,lift;};
struct Soil{
    vec4 m;         // trodden dirt, spatter, blotches, clouds: hand-sized
    vec4 wide;      // the same four, as big as a table
    vec4 dirt;      // runs of water, chips, greasy hands, scratches
    vec4 flake;     // flaking paint, hair-thin lines, wiped arcs, crumbs
};

vec2 qx,qy;         // how far the place moves from one pixel to the next
vec2 calm;          // where to look up large stains, see hall.frag
vec2 px;            // the size of a pixel, across and up
float pixel=0.;     // the larger of the two
float fuzzy=0.;     // 1 when a pixel is so wide that stains blur into an even tone
float close_=0.;    // 1 right in front of the eye
float brushed=0.;   // how far the grooves of a brush stretch a highlight
void measure(vec2 across,vec2 down){
    qx=across;qy=down;
    px=max(abs(qx)+abs(qy),vec2(1e-5));
    pixel=max(px.x,px.y);
    fuzzy=smoothstep(.012,.08,pixel);
}

// The slope of something that stands out by `lift`, from how it changes between pixels.
vec2 steep(float lift){
    float a=dFdx(lift),b=dFdy(lift),d=qx.x*qy.y-qx.y*qy.x;
    if(abs(d)<1e-12)return vec2(0.);
    return clamp(-vec2(a*qy.y-b*qx.y,b*qx.x-a*qy.x)/d,-.7,.7);
}

// How far a place lies outside of a broken corner that is `bite` long. Glazed clay breaks
// along a line that is almost straight and leans one way or the other. `e` is how far the two
// edges are, `rag` how ragged the break is here: a mask minus its middle.
float broken(vec2 e,float bite,float seed,float rag){
    float a=.62+.76*fract(seed*7.7);
    return mix(dot(e,vec2(a,2.-a))*.62,length(e),.30)-bite*(1.+.55*rag);
}

// The edge of something raised, for `lift`: 1 where `d` is above 0. Slopes are taken from pairs
// of pixels, and a step narrower than three falls between two pairs every now and then. That
// would turn the edge into a dashed line.
float rise(float d,float p){return smoothstep(-1.5*p,1.5*p,d);}

// A piece of a photograph, turned (cosine and sine), moved, and scaled by `zoom`.
Cut photo(int k,vec2 q,vec2 turn,vec2 move,float zoom){
    float size=coats[k].x*zoom;
    mat2 m=mat2(turn.x,turn.y,-turn.y,turn.x);
    vec2 at=m*q/size+move,dx=m*qx/size,dy=m*qy/size;
    vec3 st=vec3(at.x,-at.y,float(k));              // pictures are stored top down
    dx.y=-dx.y;dy.y=-dy.y;
    vec4 c=texture2DArrayGrad(skins,st,dx,dy);
    vec2 b=texture2DArrayGrad(bumps,st,dx,dy).rg*2.-1.;
    vec3 y=c.rgb*2.-1.;                             // see `spread` in tools/pack_surfaces.py
    return Cut(max(vec3(.04),1.+y/(1.03-abs(y))*coats[k].y),c.a-.5,b*m);
}
Cut blend(Cut a,Cut b,float t){return Cut(mix(a.tone,b.tone,t),mix(a.gloss,b.gloss,t),mix(a.slope,b.slope,t));}
// A photograph repeats after two or three metres. In irregular patches show another piece of
// it, turned around. Both are only needed where one patch meets the next.
Cut endless(int k,vec2 q,float patch_){
    float t=smoothstep(.47,.53,patch_);
    if(t<=0.)return photo(k,q,vec2(1.,0.),vec2(0.),1.);
    Cut b=photo(k,q,vec2(-1.,0.),vec2(.437,.291),1.);
    if(t>=1.)return b;
    return blend(photo(k,q,vec2(1.,0.),vec2(0.),1.),b,t);
}
// Right in front of the eye the photograph runs out of detail. The same photograph, much
// smaller, supplies the pores and scratches that are missing.
void closer(int k,vec2 q,float strength,inout Mat o){
    if(close_<=0.)return;
    Cut c=photo(k,q,vec2(.788,.616),vec2(.31,.77),.16);
    float s=close_*strength;
    o.slope+=c.slope*s;
    o.base*=mix(1.,clamp(dot(c.tone,GRAY),.6,1.3),.8*s);
    o.rough+=c.gloss*.25*s;
}
vec4 stains(float layer,vec2 q,vec2 turn,float size){
    mat2 m=mat2(turn.x,turn.y,-turn.y,turn.x)*(1./size);
    return texture2DArrayGrad(soils,vec3(m*q,layer),m*qx,m*qy);
}
// The same, drawn out: water runs down, rubber is rubbed along.
vec4 drawn(float layer,vec2 q,vec2 turn,vec2 size){
    mat2 m=mat2(turn.x,turn.y,-turn.y,turn.x);
    return texture2DArrayGrad(soils,vec3(m*q/size,layer),m*qx/size,m*qy/size);
}
// A mask without its grain: every sample is the average over `wide` metres. Water and damp
// have smooth outlines.
vec4 smeared(float layer,vec2 q,vec2 turn,float size,float wide){
    mat2 m=mat2(turn.x,turn.y,-turn.y,turn.x)*(1./size);
    float d=max(wide,pixel)/size;
    return texture2DArrayGrad(soils,vec3(m*q,layer),vec2(d,0.),vec2(0.,d));
}
// The dirtiest part of a mask: `amount` is the share of the surface that gets some.
float over(float mask,float amount,float soft){
    return mix(smoothstep(1.-amount,1.-amount+soft,mask),amount*.8,fuzzy);
}
// How much of a pixel is covered by a joint of half width `w`, `d` away from its middle.
float seam(float d,float w,float p){return clamp((w-d)/p+.5,0.,1.)*min(1.,2.*w/p);}
float seams(vec2 e,float w){return max(seam(e.x,w,px.x),seam(e.y,w,px.y));}
// Rounded edges of a plate: which way they lean. `at` is the place on it, `e` how far the
// next joints are.
vec2 bevel(vec2 at,vec2 e,vec2 size,float w){
    vec2 r=max(vec2(w),px*1.5);
    return sign(at-size*.5)*(1.-smoothstep(vec2(0.),r,e))*(w/r);
}

// Tiles come off in patches, where water got behind them, and never one here and one there. How
// likely the one around `mid` is gone (last channel) or was replaced (third), as a rank from 0 to 1.
vec4 loose(vec2 mid,float number,float size){
    return texture2DArrayLod(soils,vec3(mid/size+vec2(.37,.71)*number,0.),2.5);
}

const vec3 GRIME=vec3(.105,.092,.074),RUST=vec3(.235,.118,.052),CHALK=vec3(.50,.49,.45);

// --- paper ----------------------------------------------------------------

// Rows of typed words, 1 where there is ink. `at` counts from the upper left corner of the
// column, `row` is the distance between two lines. Rows too small to tell apart turn grey.
float typed(vec2 at,float row,float wide,float seed){
    float n=floor(at.y/row),y=fract(at.y/row),letter=row*.55;
    float words=step(.24,hash(vec2(floor(at.x/(letter*2.2)),n+seed*97.)));
    float body=smoothstep(.16,.30,y)*smoothstep(.80,.66,y)*(.70+.30*step(.5,hash(vec2(floor(at.x/letter),n*1.7+seed))));
    float ink=mix(.34,words*body,smoothstep(.60,.22,pixel/row));
    // Paragraphs end somewhere in a row, and some rows stay empty.
    float end_=hash(vec2(n,seed*41.+3.));
    float reach=end_>.80?wide*fract(end_*9.):wide*(.92+.08*fract(end_*31.));
    return ink*step(0.,at.x)*step(at.x,reach)*step(.10,end_)*step(0.,at.y);
}
float inside(vec2 at,vec2 low,vec2 high){
    vec2 d=min(at-low,high-at);
    return clamp(min(d.x,d.y)/pixel+.5,0.,1.);
}
// Anything printed or written, from a till receipt to a flattened box. `at` is the place on
// it from the upper left corner. `which` says what it is: the eighth it lies in decides about
// the kind, the rest makes every sheet its own.
//     0 letter  1 form  2 newspaper  3 flyer  4 receipt  5 envelope  6 cardboard  7 note
void printed(vec2 at,vec2 size,float which,bool lying,Soil s,inout Mat o){
    float kind=floor(which*8.),k=fract(which*8.),a=fract(k*7.31+.17),b=fract(k*13.7+.41);
    float edge=min(min(at.x,size.x-at.x),min(at.y,size.y-at.y));
    vec3 sheet=o.base,dye=vec3(.050,.050,.060);
    float ink=0.;
    o.rough=.84;
    if(kind<.5){
        ink=typed(at-vec2(.022,.046),.0085,size.x-.044,k)*step(at.y,size.y*(.50+.38*a));
        ink=max(ink,.9*inside(at,vec2(.022,.021),vec2(.055+.06*b,.030)));
        // A stamp, never quite full.
        vec2 to=at-size*vec2(.68,.83);
        float r=length(to),on=smoothstep(.0024,.0009,abs(r-.0155))+.7*step(abs(to.y),.0032)*step(r,.013);
        sheet=mix(sheet,b<.5?vec3(.32,.07,.07):vec3(.08,.12,.30),clamp(on,0.,1.)*step(.4,a)*(.25+.6*s.m.r));
    }else if(kind<1.5){
        vec2 g=at-vec2(.018,.052),all_=size-vec2(.036,.085),cell=vec2(all_.x/(2.+floor(a*3.)),.0135);
        float in_=inside(g,vec2(0.),all_);
        vec2 f=abs(fract(g/cell+.5)-.5)*cell,id=floor(g/cell);
        ink=in_*.8*max(seam(f.x,.0005,pixel),seam(f.y,.0005,pixel));
        ink=max(ink,in_*.8*step(.25,hash(id+k))*typed(fract(g/cell)*cell-vec2(.003,.003),.0078,(cell.x-.006)*(.3+.7*hash(id.yx+a)),hash(id*1.3+k)+.3));
        ink=max(ink,.9*inside(at,vec2(.018,.020),vec2(.018+size.x*(.30+.3*b),.032)));
        sheet=mix(sheet,sheet*vec3(.72,.78,.80),in_*step(id.y,.5)*.7);
    }else if(kind<2.5){
        // Four columns, a headline, and a photograph of somebody nobody knows any more.
        float wide=(size.x-.030)/4.;
        vec2 g=at-vec2(.015,.105);
        float col_=floor(g.x/wide);
        ink=.85*typed(vec2(g.x-col_*wide,g.y),.0046,wide-.006,k+col_*.17)*step(g.y,size.y-.120)*step(0.,col_)*step(col_,3.);
        ink=max(ink,typed(at-vec2(.015,.050),.0230,size.x-.030,a)*step(at.y,.096));
        ink=max(ink,.9*inside(at,vec2(.015,.016),vec2(size.x*.62,.036)));
        vec2 low=vec2(.015+wide*(a<.5?0.:2.),.115),high=low+vec2(wide*2.-.006,.075+.05*b);
        float photo_=inside(at,low,high);
        vec2 at_=(at-low)/(high-low)-vec2(.5,.62);
        float tone=.34+.30*s.m.a-.24*smoothstep(.34,.28,length(at_*vec2(1.5,1.)))-.2*step(.18,at_.y)*step(abs(at_.x),.34);
        ink=mix(ink,1.-clamp(tone,.05,.9),photo_);
    }else if(kind<3.5){
        // Colours that were loud once.
        vec3 c=a<.25?vec3(.26,.055,.085):a<.5?vec3(.050,.155,.165):a<.75?vec3(.30,.18,.045):vec3(.055,.055,.075);
        sheet=mix(sheet,c,inside(at,vec2(.004),size-.004));
        float r=length(at-size*vec2(.5,.34));
        sheet=mix(sheet,b<.5?vec3(.42,.40,.36):c*2.2+.03,.85*(clamp((size.x*.30-r)/pixel+.5,0.,1.)-(b>.3?clamp((size.x*.20-r)/pixel+.5,0.,1.):0.)));
        dye=a>.75?vec3(.36,.30,.13):vec3(.42,.41,.38);
        ink=typed(at-vec2(.010,size.y*.60),size.y*.085,size.x-.020,k)*step(at.y,size.y*.86);
        ink=max(ink,.7*typed(at-vec2(.010,size.y*.88),.0055,size.x-.020,a));
        o.rough=.52;
    }else if(kind<4.5){
        ink=.75*typed(at-vec2(.005,.012),.0052,size.x-.010,k)*step(at.y,size.y-.014);
        ink*=smoothstep(size.y*(1.05+a),size.y*(.2+a*.6),at.y);     // the print fades with the years
        o.rough=.60;
    }else if(kind<5.5){
        if(b<.55){
            vec2 h=vec2(abs(at.x-size.x*.5),at.y);
            float flap=abs(h.y-(size.y*.62-h.x*size.y*1.15/size.x));
            sheet*=1.-.30*seam(flap,.0010,pixel)-.10*step(h.y,size.y*.62-h.x*size.y*1.15/size.x);
        }else{
            float hole=inside(at,vec2(.018,size.y*.48),vec2(.102,size.y*.80));
            sheet=mix(sheet,sheet*vec3(.62,.63,.62),hole);
            ink=hole*typed(at-vec2(.024,size.y*.52),.0070,.060,k);
            ink=max(ink,.55*inside(at,vec2(size.x-.040,.010),vec2(size.x-.012,.034))*(.5+.5*s.m.a));
            o.rough=mix(o.rough,.25,hole);
        }
    }else if(kind<6.5){
        // Folds, the ripple of the layer inside, the strip of tape, and which way is up.
        float bend_=min(abs(at.x-size.x*(.22+.1*a)),abs(at.x-size.x*(.80-.1*b)));
        sheet*=1.+.05*(1.-fuzzy)*sin(at.x*860.)*smoothstep(.0045,.0012,pixel);
        sheet*=1.-.35*seam(bend_,.0016,pixel)-.10*smoothstep(.012,.0,bend_);
        vec2 g=(at-size*vec2(.5,.62))/vec2(.022);
        g.x=abs(g.x)-1.1;
        float arrow=max(step(abs(g.x),.22)*step(abs(g.y-.4),1.),step(abs(g.x),.85+g.y*.75+.4)*step(-1.7,g.y)*step(g.y,-.5));
        ink=.62*arrow*step(.45,a)*(.35+.65*s.m.r);
        float tape=inside(at,vec2(0.,size.y*.46),vec2(size.x,size.y*.46+.050))*step(.3,b);
        sheet=mix(sheet,sheet*vec3(1.12,1.04,.88),tape);
        o.rough=mix(.92,.38,tape);
        sheet*=mix(vec3(1.),vec3(.58,.54,.50),smoothstep(.50,.72,s.wide.b*.6+s.m.a*.4));
    }else{
        // A page from a pad, with somebody's handwriting.
        float row=at.y-.018,line_=abs(fract(row/.0082+.5)-.5)*.0082;
        sheet=mix(sheet,sheet*vec3(.70,.78,.90),.7*seam(line_,.0004,pixel)*step(0.,row));
        float n=floor(row/.0082),wave=.0016*sin(at.x*930.+n*7.)+.0012*sin(at.x*2310.+n*3.+k*9.);
        float reach=size.x*(.35+.55*hash(vec2(n,k)));
        ink=.8*seam(abs(fract(row/.0082)*.0082-.0045-wave),.0005,pixel)*step(.012,at.x)*step(at.x,reach)*step(0.,row)*step(n,3.+9.*a)*step(.18,hash(vec2(floor(at.x/.017),n+k)));
        dye=b<.5?vec3(.05,.06,.17):vec3(.06,.055,.055);
    }
    o.base=mix(sheet,dye,ink*.86);
    // Folded once and opened again, and bent out of shape since.
    vec2 fold=abs(at-size*vec2(.5,a<.5?.5:.335));
    float crease=max(seam(kind<3.5?fold.y:9.,.0006,pixel),kind>1.5&&kind<2.5?seam(fold.x,.0006,pixel):0.);
    float bent=smoothstep(.40,.90,s.flake.g)*(1.-fuzzy);
    o.base*=1.-.22*crease-.20*bent;
    o.slope+=vec2(s.flake.g-.4,s.flake.b-.5)*.22;
    // Dirt comes in from the rim. Something was put down on it once.
    o.base*=1.-.38*exp(-edge/.007)*(.3+.7*s.m.r);
    o.base=mix(o.base,o.base*vec3(.62,.53,.42),.55*smoothstep(.62,.92,s.m.b*.6+s.wide.b*.4));
    float cup=abs(length(at-size*vec2(.2+.6*b,.3+.5*a))-.038);
    if(a>.62)o.base*=1.-.34*smoothstep(.0028,.0008,cup)*(.35+.65*s.m.r)*step(kind,2.5);
    if(lying&&fract(k*5.7)<.5){
        // The sole of a shoe.
        float t=k*6.283;
        vec2 f=at-size*vec2(.45+.2*a,.5);
        f=vec2(cos(t)*f.x+sin(t)*f.y,cos(t)*f.y-sin(t)*f.x);
        f.x*=1.+.5*smoothstep(.02,-.06,f.y);
        float sole=smoothstep(1.,.93,length(f/vec2(.046,.140)));
        float ribs=mix(smoothstep(.10,.26,abs(fract(f.y/.0115+.25*sin(f.x*60.))-.5)),.6,smoothstep(.002,.006,pixel));
        o.base*=1.-.42*sole*ribs*(.25+.75*s.m.r);
    }
}

// --- floors ---------------------------------------------------------------

// Streaks that rubber leaves on a hard floor, where feet turn and trolleys brake: thin, a
// little bent, and often two side by side.
float heels(vec2 q,float way,Soil s){
    float sum=0.;
    for(int i=0;i<3;i++){
        float S=.52+.19*float(i);
        vec2 at=q/S+float(i)*vec2(.37,.81),id=floor(at);
        float h=hash(id+float(i)*19.+2.2),k=hash(id.yx*1.7+h);
        if(h>.10+.62*way)continue;
        at=(at-id-.5)*S;
        float a=k*6.283,long_=.03+.17*fract(k*7.);
        at=vec2(cos(a)*at.x+sin(a)*at.y,cos(a)*at.y-sin(a)*at.x);
        float t=clamp(1.-at.x*at.x/(long_*long_),0.,1.);
        float d=at.y-(fract(h*41.)-.5)*3.*at.x*at.x;
        float wide=(.0008+.0042*fract(k*23.)*fract(h*17.))*t;
        float mark=seam(abs(d),wide,pixel);
        if(fract(h*77.)>.5)mark=max(mark,.7*seam(abs(d-.011),wide*.45,pixel));
        // It only sticks to what stands out.
        sum=max(sum,mark*smoothstep(.15,.75,s.m.r*.5+s.m.a*.5+.3*t)*step(.01,t));
    }
    return sum*(1.-fuzzy);
}

// Stains have a rounded outline, whatever they are of. How far it is from the middle of one:
// 1 at its rim, more outside. One in every square of `S` metres, but `rare` is the share of
// squares without any.
float blot(vec2 q,float S,float rare,float wide,Soil s){
    vec2 cell=floor(q/S);
    float h=hash(cell+17.3),k=hash(cell.yx*1.6+3.9);
    if(h<rare)return 9.;
    vec2 at=q-(cell+.25+.5*vec2(fract(h*37.),k))*S;
    float a=k*6.283,R=wide*(.35+.65*fract(k*13.));
    at=vec2(cos(a)*at.x+sin(a)*at.y,(cos(a)*at.y-sin(a)*at.x)*1.35);
    return length(at)/R+.55*(s.wide.a-.5)+.40*(s.m.b-.5)+.16*(s.m.r-.5);
}
// Something was spilled here and dried up, darkest at its rim. How much of it there is, and
// how much of the rim.
vec2 spilled(vec2 q,float rare,float wide,Soil s){
    float r=blot(q,2.3,rare,wide,s),in_=smoothstep(1.,.93,r);
    return vec2(in_,in_*smoothstep(.72,.97,r));
}

// Woven cloth: washing on a line, curtains, blankets. Its threads are as thin as hair and only
// show right in front of the eye. From further away one sees where a thread is thicker than the
// others, where it was folded, and where the colour has washed out.
void cloth(vec2 w,float look_,Soil s,inout Mat o){
    float fine=smoothstep(.0009,.0003,pixel);
    if(fine>0.){
        // Over, under, over: every other thread lies on top.
        vec2 t=w/.0014,c=floor(t),f=fract(t)-.5;
        bool up=mod(c.x+c.y,2.)>.5;
        o.slope+=(up?vec2(0.,f.y):vec2(f.x,0.))*.8*fine;
        o.base*=1.-.34*fine*smoothstep(.22,.5,up?abs(f.y):abs(f.x));
    }
    vec2 slub=vec2(drawn(0.,w,vec2(1.,0.),vec2(1.3,.021)).r,drawn(0.,w,vec2(0.,1.),vec2(1.1,.018)).r)-.5;
    o.base*=1.+.11*(slub.x+slub.y);
    o.base=mix(o.base,vec3(dot(o.base,GRAY))*1.12,.22*smoothstep(.45,.85,s.wide.a));
    o.base*=1.-.16*smoothstep(.55,.95,s.wide.b*.6+s.m.b*.4);
    vec4 fold=smeared(0.,w,vec2(.93,.37),1.3,.035);
    o.slope+=(fold.ra-.5)*.26;
    // Fluff catches the light that comes from the side.
    o.base*=.94+.45*pow(1.-look_,3.);
    o.rough=.96;
}
// Carpet tiles of half a metre, every other one turned by a quarter.
void carpetTiles(vec2 q,vec2 eyeWay,float way,Soil s,inout Mat o){
    const float S=.5;
    vec2 cell=floor(q/S),at=q-cell*S,e=min(at,S-at);
    float h=hash(cell+.7),k=hash(cell.yx*1.3+5.1);
    vec2 turn=mod(cell.x+cell.y,2.)<.5?vec2(1.,0.):vec2(0.,1.);
    if(k>.5)turn=-turn;
    Cut c=photo(PILE,at,turn,vec2(h,k),1.);
    // A few were changed after some accident. They kept their colour.
    float fresh=step(.965,h);
    float worn=smoothstep(.22,.95,way+.55*(s.m.r-.5))*(1.-.8*fresh);
    // The loops lean one way. Seen along them, their pale sides show.
    float lean=dot(eyeWay,turn);
    o.base=mix(vec3(dot(o.base,GRAY)),o.base,.75);
    o.base*=mix(vec3(dot(c.tone,GRAY)),c.tone,.25)*(.79+.07*h)*(1.+.075*lean)*(1.-.14*fresh);
    o.slope=c.slope*mix(1.5,.7,worn);
    // In the middle of the way they are trodden flat and grey.
    o.base=mix(o.base,vec3(dot(o.base,GRAY))*vec3(.96,.90,.82),.60*worn)*(1.-.18*worn);
    o.rough=mix(.98,.84,worn)+.10*c.gloss;
    vec2 coffee=spilled(q,.62,.24,s);
    o.base*=mix(vec3(1.),vec3(.74,.68,.60),coffee.x)*(1.-.24*coffee.y);
    o.gap=max(o.gap,.75*seams(e,.0011));
}

// Vinyl tiles as in every hospital: waxed, scuffed, and here and there one is broken.
void vinylTiles(vec2 q,float way,Soil s,inout Mat o){
    const float S=.457;
    vec2 cell=floor(q/S),at=q-cell*S,e=min(at,S-at);
    float h=hash(cell+3.7),k=hash(cell.yx*1.7+1.9);
    vec2 turn=mod(cell.x+cell.y,2.)<.5?vec2(1.,0.):vec2(0.,1.);
    if(k>.5)turn=-turn;
    Cut c=photo(LINO,at,turn,vec2(h,k),1.);
    float gray=dot(c.tone,GRAY);
    // They come from different boxes.
    o.base*=clamp(1.+(gray-1.)*2.2,.3,1.5)*(.75+.14*h)*mix(vec3(1.),vec3(1.03,1.,.94),k);
    // The wax is gone where people walk, and has turned yellow where nobody does.
    float dull=smoothstep(.25,.9,way+.5*(s.m.r-.5));
    o.base*=mix(vec3(1.02,.985,.90),vec3(.93,.93,.92),dull);
    o.rough=mix(.30,.50,dull)+.22*(s.m.r-.5)*(.4+dull)+.12*c.gloss;
    // No tile lies quite level: the mirror image of a lamp breaks at every joint.
    o.slope=c.slope*.35+(vec2(h,k)-.5)*.022+bevel(at,e,vec2(S),.0022)*.25;
    // Black streaks of heels.
    o.base*=1.-.72*heels(q,way,s);
    // Dirt settles beside the joints, less where shoes carry it off.
    float halo=exp(-min(e.x,e.y)/.006)*(1.-fuzzy)*(.20+.55*s.m.r)*(1.-.6*way);
    o.base*=1.-.42*halo;
    // Corners break off, most of them where trolleys turn. Under the tile is black glue.
    vec2 knot=floor(q/S+.5);
    float seed=hash(knot*2.+step(S*.5,at)*.37+7.7),bite=.012+.10*fract(seed*811.);
    float lost=seed>.9975-.012*way?smoothstep(.0016,-.0008,broken(e,bite,fract(seed*977.),s.m.g-.5)):0.;
    // Some are cracked from edge to edge.
    float a=k*6.283;
    float crack=h>.955?seam(abs(dot(at-S*.5,vec2(cos(a),sin(a)))-.08+.014*(s.m.r-.5)),.0007,pixel):0.;
    o.base=mix(o.base,mix(vec3(.17,.155,.135),vec3(.105,.095,.085),s.m.b)*(.8+.5*gray),lost);
    o.rough=mix(o.rough,.88,lost);
    o.slope=mix(o.slope,c.slope*1.5,lost);
    o.lift-=.002*lost;
    o.gap=max(o.gap,max(seams(e,.0008)*.8,crack*.9));
}

// Small glazed tiles, laid long ago in kitchens and wash houses: squares, or in `old` houses
// octagons with a dark square where four of them meet.
void glazedTiles(vec2 q,float way,bool old,Soil s,inout Mat o){
    float S=old?.109:.152;
    vec2 cell=floor(q/S),at=q-cell*S,e=min(at,S-at);
    float slant=old?(e.x+e.y)*.7071-.0205:9.;     // how far the slanted joint is, less than 0 on a dark square
    bool dark_=slant<0.;
    vec2 id=dark_?floor(q/S+.5)+.5:cell;
    float h=hash(id+6.1),k=hash(id.yx*1.9+2.3);
    Cut c=photo(PLAIN,at,vec2(1.,0.),vec2(h,k),.30);
    // Every firing came out a little different, and a few were replaced with what was left.
    float fresh=dark_?0.:step(.993,h);
    o.base*=clamp(.55+.45*dot(c.tone,GRAY),.6,1.25)*(.92+.09*h)*mix(vec3(1.02,1.,.965),vec3(.98,1.,1.01),k);
    o.base*=mix(vec3(1.),vec3(1.10,1.05,.94),fresh);
    if(dark_)o.base=o.base*.20+vec3(.012,.012,.014);
    // The glaze is gone where people walk. Beside the way it still mirrors the lamps, under a
    // film of grease.
    float dull=smoothstep(.25,.95,way+.55*(s.m.r-.5));
    o.rough=mix(.17+.08*k,.46,dull)+.24*(s.m.r-.5)*(.4+dull)+.14*(s.wide.a-.4)-.08*fresh;
    o.base*=mix(1.,.90,dull);
    float near=min(min(e.x,e.y),abs(slant));
    // None lies quite level.
    o.slope=c.slope*.08+(vec2(h,k)-.5)*.036+bevel(at,e,vec2(S),.0022)*(dark_?0.:.5);
    if(old)o.slope-=sign(at-S*.5)*(dark_?-.35:.35)*(1.-smoothstep(0.,max(.0024,1.5*pixel),abs(slant)))*(1.-fuzzy);
    // Dirt creeps out of the joints.
    float film=exp(-near/.007)*(1.-fuzzy)*(.15+.85*s.m.r)*(1.-.5*way)*(1.-fresh);
    o.base*=1.-.34*film;
    o.rough+=.22*film;
    // Corners broke off, some squares are missing, and a crack in the floor below runs through
    // several tiles. Where one has come loose, its neighbours follow.
    vec2 knot=floor(q/S+.5);
    float seed=hash(knot*2.+step(S*.5,at)*.37+7.7),bite=.010+.040*fract(seed*811.);
    float lost=!old&&seed>.997?smoothstep(.0012,-.0008,broken(e,bite,fract(seed*977.),s.m.g-.5)):0.;
    if(!old)lost=max(lost,step(.980,loose((id+.5)*S,3.,4.7).a+.07*(k-.5)));
    if(dark_)lost=step(.94,h);
    float crack=smoothstep(.56,.66,s.wide.a)*(1.-fuzzy);
    if(crack>0.)crack*=smoothstep(.52,.80,stains(2.,q+3.3,vec2(.8,.6),2.7).g);
    // Somebody filled the hole with cement, a finger's breadth too low.
    if(lost>0.){
        vec3 fill=vec3(.300,.286,.258)*(.62+.38*dot(col.rgb,GRAY)*2.)*dot(photo(SCREED,q,vec2(.8,.6),vec2(.2),.5).tone,GRAY);
        o.base=mix(o.base,mix(fill,fill*.52,clamp(s.m.r*1.2-.2+.5*exp(-min(e.x,e.y)/.012),0.,1.)),lost);
    }
    o.rough=mix(o.rough,.90,lost);
    o.slope=mix(o.slope,c.slope*.6,lost);
    o.lift-=.0022*lost;
    // The joints were pale once.
    float joint=max(dark_?0.:seams(e,.0013),old?seam(abs(slant),.0012,pixel):0.);
    o.base=mix(o.base,mix(vec3(.15,.14,.12),GRIME*.55,clamp(.35+.8*s.m.r-.3*way,0.,1.)),joint*.92);
    o.rough=mix(o.rough,.95,joint);
    o.gap=max(o.gap,max(joint*.22,crack*.62));
}

// The archive stands on loose plates of sixty centimetres, with the cables below. Some have
// holes for the cold air.
void raisedFloor(vec2 q,float way,Soil s,inout Mat o){
    const float S=.6;
    vec2 cell=floor(q/S),at=q-cell*S,e=min(at,S-at);
    float h=hash(cell+1.3),k=hash(cell.yx*2.1+8.3);
    Cut c=photo(LINO,at,h>.5?vec2(1.,0.):vec2(0.,1.),vec2(h,k),.42);
    o.base*=clamp(1.+(dot(c.tone,GRAY)-1.)*2.6,.35,1.6)*(.42+.20*h);
    float dull=smoothstep(.25,.9,way+.5*(s.m.r-.5));
    o.rough=mix(.36,.54,dull)+.20*(s.m.r-.5)+.10*c.gloss;
    o.base*=mix(1.03,.90,dull);
    // They have been lifted a hundred times, and none went back exactly as it was.
    o.slope=c.slope*.3+(vec2(h,k)-.5)*.030+bevel(at,e,vec2(S),.004)*.45;
    o.base*=1.-.6*heels(q,way,s);
    if(k>.88&&min(e.x,e.y)>.045){
        const float P=.024;
        vec2 hole=(fract((at-.045)/P)-.5)*P;
        float open_=smoothstep(pixel,-pixel,length(hole)-.0072);
        o.gap=max(o.gap,mix(open_,.28,smoothstep(.006,.020,pixel)));
    }
    // A screw in each corner, most of them.
    float r=length(e-.021);
    if(r<.012&&hash(cell+step(S*.5,at)*3.1)>.18){
        float head=smoothstep(pixel*.5,-pixel*.5,r-.0062);
        o.base=mix(o.base,vec3(.40,.41,.42),head*.8);
        o.metal=mix(o.metal,.9,head);
        o.rough=mix(o.rough,.4,head);
        float slot=head*seam(abs(dot(e-.021,vec2(.8,.6))),.0008,pixel);
        o.gap=max(o.gap,max(.8*seam(abs(r-.0070),.0009,pixel),slot));
    }
    // Every plate has a black plastic edge.
    o.base=mix(o.base,vec3(.055,.056,.06),seams(e,.0032)*.9);
    o.gap=max(o.gap,seams(e,.0009));
}

// Concrete poured in bays, ground smooth, cracked, and stained with oil. `fine` is 1 where it
// was polished for people with money, `damp` where water comes through the walls.
void screedFloor(vec2 q,float way,float tired,float fine,float damp,Soil s,inout Mat o){
    vec2 S=mix(vec2(4.2,3.6),vec2(2.4),fine);
    vec2 cell=floor(q/S),at=q-cell*S,e=min(at,S-at);
    float h=hash(cell+2.9),k=hash(cell.yx*1.1+4.3);
    Cut c=endless(SCREED,q+vec2(h,k)*7.,s.wide.a);
    // Every bay was mixed on another day.
    o.base*=mix(vec3(dot(c.tone,GRAY)),c.tone,.6)*mix(.63+.21*h,.68+.10*h,fine);
    o.slope=c.slope*mix(.9,.30,fine)+(vec2(h,k)-.5)*.010;
    // Feet polish rough concrete, and ruin what was polished.
    float polish=smoothstep(.2,.9,way+.4*(s.m.r-.5));
    o.rough=mix(o.rough*mix(1.,.74,polish)+.25*c.gloss+.16*(s.m.r-.5),.30+.16*polish+.10*c.gloss+.16*(s.m.a-.5),fine);
    o.base*=mix(1.,.92,polish);
    closer(SCREED,q,mix(.7,.4,fine),o);
    // Oil went deep into it and never dried up. Darkest in the middle.
    float oil=smoothstep(.86,1.04,s.wide.b*(.80+.20*s.wide.r)+.07*(s.m.r-.5)+.08*tired)*(1.-.5*fuzzy)*(1.-.8*fine);
    o.base*=mix(vec3(1.),vec3(.42,.39,.36),oil);
    o.rough=mix(o.rough,o.rough*.58,oil);
    // The saw cut between two bays, with crumbled edges and black sealant. Upstairs it is a
    // strip of brass.
    float cut=seams(e,mix(.0035+.010*max(0.,s.m.g-.62),.0028,fine));
    if(fine>.5){
        o.base=mix(o.base,vec3(.30,.22,.115)*(.6+.7*s.m.r),cut);
        o.metal=.85*cut;
        o.rough=mix(o.rough,.42+.25*s.m.a,cut);
        o.gap=max(o.gap,.6*seams(abs(e-.0032),.0007));
        cut=0.;
    }
    // Hair cracks run from there.
    float crack=0.;
    if(s.wide.a+.2*h>.42)crack=smoothstep(.45,.9,stains(2.,q+vec2(h,k)*3.,vec2(.6,.8),3.1).g);
    o.slope+=bevel(at,e,S,.006)*.3*(1.-fine);
    o.gap=max(o.gap,max(cut*.9,crack*.55*tired*(1.-.7*fine)));
    if(damp<=0.)return;
    // Seeping water spreads over many metres: dark concrete with a soft edge, a pale line of
    // salt where it dried, and in the lowest places a film that mirrors the lamps.
    vec4 far=smeared(0.,q,vec2(.81,.59),17.,.55),near=smeared(0.,q,vec2(-.42,.91),4.1,.07);
    float deep_=far.a*.80+.20*far.r+.12*(near.r-.5)+.025*(s.m.r-.5)+.09*(damp-1.);
    float wet=smoothstep(.50,.60,deep_),film=smoothstep(.655,.662,deep_+.012*(k-.5));
    float salt=smoothstep(.455,.50,deep_)*(1.-smoothstep(.50,.54,deep_))*s.m.r;
    o.base*=(1.+.20*salt)*(1.-.40*wet);
    o.rough=mix(o.rough,mix(.46-.10*s.m.a,.08,film),wet);
    o.slope*=1.-.40*wet-.57*film;
    o.gap*=1.-.8*film;
}

// Broken stone in cement: how much of a pixel is chip, and which stone it is.
vec2 chip(vec2 q,float S){
    vec2 c=floor(q/S);
    float h=hash(c+.3),k=hash(c.yx*1.9+5.7),a=k*6.283;
    vec2 d=q-(c+.32+.36*vec2(fract(h*37.),fract(k*23.)))*S;
    d=abs(vec2(cos(a)*d.x+sin(a)*d.y,(cos(a)*d.y-sin(a)*d.x)*(1.1+.8*fract(h*11.))));
    float r=max(d.x+.45*d.y,d.y+.25*d.x),R=S*(.18+.24*fract(k*7.));
    return vec2(clamp((R-r)/pixel+.5,0.,1.)*min(1.,2.*R/pixel),fract(h*5.3));
}
// Terrazzo: stone chips in cement, ground flat, in slabs of forty centimetres. Made for a
// million feet, and they were here.
void terrazzo(vec2 q,float way,float tired,Soil s,inout Mat o){
    const float S=.402;
    vec2 cell=floor(q/S),at=q-cell*S,e=min(at,S-at);
    float h=hash(cell+4.4),k=hash(cell.yx*1.3+7.9);
    // Some were replaced, and the stones for those came from another quarry.
    float other=step(.955,loose((cell+.5)*S,5.,7.1).b+.06*(k-.5));
    vec3 cement=o.base*(.94+.10*h)*mix(vec3(1.),vec3(1.12,1.07,.98),other);
    float near=1.-smoothstep(.0022,.0060,pixel);
    o.base=cement;
    if(near>0.){
        vec2 big=chip(q+vec2(h,k),.0170),small=chip(q.yx+vec2(k,h),.0082);
        vec3 one=big.y<.45?vec3(1.62,1.58,1.48):big.y<.75?vec3(.50,.50,.52):vec3(1.05,.82,.66);
        vec3 two=small.y<.5?vec3(1.45,1.42,1.34):vec3(.62,.60,.58);
        o.base=mix(o.base,cement*two,.65*small.x*near);
        o.base=mix(o.base,cement*one,.78*big.x*near);
        o.base*=mix(1.,.965,near);
    }
    Cut c=photo(SCREED,q,vec2(.6,.8),vec2(h,k),.5);
    o.base*=mix(1.,dot(c.tone,GRAY),.45);
    // Ground and waxed once. Feet keep the middle of the way smooth, but not clean. Beside it
    // lies a grey film that no lamp gets through.
    float walked=smoothstep(.2,.9,way+.45*(s.m.r-.5));
    o.rough=mix(.44,.25,walked)+.20*(s.m.r-.5)+.12*(s.wide.a-.5)+.10*c.gloss;
    o.base*=mix(vec3(.90,.88,.84),vec3(1.),walked);
    o.slope=c.slope*.16+(vec2(h,k)-.5)*.016+bevel(at,e,vec2(S),.0016)*.3;
    o.base*=1.-.55*heels(q,way,s);
    // Chewing gum, black for years.
    const float G=.43;
    vec2 id=floor(q/G);
    float g=hash(id+12.7),j=hash(id.yx*1.4+6.1);
    if(g<.16+.30*way){
        vec2 to=q-(id+.15+.7*vec2(j,fract(g*43.)))*G;
        float r=length(to*vec2(1.,.8+.4*fract(j*9.)))+.006*(s.m.g-.5),R=.008+.010*fract(j*31.);
        float spot_=smoothstep(.0018,-.0018,r-R)*(1.-fuzzy);
        o.base=mix(o.base,mix(vec3(.105,.100,.095),o.base*.62,fract(j*5.)),.85*spot_);
        o.rough=mix(o.rough,.62,spot_);
        o.lift+=.0008*spot_;
    }
    // One crack across several slabs, where the ground gave way.
    float crack=smoothstep(.60,.70,s.wide.a)*(1.-fuzzy)*tired;
    if(crack>0.)crack*=smoothstep(.55,.85,stains(2.,q+5.1,vec2(.6,.8),3.3).g);
    float joint=seams(e,.0011);
    o.base=mix(o.base,GRIME*.8,.80*joint);
    o.rough=mix(o.rough,.92,joint);
    o.gap=max(o.gap,max(.35*joint,.55*crack));
}

// Planks of pine, nailed down a hundred years ago and stained dark. Each has its own grain, its
// own shade and has warped a little in its own way. The nails stand in rows, because there is a
// joist below them. `along` is true where the planks run from north to south.
void boards(vec2 q,bool along,float way,float tired,Soil s,inout Mat o){
    const float WIDE=.142,JOIST=.61;
    vec2 t=along?q.yx:q;                            // along the plank, across it
    vec2 step_=along?px.yx:px;
    float row=floor(t.y/WIDE),h=hash(vec2(row,3.7)),long_=2.44+1.22*floor(h*2.99);
    float piece=floor(t.x/long_+h*7.),k=hash(vec2(piece,row+.5));
    vec2 at=vec2(t.x-(piece-h*7.)*long_,t.y-row*WIDE);
    vec2 e=vec2(min(at.x,long_-at.x),min(at.y,WIDE-at.y));
    // Every plank shows another piece of the photograph.
    vec2 size=vec2(1.7,.95),g=vec2(at.x+k*13.,at.y+fract(k*37.)*3.)/size;
    vec2 dx=(along?qx.yx:qx)/size,dy=(along?qy.yx:qy)/size;
    vec4 paint=texture2DArrayGrad(paints,vec3(g,4.),dx,dy),finish=texture2DArrayGrad(finishes,vec3(g,4.),dx,dy);
    vec3 grain=mix(vec3(dot(paint.rgb,GRAY)),paint.rgb,looks[4].y)*looks[4].z;
    o.base*=mix(vec3(1.),grain,.85)*(.80+.40*fract(k*7.3))*mix(vec3(1.05,1.,.93),vec3(.96,1.,1.05),fract(k*19.));
    // Where people walk the varnish is gone, and the wood below is grey and dull.
    float bare=smoothstep(.30,.85,way*.8+.55*(s.m.r-.5)+.35*(s.wide.a-.5))*tired;
    o.base=mix(o.base,(vec3(dot(o.base,GRAY))*.35+o.base*.65)*vec3(1.16,1.12,1.06),bare);
    o.rough=mix(.34,.70,bare)+.22*(finish.b-.5)+.12*(s.m.a-.5);
    vec2 bump=(finish.rg*2.-1.)*.35;
    // Boards lie hollow.
    bump.y+=(at.y/WIDE-.5)*(.05+.07*k);
    bump+=(vec2(k,h)-.5)*vec2(.006,.022);
    o.slope=along?bump.yx:bump;
    float open_=.0009+.0016*fract(h*23.);
    float gap=max(seam(e.y,open_,step_.y),seam(e.x,.0011,step_.x));
    // Dust has filled the gaps, and what was mopped over them has darkened the edges.
    o.base*=1.-.30*exp(-min(e.x,e.y)/.006)*(1.-fuzzy);
    o.gap=max(o.gap,.92*gap);
    // Two nails in every joist, punched in below the surface.
    vec2 nail=vec2((fract(t.x/JOIST)-.5)*JOIST,e.y-.024);
    float r=length(nail+vec2(.004*(k-.5),0.));
    float head=smoothstep(pixel*.6,-pixel*.6,r-.0034);
    o.base=mix(o.base,vec3(.052,.046,.041),.85*head);
    o.base*=1.-.28*smoothstep(.011,.004,r)*(1.-head)*(1.-fuzzy);
    // Chairs have been pushed about, and not all of them had felt under their feet.
    float hair=smoothstep(.60,.95,s.dirt.a)*(1.-fuzzy);
    o.base*=1.+.35*hair*(1.-bare);
    o.rough+=.18*hair;
}

// Herringbone oak that cost more than a flat. Nobody has oiled it for years.
void parquetFloor(vec2 q,float way,Soil s,inout Mat o){
    Cut c=photo(PARQUET,q,vec2(1.,0.),vec2(.13,.61),1.);
    o.base*=mix(vec3(dot(c.tone,GRAY)),c.tone,.8);
    float dull=smoothstep(.25,.9,way+.55*(s.m.r-.5));
    // Varnish makes wood dark and deep. Without it, it is grey and dry.
    vec3 dry=mix(o.base,vec3(dot(o.base,GRAY))*vec3(1.10,1.03,.94),.55);
    o.base=mix(o.base*.97,dry*1.06,dull);
    o.rough=mix(.36,.66,dull)+.24*c.gloss+.10*(s.m.r-.5);
    o.slope=c.slope*mix(.22,.75,dull);
    closer(PARQUET,q,.5,o);
    o.base*=1.-.30*over(s.wide.b,.05,.02);
    o.base=mix(o.base,o.base*1.5+.03,.35*smoothstep(.4,.9,s.dirt.a)*way);
}

// Earth in a planter: crumbs and lumps, white grains that keep it loose, and leaves that fell.
void potSoil(vec2 q,Soil s,inout Mat o){
    Cut c=photo(SCREED,q,vec2(.6,.8),vec2(0.),.35);
    vec4 fine=stains(2.,q,vec2(.8,.6),.41),lump=stains(0.,q,vec2(.6,.8),.57);
    float high=.46*lump.r+.30*fine.a+.24*lump.g;
    o.base=vec3(.170,.128,.092)*(.40+1.15*high)*mix(1.,dot(c.tone,GRAY),.6)*mix(1.,.68,smoothstep(.45,.62,s.wide.a));
    o.rough=.97;
    o.slope=c.slope*1.3;
    o.lift+=.010*high;
    o.gap=max(o.gap,.7*smoothstep(.40,.12,high)*(1.-fuzzy));
    const float S=.019,L=.17;
    vec2 at=vec2(.83*q.x+.56*q.y,.83*q.y-.56*q.x),cell=floor(at/S);
    float h=hash(cell+3.1),k=hash(cell.yx*1.7+.9);
    float grain=h>.84-.10*lump.a?smoothstep(1.15,.75,length(at-(cell+.16+.68*vec2(k,fract(h*41.)))*S)/(.0012+.0026*fract(k*17.))):0.;
    o.base=mix(o.base,vec3(.44,.43,.39)*(.55+.45*fine.r),grain*(1.-fuzzy));
    cell=floor(q/L);
    h=hash(cell+8.7);k=hash(cell.yx*2.3+1.1);
    if(h<.45)return;
    at=q-(cell+.32+.36*vec2(k,fract(h*29.)))*L;
    float a=k*41.;
    at=vec2(cos(a)*at.x+sin(a)*at.y,cos(a)*at.y-sin(a)*at.x)/(.026+.022*fract(h*13.));
    // `far` is less than 0 inside the leaf. Beside it lies its shadow.
    float far=abs(at.y+.10*at.x*at.x)-.42*(1.-at.x*at.x),on=step(abs(at.x),1.)*smoothstep(.03,-.03,far);
    o.base*=1.-.55*(1.-on)*smoothstep(.22,.0,far)*step(abs(at.x),1.);
    vec3 leaf=mix(vec3(.225,.145,.070),vec3(.120,.128,.055),fract(k*7.))*(.65+.6*fine.b);
    leaf*=1.-.35*smoothstep(.05,.0,abs(at.y+.10*at.x*at.x));
    o.base=mix(o.base,leaf,on);
    o.rough=mix(o.rough,.62,on);
    o.gap*=1.-on;
    o.slope=mix(o.slope,vec2(at.y,.3*at.x)*.5,on);
}

// Dust and dirt on any floor. The broom never gets into the corners.
void floorDirt(vec2 q,float way,float nook,float tired,float soft,Soil s,inout Mat o){
    float left=clamp(nook*(.45+.9*s.m.r)*tired,0.,1.);
    float film=.34*smoothstep(.36,.90,s.wide.a*.42+s.m.a*.33+s.wide.r*.25)*tired*(1.-.5*way);
    vec3 grime=o.base*vec3(.42,.37,.31)+GRIME*.30;
    o.base=mix(o.base,grime,clamp(.62*left+film,0.,.85));
    o.rough=mix(o.rough,max(o.rough,.82),clamp(.8*left+.5*film,0.,1.)*(1.-soft));
    // What fell down and was trodden in.
    if(fuzzy>=1.||s.m.b<.45)return;
    float crumbs=smoothstep(.55,.95,stains(2.,q,vec2(.6,.8),1.1).a)*(1.-.6*way)*tired*(1.-fuzzy);
    o.base=mix(o.base,mix(GRIME*.8,CHALK*.7,step(.86,s.m.b)),crumbs*.40);
}

// Tables and counters are wiped every day, and never quite. `far` is the way to the edge.
void tableTop(vec2 q,float far,float tired,Soil s,inout Mat o){
    // Arcs of a damp cloth, and hair-thin scratches that only show against the light.
    o.rough+=(.07*(s.flake.b-.5)+.05*(s.m.a-.5))*(.4+.6*tired);
    float hair=smoothstep(.55,.95,stains(2.,q,vec2(.83,.56),.74).g)*(1.-fuzzy);
    o.rough+=.09*hair;
    o.base*=1.+.06*hair-.10*smoothstep(.5,.95,s.m.r)*tired;
    // Somebody always puts his cup down without a coaster.
    const float S=.37;
    vec2 cell=floor(q/S);
    float h=hash(cell+5.3),k=hash(cell.yx*1.4+2.2);
    if(h<.40*tired){
        vec2 at=q-(cell+.2+.6*vec2(k,fract(h*37.)))*S;
        float r=length(at),R=.031+.010*fract(k*19.);
        float ring=seam(abs(r-R),.0011+.0012*s.m.r,pixel)*smoothstep(.15,.6,s.m.b+.3*sin(atan(at.y,at.x)+k*9.));
        o.base*=1.-.42*ring;
        o.rough=mix(o.rough,.35,.6*ring);
    }
    // Grease where arms rest.
    o.base*=1.-.12*exp(-far/.05)*s.m.b*tired;
    o.rough+=.10*exp(-far/.07)*(s.m.b-.4);
}

// --- walls ----------------------------------------------------------------

// Moulded plastic and enamel: telephones, cupboards, housings of machines. The mould or the
// spray gun left a skin like that of an orange, so a highlight has a soft edge, but there is no
// pattern in it. What happens to it are fine scratches, and dull spots where fingers go.
void moulded(vec2 w,float tired,Soil s,inout Mat o){
    Cut c=photo(LINO,w,vec2(.8,.6),vec2(.13,.57),.5);
    o.base*=mix(1.,dot(c.tone,GRAY),.10);
    o.slope=c.slope*.10;
    o.rough+=.10*c.gloss+.05*(s.flake.b-.5)+.05*(s.wide.a-.5);
    if(close_>0.){
        // The skin, in dimples of a millimetre and a half.
        float fine=close_*smoothstep(.0011,.0004,pixel);
        if(fine>0.){
            vec2 a=w*650.;
            o.slope+=vec2(sin(a.x+1.7*sin(a.y*.83)),sin(a.y+1.7*sin(a.x*.71)))*.030*fine;
        }
        float hair=smoothstep(.55,.95,s.flake.g)*close_;
        o.base*=1.+.16*hair*tired;
        o.rough+=.12*hair;
    }
}

// Plaster and paint. Somebody drilled holes, somebody else filled them, and the paint for the
// repairs never quite matched.
void plasterWall(vec2 w,float tired,bool big,Soil s,inout Mat o){
    Cut c;
    if(big)c=endless(PLAIN,w,s.wide.a);else c=photo(PLAIN,w,vec2(1.,0.),vec2(0.),1.);
    o.base*=mix(vec3(dot(c.tone,GRAY)),c.tone,.4)*.90;
    o.slope=c.slope*.55;
    o.rough+=.18*c.gloss;
    // The roller has left its skin of tiny bumps.
    closer(PLAIN,w,.8,o);
    if(!big)return;
    // No plasterer ever got a wall quite flat. Light from the side shows every stroke of his board.
    if(pixel<.020)o.slope+=(smeared(0.,w,vec2(.94,.34),3.7,.17).ra-.5)*.070*smoothstep(.020,.010,pixel);
    // Lighter and darker coats.
    o.base*=1.+.09*(s.wide.a-.5)+.05*(s.wide.r-.5);
    // Repairs: one place in every two or three square metres.
    vec2 S=vec2(1.9,1.35),cell=floor(w/S);
    float h=hash(cell+6.1),k=hash(cell.yx*1.9+2.7);
    if(h>.52){
        vec2 half_=vec2(.05+.24*k*k,.04+.17*fract(k*7.3));
        vec2 at=w-(cell+.5)*S-(vec2(fract(h*31.),fract(k*17.))-.5)*(S-2.*half_)*.8;
        at+=.016*(s.m.xy-.5);
        vec2 d=abs(at)-half_+.03;
        float far=length(max(d,0.))+min(max(d.x,d.y),0.)-.03;
        float in_=smoothstep(.006,-.010,far);
        o.base*=mix(1.,fract(h*13.7)<.5?.90:1.085,in_);
        o.rough=mix(o.rough,o.rough*.80,in_);
        o.slope*=1.-.7*in_;
        o.lift+=.0008*in_;
    }else if(h>.27){
        // Holes of a shelf or a sign that is gone, in a pair.
        vec2 at=w-(cell+.25+.5*vec2(fract(h*31.),fract(k*17.)))*S;
        at.x=abs(at.x)-.04-.16*k;
        float r=length(at);
        float hole=smoothstep(pixel,-pixel,r-.0038);
        float plug=smoothstep(.013,.010,r+.004*(s.m.g-.5));
        if(fract(h*57.)<.5)o.base*=1.+.16*plug;     // filled
        else{o.gap=max(o.gap,hole);o.base*=1.-.14*plug*(1.-hole);}
    }
}

// Where trolleys and shoes knocked against a wall. Not everywhere: something hit it here five
// times, and never two metres further. Every such place shows its own piece of the mask.
// Returns the damage, and the scratches that lead up to it.
vec2 knocks(vec2 w,float up,float number,float tired,Soil s){
    vec2 all_=vec2(0.);
    for(int i=0;i<2;i++){
        float C=i==0?1.9:2.7,x=w.x/C+.37*float(i),id=floor(x);
        float h=hash(vec2(id+float(i)*31.,number+.7)),k=hash(vec2(number*1.3+5.,id*1.7+float(i)));
        if(h>.48+.36*tired)continue;
        vec2 half_=vec2(.12+.34*fract(k*9.1),.05+.11*fract(h*11.3));
        // At the height of a shoe, or of the corner of a trolley.
        float high=fract(k*5.3)<.4?.16+.14*fract(h*23.):.62+.30*fract(h*23.);
        vec2 at=vec2((fract(x)-.5)*C-(fract(h*47.)-.5)*(C-2.*half_.x)*.9,up-high);
        float near=1.-smoothstep(.15,1.,length(at/half_));
        if(near<=0.)continue;
        vec2 turn=fract(k*29.)<.5?vec2(.940,.342):vec2(-.966,.259);
        vec4 mask=stains(1.,w+vec2(h,k)*17.,turn,.75+.8*fract(h*5.7));
        all_.x=max(all_.x,over(mask.g,.30*near,.05));
        all_.y=max(all_.y,near*smoothstep(.55,.95,drawn(1.,w+vec2(k,h)*13.,vec2(1.,0.),vec2(2.6,.55)).g));
    }
    return all_*(1.-fuzzy);
}

// Walls are painted in two tones, the way it is done where many people pass: a tough gloss up
// to the hip, plaster above it, and a line between the two that belongs to the storey.
// Trolleys have scraped it, and the damp lifts it off. The top storeys and their guests are
// spared.
void dado(vec2 w,float up,float number,float storey,bool home,float tired,Soil s,inout Mat o){
    if((!home&&storey>3.5)||up<0.||up>1.3)return;
    // In Lethe House it is what was left in the pot, a little darker.
    vec3 gloss=col.rgb*vec3(.50,.47,.45),mark=col.rgb*.32;
    if(!home){
        gloss=storey<.5?vec3(.145,.20,.21):storey<1.5?vec3(.175,.225,.28):storey<2.5?vec3(.165,.235,.20):vec3(.115,.13,.15);
        mark=storey<.5?vec3(.52,.40,.14):storey<1.5?vec3(.42,.46,.49):storey<2.5?vec3(.40,.10,.085):vec3(.53,.31,.10);
    }
    // Nobody pulled a straight line along the whole building.
    float edge=1.12+.0035*(s.m.g-.5)+.004*sin(w.x*1.7);
    float top=home?.02:.06;
    float under=clamp((edge-up)/px.y+.5,0.,1.);
    float coat=clamp((edge+top-up)/px.y+.5,0.,1.);
    if(coat<=0.)return;
    vec2 knock=knocks(w,up,number,tired,s);
    // Flakes in a band of damp above the floor.
    float damp=smoothstep(.55,.95,s.wide.b*.7+s.wide.a*.3)*smoothstep(1.,.1,up)*tired;
    float off=over(s.flake.r-.06*s.m.r,.24*damp,.012)*(1.-fuzzy);
    float gone=max(off,knock.x*.85);
    float rubber=knock.y*.9;
    vec3 paint=mix(mark,gloss,under)*(1.+.14*(s.wide.a-.5)+.06*(s.m.a-.5));
    paint*=1.-.55*rubber;
    // Plaster shows, and it is as dirty as the rest after all these years. Along the rim the
    // paint has begun to lift.
    vec3 below=o.base*mix(vec3(.90),vec3(.66,.62,.56)*(.80+.45*s.m.r),off);
    float cover=coat*(1.-gone);
    o.base=mix(mix(o.base,below,coat),paint,cover);
    // Gloss paint: brush marks across, greasy and wiped in turns.
    float shine=.32+.10*tired+.10*(s.flake.b-.5)+.20*rubber+.18*max(0.,s.dirt.b-.6);
    o.rough=mix(o.rough,shine,cover);
    o.slope=mix(o.slope,o.slope*.45+vec2(0.,(s.flake.b-.5)*.012),cover);
    o.lift+=.0011*rise(edge+top-up,px.y)*(1.-gone);
}

// What protects the corners of walls: angles of steel where beds are pushed around them, and
// yellow and black paint in the cellar, for those who drive there. Not every corner has it, but
// both sides of a corner have the same.
void cornerGuard(vec3 N,vec2 w,float up,bool cellar,Soil s,inout Mat o){
    bool east=abs(N.x)>.6;
    vec2 to=east?rim.zw:rim.xy;
    float side=min(to.x,to.y);
    if(side>.075||up<.13||up>1.55)return;
    float shift=to.y<to.x?to.y:-to.x;
    vec2 corner_=p.xz+(east?vec2(0.,shift):vec2(shift,0.));
    float h=hash(floor(corner_*2.+.25)+floor(p.y*.2+.1)*13.);
    if(cellar){
        if(h<.55)return;
        float on=clamp((.070+.004*(s.m.g-.5)-side)/pixel+.5,0.,1.)*clamp((1.25-up)/pixel+.5,0.,1.);
        float gone=smoothstep(.50,.66,s.dirt.g*.55+s.m.a*.45+.25*smoothstep(.02,.0,side));
        float stripe=clamp((abs(fract((up+side)/.17)-.5)-.25)*.17/pixel+.5,0.,1.);
        o.base=mix(o.base,mix(vec3(.050,.048,.045),vec3(.36,.25,.055),stripe)*(.75+.4*s.m.r),on*(1.-gone));
        o.rough=mix(o.rough,.62,on*(1.-gone));
        o.lift+=.0008*rise(.070-side,pixel)*(1.-gone);
        return;
    }
    if(h<.18)return;
    float on=clamp((.048-side)/pixel+.5,0.,1.)*clamp((1.42-up)/pixel+.5,0.,1.);
    Cut c=photo(STEEL,w.yx,vec2(1.,0.),vec2(h),1.);
    o.base=mix(o.base,vec3(.40,.41,.42)*dot(c.tone,GRAY),on);
    o.metal=mix(o.metal,.92,on);
    o.rough=mix(o.rough,.40+.34*c.gloss+.12*smoothstep(.5,.95,s.dirt.b),on);
    o.slope=mix(o.slope,c.slope*.25,on);
    o.lift+=.0016*rise(.048-side,pixel)*rise(1.42-up,pixel);
    float r=length(vec2(side-.027,(abs(fract((up-.2)/.38)-.5))*.38));
    o.gap=max(o.gap,on*.8*seam(abs(r-.0062),.0009,pixel));
}

// The walls between desks: cloth over boards, in frames of aluminium. People have leaned chairs
// against it, brushed past it for years, and pinned up whatever they had to remember.
void partition(vec2 w,float up,float number,float tired,Soil s,inout Mat o){
    const float S=1.2;
    float id=floor(w.x/S),x=w.x-id*S,h=hash(vec2(id,number+2.3));
    Cut c=photo(PILE,w,vec2(.707,.707),vec2(0.),.22);
    float gray=dot(c.tone,GRAY);
    // Two sorts of thread, one lighter than the other.
    vec3 cloth=mix(vec3(dot(col.rgb,GRAY)),col.rgb,.55)*vec3(.40,.415,.445)*(.88+.22*h);
    // Two pieces, one above the other, with a groove at the height of the desk.
    float belt=up-.76;
    if(belt<0.)cloth*=vec3(.80,.79,.80);
    float worn=smoothstep(1.0,.45,up)*(.35+.65*s.wide.r);
    o.base=cloth*mix(1.,gray*gray,.85)*(1.+.10*(s.wide.a-.5));
    o.base=mix(o.base,vec3(dot(o.base,GRAY))*vec3(1.12,1.05,.95),.45*worn);
    o.rough=.97-.10*worn;
    float d=min(min(rim.x,rim.y),min(rim.z,rim.w)),post=min(x,S-x);
    // It is drawn over foam and dips towards every edge.
    vec2 ends=abs(n.x)>.6?rim.xy:rim.zw;
    float side=x/S*2.-1.,down=min(ends.x,belt<0.?-belt:9.),over_=min(ends.y,belt<0.?9.:belt);
    o.slope=c.slope+vec2(sign(side)*pow(abs(side),14.),exp(-min(over_,ends.y)/.035)-exp(-min(down,belt<0.?9.:belt)/.035))*.42;
    o.slope+=(vec2(s.wide.a,s.wide.r)-.5)*.05;
    // Paper and small coloured notes, on a pin or a strip of tape. They have been there for a while.
    if(up>.55&&d>.16&&post>.10){
        vec2 S2=vec2(.34,.40),cell=floor(w/S2);
        float a=hash(cell+number+6.7),b=hash(cell.yx*1.9+4.4+number);
        if(a>.42+.45*fract(h*5.3)){
            bool sheet=b>.45;
            vec2 half_=sheet?vec2(.105,.1485):vec2(.038);
            vec2 at=w-(cell+.5)*S2-(vec2(fract(a*31.),fract(b*17.))-.5)*(S2-2.*half_)*.7;
            float lean=(fract(a*77.)-.5)*(sheet?.10:.30);
            at+=vec2(-at.y,at.x)*lean;
            vec2 e=half_-abs(at);
            float on=clamp(min(e.x,e.y)/pixel+.5,0.,1.);
            Mat note=o;
            note.base=(sheet?vec3(.44,.43,.39):fract(b*9.)<.6?vec3(.47,.41,.19):vec3(.42,.27,.27))*(.80+.25*fract(b*23.));
            note.metal=0.;note.gap=0.;note.slope=vec2(0.);
            // Letters, forms, flyers and notes.
            float what=floor(fract(a*57.)*4.);
            printed(vec2(at.x+half_.x,half_.y-at.y),half_*2.,((!sheet?7.:what<.5?0.:what<2.5?1.:3.)+.05+.9*fract(b*41.))/8.,false,s,note);
            o.base=mix(o.base*(1.-.45*smoothstep(-.010,.0,min(e.x,e.y)+.003)),note.base,on);
            o.rough=mix(o.rough,note.rough,on);
            o.slope=mix(o.slope,note.slope+vec2(at.x,.4*at.y)*(sheet?.7:2.6)*(fract(a*5.)-.3),on);
            float pin=smoothstep(.0045+pixel*.5,.0045-pixel*.5,length(at-vec2(0.,half_.y-.011)));
            o.base=mix(o.base,vec3(.32,.05,.04),pin);
            o.rough=mix(o.rough,.35,pin);
        }
    }
    float frame=max(clamp((.021-d)/pixel+.5,0.,1.),clamp((.0125-post)/pixel+.5,0.,1.));
    Cut m=photo(STEEL,w,vec2(1.,0.),vec2(0.),1.);
    o.base=mix(o.base,vec3(.36,.37,.38)*dot(m.tone,GRAY),frame);
    o.rough=mix(o.rough,.42+.3*m.gloss,frame);
    o.metal=.9*frame;
    o.slope*=1.-frame;
    o.gap=max(o.gap,.95*seam(abs(belt),.0035,px.y)*(1.-frame));
    o.gap=max(o.gap,max(.85*seam(abs(d-.021),.0012,pixel),max(.85*seam(abs(post-.0125),.0012,pixel),.9*seam(post,.0010,pixel))));
}

// Concrete as it came out of the formwork: sheets of plywood, a hole wherever a rod held the
// two sides together, and rust that ran out of some of them.
void formwork(vec2 w,bool big,Soil s,inout Mat o){
    if(!big){
        Cut c=photo(FORMWORK,w,vec2(1.,0.),vec2(0.),1.);
        o.base*=mix(vec3(dot(c.tone,GRAY)),c.tone,.5);
        o.slope=c.slope*.9;
        o.rough+=.2*c.gloss;
        closer(FORMWORK,w,.9,o);
        return;
    }
    const vec2 S=vec2(2.5,1.25);
    vec2 g=w-vec2(0.,.3),cell=floor(g/S),at=g-cell*S,e=min(at,S-at);
    float h=hash(cell+5.3),k=hash(cell.yx*1.3+9.7);
    Cut c=photo(FORMWORK,at,k>.5?vec2(1.,0.):vec2(-1.,0.),vec2(h,k),1.);
    float gray=dot(c.tone,GRAY);
    o.base*=mix(vec3(gray),c.tone,.55)*(.88+.22*h);
    o.slope=c.slope*.9;
    o.rough+=.2*c.gloss-.12*k;
    closer(FORMWORK,w,.9,o);
    // Cement squeezed out between the sheets and left a ragged ridge.
    float joint=seams(e,.0022+.007*max(0.,s.m.a-.55));
    o.slope+=bevel(at,e,S,.010)*.35;
    o.gap=max(o.gap,joint*.6);
    // Tie holes, two by two.
    vec2 t=abs(at-S*.5)-vec2(.92,.33);
    float id=hash(cell*3.+step(S*.5,at)+.9);
    float r=length(t);
    float cone=smoothstep(pixel,-pixel,r-.024),deep_=smoothstep(pixel,-pixel,r-.011);
    if(id<.45){                                     // closed with a plug, not quite flush
        o.base*=1.+.10*cone;
        o.gap=max(o.gap,.7*seam(abs(r-.024),.0012,pixel));
        return;
    }
    o.slope-=cone*(1.-deep_)*t*sign(at-S*.5)/max(r,.004)*.7;
    o.base*=1.-.25*cone;
    o.gap=max(o.gap,deep_);
    if(id>.72){
        float down=at.y<.625?.295-at.y:.955-at.y;
        float run=smoothstep(.028,.004,abs(t.x+.010*(s.m.r-.5)+.006*sin(at.y*31.)))*smoothstep(.62*id,.0,down)*step(0.,down);
        o.base=mix(o.base,RUST*(.6+.8*gray),run*.60*(.35+s.m.r));
    }
}

// Dirt every wall collects: splashes at the foot, hands beside doors and switches, and water
// that came down from somewhere `above`.
void wallDirt(vec2 w,float up,float above,float number,float tired,float touched,Soil s,inout Mat o){
    // A black line where the mop ends, and splashes above it.
    float low=max(up,0.),there=step(-.05,up);
    float foot=over(s.m.g,.85*exp(-low/.13)*tired,.25)*there;
    float d=.42*foot+.55*exp(-low/.022)*there*(.4+.6*s.m.a);
    // Grease and skin.
    float hand=touched*(.35+.40*s.m.a+.45*smoothstep(.45,.95,s.dirt.b));
    d=max(d,.36*hand);
    o.rough=mix(o.rough,min(o.rough,.44),.7*hand);
    // A thin even film, more of it high up where nobody wipes.
    d+=.14*tired*(s.m.a-.35)*smoothstep(1.,2.4,up);
    o.base=mix(o.base,o.base*vec3(.40,.35,.28)+GRIME*.22,clamp(d,0.,.85));
    // Leaks: a few places in a row of walls, and nothing in between. Water comes down in
    // threads, each as far as it lasted, and takes what it dissolved with it.
    const float C=1.45;
    float id=floor(w.x/C),h=hash(vec2(id,number)),k=hash(vec2(number+3.,id*1.7));
    if(h>.72-.16*tired){
        float x=fract(w.x/C),long_=.35+2.6*k;
        float thread=stains(0.,vec2(w.x,number*1.73+k),vec2(1.,0.),.55).r;
        float reach=long_*(.10+.90*thread*thread)*smoothstep(.04,.40,x)*smoothstep(.96,.60,x)*tired;
        float run=smoothstep(reach,reach*.35,above)*step(.02,reach);
        run*=.40+.60*smoothstep(.35,.85,drawn(1.,w,vec2(1.,0.),vec2(.62,2.9)).r);
        float what=fract(h*37.);
        vec3 stain=what<.60?o.base*vec3(.50,.45,.38):what<.82?mix(o.base*.6,RUST,.45):mix(o.base,CHALK*.8,.40);
        o.base=mix(o.base,stain,.62*run);
        o.rough=mix(o.rough,what<.60?.88:.7,.5*run);
    }
}

// --- ceilings -------------------------------------------------------------

// Offices and laboratories hide their pipes above mineral tiles in a grid of white rails.
// Water has left brown rings on some, and some are gone. `eyeWay` is the line of sight
// across, up and into the ceiling, for looking up into the holes.
void hungCeiling(vec2 q,vec3 eyeWay,float tired,Soil s,inout Mat o,inout float dark){
    const float S=.6,rail=.0125;
    vec2 cell=floor(q/S),at=q-cell*S,e=min(at,S-at);
    float h=hash(cell+3.3),k=hash(cell.yx*1.9+7.1);
    if(h>.982-.012*tired&&min(e.x,e.y)>rail){
        // One is missing. Follow the line of sight up to what is above it.
        vec2 there=at+eyeWay.xy/max(eyeWay.z,.05)*.42;
        float side=1.-step(0.,min(min(there.x,there.y),min(S-there.x,S-there.y)));
        float pipe=smoothstep(.07,.05,abs(there.x-S*.4))*.8+smoothstep(.035,.02,abs(there.y-S*.7))*.5;
        o.base=mix(vec3(.05,.052,.055)+.10*pipe,vec3(.050,.050,.047),side);
        o.rough=.95;
        dark=.80;
        return;
    }
    Cut c=photo(PLAIN,at,vec2(1.,0.),vec2(h,k),.5);
    o.base*=dot(c.tone,GRAY)*(.90+.15*h);
    o.base*=1.-.16*step(.55,s.m.r)*(1.-smoothstep(.002,.007,pixel));     // pinholes
    o.rough=.96;
    // The older they are, the more they sag.
    o.slope=c.slope*.5+(at-S*.5)*.10*k*k+(vec2(h,k)-.5)*.02;
    // A leaking pipe stains several tiles at once, and every tile soaks up a different amount:
    // the outline jumps from one to the next. Elsewhere a single one has a small ring.
    const float L=3.1;
    vec2 pipe_=floor(q/L);
    float l=hash(pipe_+vec2(2.9,8.1)),m=hash(pipe_.yx*1.3+vec2(4.7,.6)),r=9.;
    if(l>.80)r=length(q-(pipe_+.32+.36*vec2(m,fract(l*37.)))*L)/(.40+.52*fract(m*13.))+.42*(h-.5);
    else if(k>.985)r=length(at-S*vec2(.15+.7*fract(h*13.),.15+.7*fract(h*29.)))/(.07+.25*fract(k*41.));
    if(r<1.4&&fract(h*51.)>.12){                        // some have been replaced since
        vec4 far=smeared(0.,q,vec2(.6,.8),1.1,.03);
        r+=.34*(far.r-.5)+.26*(far.a-.5);
        float in_=smoothstep(1.02,.97,r);
        // It dries from the outside, and leaves a rim each time.
        float ring=in_*smoothstep(.84,.98,r)+.55*smoothstep(.56,.64,r)*smoothstep(.68,.65,r)+.35*smoothstep(.27,.34,r)*smoothstep(.38,.35,r);
        o.base*=mix(vec3(1.),vec3(.80,.68,.50),clamp((.14+.34*fract(h*7.))*in_+.60*ring*(.45+.8*s.m.r),0.,1.));
    }
    // The rails: painted metal, with a dark line where the tile rests on them.
    vec2 on=clamp((rail-e)/px+.5,0.,1.);
    float bar=max(on.x,on.y);
    o.base=mix(o.base,col.rgb*1.12*(.92+.16*s.m.a),bar);
    o.rough=mix(o.rough,.5,bar);
    o.slope*=1.-bar;
    o.gap=max(o.gap,.75*seams(abs(e-rail),.002));
}
// Metal trays with open joints, in the lobby and the archive.
void trayCeiling(vec2 q,Soil s,inout Mat o){
    const vec2 S=vec2(1.5,.5);
    vec2 cell=floor(q/S),at=q-cell*S,e=min(at,S-at);
    float h=hash(cell+8.3),k=hash(cell.yx*1.7+2.2);
    Cut c=photo(STEEL,at,vec2(1.,0.),vec2(h,k),1.);
    o.base*=dot(c.tone,GRAY)*(.88+.22*h);
    o.rough=.52+.3*c.gloss+.10*(s.m.r-.5);
    o.slope=c.slope*.2+(vec2(h,k)-.5)*.045+bevel(at,e,S,.006)*.5;
    if(k>.30){
        vec2 hole=(fract(at/.018)-.5)*.018;
        o.base*=1.-.75*mix(smoothstep(pixel,-pixel,length(hole)-.0038),.14,smoothstep(.004,.013,pixel));
    }
    // Dust hangs along the joints, drawn there by the air.
    o.base*=1.-.22*exp(-min(e.x,e.y)/.05)*s.m.r;
    o.gap=max(o.gap,seams(e,.004));
}
// Plaster overhead, for guests and for tenants. It cracks, and the storey above has a bath.
void plasterCeiling(vec2 q,float tired,Soil s,inout Mat o){
    Cut c=endless(PLAIN,q,s.wide.a);
    float gray=dot(c.tone,GRAY);
    o.base*=gray;
    o.slope=c.slope*.5;
    float crack=smoothstep(.55,.95,s.flake.g)*smoothstep(.45,.75,s.wide.r);
    // Each time the bath ran over, the water dried from the outside and left a brown line.
    float r=blot(q+1.7,4.3,.86-.42*tired,1.15,s);
    if(r<1.1){
        float wet=smoothstep(1.,.97,r);
        float line_=smoothstep(.90,.985,r)*wet+.7*smoothstep(.10,.0,abs(r-.70))+.5*smoothstep(.07,.0,abs(r-.47));
        o.base*=mix(vec3(1.),vec3(.70,.60,.46),clamp(.35*wet+.60*line_,0.,1.));
        // Where it was wettest the paint came down.
        float off=over(s.flake.r,.55*smoothstep(.62,.20,r)*tired,.02);
        o.base=mix(o.base,vec3(.34,.33,.31)*gray,.7*off);
        o.lift-=.0011*off;
    }
    o.gap=max(o.gap,crack*.6*tired);
}

// --- metal ----------------------------------------------------------------

// Grooves of a brush, all of them level, no two alike. Gone where a pixel covers several.
float groove(float y,float size,float step_){
    float n=floor(y/size),f=fract(y/size);
    return (mix(hash(vec2(n,7.3)),hash(vec2(n+1.,7.3)),f*f*(3.-2.*f))-.5)*smoothstep(.7,.25,step_/size);
}
// Which way the four edges of a face are: left, right, below and above, along T and B.
vec4 border(vec3 N){
    if(abs(N.y)>.7)return N.y>0.?rim.zwyx:rim.zwxy;
    if(abs(N.x)>.6)return N.x>0.?rim.wzxy:rim.zwxy;
    return N.z>0.?rim:rim.yxzw;
}
// Galvanised sheet: air ducts, gutters, the backs of machines. Molten zinc freezes into flowers
// as wide as a finger. Each mirrors another part of the room, so they turn bright and dark as
// one walks past. `r` is border(), and every section of a duct is a face of its own.
void zincSheet(vec2 w,vec4 r,vec2 eyeWay,float tired,bool below,Soil s,inout Mat o){
    vec2 g=w*vec2(53.,42.),low=floor(g-.5);
    float best=9.,who=0.,fine=smoothstep(.011,.003,pixel);
    if(fine>0.)for(int i=0;i<4;i++){
        vec2 c=low+vec2(mod(float(i),2.),float(i/2));
        float h=hash(c+9.1),k=hash(c.yx*1.7+3.3);
        vec2 to=g-c-.5-.62*(vec2(h,k)-.5);
        float d=dot(to,to)-.22*fract(h*71.);
        if(d<best){best=d;who=fract(k*313.);}
    }
    float a=who*6.283;
    vec2 size=vec2(r.x+r.y,r.z+r.w);
    float own=hash(floor(size*97.)+floor(vec2(p.y,dot(p,vec3(.7,0.,.7)))*.4));
    Cut c=photo(STEEL,w,vec2(cos(a),sin(a)),vec2(who),.6);
    o.base*=(.90+.16*own)*(1.+.20*(who-.5)*fine)*mix(1.,dot(c.tone,GRAY),.25);
    o.metal=.72;
    o.rough=.42+.10*c.gloss+.07*(who-.5)*fine;
    o.slope=vec2(cos(a),sin(a))*.036*fine+c.slope*.08;
    // Sheet is never flat. A crease from corner to corner keeps it from booming.
    vec4 sag=smeared(0.,w,vec2(.8,.6),2.3,.22);
    o.slope+=(sag.rg-.5)*.13;
    vec2 t=vec2(r.x,r.z)-size*.5,part=abs(t)/size;
    if(min(size.x,size.y)>.16&&max(size.x,size.y)<2.2){
        float cross_=(part.x-part.y)*min(size.x,size.y);
        o.slope+=sign(t)*mix(vec2(0.,.030),vec2(.030,0.),smoothstep(-.007,.007,cross_));
        // The fold where the sheet was closed.
        float fold=abs(min(r.z,r.w)-.017);
        o.lift+=.0016*rise(.0045-fold,pixel);
        o.gap=max(o.gap,.55*seam(abs(fold-.0055),.0007,pixel)*step(r.z,r.w));
    }
    // What it mirrors is hardly known, but whatever leans another way shows something else.
    o.base*=clamp(1.+2.3*dot(o.slope,eyeWay),.68,1.4);
    // White rust where it was wet, brown runs from the joints, and dust.
    float edge=min(min(r.x,r.y),min(r.z,r.w));
    float pale=over(s.wide.b*.55+s.m.b*.45,(.16+.20*smoothstep(.16,.0,edge))*tired,.18);
    o.base=mix(o.base,vec3(.47,.48,.47)*(.55+dot(o.base,GRAY)),.42*pale);
    o.metal*=1.-.8*pale;
    o.rough=mix(o.rough,.88,pale);
    float film=smoothstep(.30,.95,s.wide.a*.55+s.m.a*.35+s.wide.r*.10)*tired;
    o.base=mix(o.base,GRIME*1.5,.30*film);
    o.metal*=1.-.45*film;
    o.rough=mix(o.rough,.80,.7*film);
    float drip=below?smoothstep(.70,.95,s.m.g)*smoothstep(.12,.0,min(r.x,r.y)):over(s.dirt.r,.16*tired,.25)*smoothstep(.9,.0,r.w);
    o.base=mix(o.base,mix(GRIME,RUST,.45),.55*drip);
    o.rough=mix(o.rough,.85,drip);
}
// Bare steel is brushed and shows every hand. Painted steel chips, and rusts from there.
// The gloss tells which it is: whatever is polished is bare. Whole walls are made of plates,
// and every plate has its own shade and its own slight tilt. `along` is true where the brush
// went up and down.
void metalSheet(vec2 w,float gloss,float tired,bool wet,bool big,bool along,float touched,Soil s,inout Mat o){
    vec2 move=vec2(0.),lean=vec2(0.);
    float shade=1.;
    if(big){
        const vec2 S=vec2(1.25,2.35);
        vec2 cell=floor(w/S),at=w-cell*S,e=min(at,S-at);
        move=vec2(hash(cell+4.1),hash(cell.yx*1.3+6.6));
        shade=.90+.18*move.x;
        lean=(move-.5)*.020+bevel(at,e,S,.006)*.55;
        // Screws along the upright edges.
        vec2 t=vec2(e.x-.030,(abs(fract(at.y/.47)-.5))*.47);
        float r=length(t);
        float head=smoothstep(pixel*.5,-pixel*.5,r-.0075);
        o.gap=max(max(o.gap,.95*seams(e,.0022)),max(.75*seam(abs(r-.0082),.0011,pixel),head*.8*seam(abs(t.x*.5+t.y*.87),.0009,pixel)));
        o.lift+=.0015*rise(.0075-r,pixel);
    }
    o.base*=shade;
    if(gloss<.77){
        Cut c=photo(STEEL,calm,vec2(1.,0.),move,1.);
        // Brushed along one direction. The fine grooves stretch every highlight across them, and
        // no groove is as long as the sheet.
        float to=along?w.x:w.y,step_=along?px.x:px.y;
        float brush=(.55*groove(to,.0013,step_)+.40*groove(to,.0061,step_)+.28*groove(to,.043,step_))*(.8+.4*s.m.a);
        vec2 stroke=drawn(0.,calm,along?vec2(0.,1.):vec2(1.,0.),vec2(2.3,.024)).ra-.5;
        vec4 soft=smeared(0.,calm,vec2(.6,.8),1.9,.16);
        if(!big)stroke*=.5;             // a pot is turned, not ground by hand
        o.base*=mix(1.,dot(c.tone,GRAY),.30)*(1.+.22*brush+.20*stroke.x+.08*stroke.y);
        o.metal=.92;
        // A cloth leaves arcs, and hands leave dull spots where one takes hold of it. A film of fat
        // settles on the rest. None of it ends sharply, because it was wiped, if only once, but
        // some of it ran down first.
        o.rough=gloss*.52+.12*c.gloss+.12*brush+.06*stroke.y+.05*(s.flake.b-.5);
        o.rough+=(big?touched:.25)*.16*smoothstep(.45,1.,s.dirt.b);
        brushed=.62;
        float fat=smoothstep(.34,.66,soft.b)*tired;
        float run=abs(n.y)<.5&&spot.x>0.?smoothstep(.55,1.,s.dirt.r)*fat*fat:0.;     // not on doors
        o.base*=mix(vec3(1.),vec3(.78,.71,.60),min(.40*fat+.30*run,1.));
        o.rough+=.07*fat+.09*run;
        o.metal*=1.-.18*fat-.18*run;
        o.slope=c.slope*.08+lean+(along?vec2(brush*.09,0.):vec2(0.,brush*.09));
        // Thin sheet is never quite flat, and a mirror shows it.
        o.slope+=(soft.rg-.5)*.055;
        closer(STEEL,w,.22,o);
        o.base*=1.+.30*smoothstep(.45,.95,s.flake.g)*(1.-fuzzy);
        return;
    }
    // Rust starts along the edges and at the foot, where water stays and paint is thinnest.
    float edge=min(min(rim.x,rim.y),min(rim.z,rim.w));
    float zone=over(s.wide.b*.6+s.m.b*.4,((wet?.30:.10)+.30*smoothstep(.22,.0,edge+.10*(s.m.r-.5)))*tired,.12);
    Cut c=photo(ENAMEL,w,vec2(1.,0.),move+vec2(.2,.4),1.);
    float eaten=smoothstep(.10,.45,c.tone.r-c.tone.g)*zone;
    float gray=dot(c.tone,GRAY);
    o.base*=mix(1.+(gray-1.)*.6,gray,zone);
    o.rough=gloss*.52+.25*c.gloss+.07*(s.m.a-.5)+.07*(s.flake.b-.5);
    // Paint lies smooth on rolled steel. Only the rust below it makes it rough.
    o.slope=c.slope*mix(.11,.85,zone)+lean;
    closer(ENAMEL,w,.35,o);
    // Chips down to the grey primer and the steel.
    // Mostly along the edges, where things meet it.
    float knock=s.dirt.g*(.70+.36*smoothstep(.30,.02,edge+.12*(s.m.r-.5)));
    float chip=smoothstep(.62,.86,knock)*smoothstep(.30,.62,s.wide.a+.2*tired);
    float steel=smoothstep(.80,1.,knock)*chip;
    o.lift-=.0005*chip;
    o.base=mix(o.base,mix(o.base*.5+vec3(.13,.125,.12),vec3(.36,.37,.38),steel),chip*.75);
    o.metal=.75*steel;
    o.rough=mix(o.rough,mix(.8,.42,steel),chip);
    o.base=mix(o.base,mix(vec3(.12,.058,.030),RUST,clamp(gray*1.1-.35,0.,1.)),max(eaten,chip*zone*.8));
    o.rough=mix(o.rough,.94,eaten);
    // What the rain washed out of the rust.
    o.base=mix(o.base,mix(o.base*.6,RUST,.45),.55*over(s.dirt.r,.30*zone*tired,.25));
}

// Nobody polishes the steel that people walk on. Soles make it dull and grey.
void trodden(Soil s,inout Mat o){
    float dull=.45+.55*s.m.r;
    o.base=mix(o.base*(1.-.30*dull),GRIME,.22*dull);
    o.rough=max(o.rough,.48+.24*dull);
    o.metal*=1.-.45*dull;
    brushed*=.4;
}

// --- everything -----------------------------------------------------------

// Nothing has a perfectly sharp edge. Corners are a little round and catch the light, paint
// is knocked off there, and concrete and plaster crumble. `bend` turns the normal, in the
// world.
void worn(vec3 N,int i,float fresh,Soil s,inout vec3 bend,inout Mat o){
    // The two directions along the face, in the order fittings.rs builds it.
    vec3 a=abs(N),U=a.zxy,W=a.yzx;
    vec4 step_=fwidth(rim);         // how much of the face one pixel covers
    float d=rim.x,wide_=step_.x;vec3 out_=-U;
    if(rim.y<d){d=rim.y;wide_=step_.y;out_=U;}
    if(rim.z<d){d=rim.z;wide_=step_.z;out_=-W;}
    if(rim.w<d){d=rim.w;wide_=step_.w;out_=W;}
    if(d>.10)return;
    // Thin strips have thin edges.
    float thin=min(rim.x+rim.y,rim.z+rim.w);
    // Stone is broken, wood is planed, and sheet of steel is folded around a radius of its own.
    float wide=clamp(thin*.12,.0015,i==0||i==1||i==7?.013:i==9||i==11?.0045:.009);
    // Crumbled ones are not straight either.
    if(i==0||i==7)d+=.008*(s.m.r-.5)*step(.3,thin);
    // From afar the edge is narrower than a pixel. Then it gets weaker, not wider.
    // Narrower than three pixels it would break up into dashes, and so it would if the
    // outermost pixel depended on how much of it the face covers.
    float round_=max(wide,wide_*3.);
    float seen_=wide/round_;
    float near=1.-smoothstep(0.,round_,max(d,wide_));
    bend+=out_*near*.95*seen_;
    if(thin<.05)return;
    float bite=s.m.a*.45+s.m.g*.35+s.dirt.g*.45;
    if(i==8||i==9||i==11){
        // Paint rubbed down to the metal, brightest on the very edge.
        float bare=smoothstep(.42,.70,bite+.34*near-.16)*(1.-smoothstep(.003,.017,d))*fresh;
        o.base=mix(o.base,vec3(.40,.41,.42)*(.7+.5*s.m.r),bare*.62*mix(.45,1.,seen_));
        o.rough=mix(o.rough,.36,bare);
        o.metal=mix(o.metal,.9,bare);
    }else if(i==4){
        float bare=smoothstep(.50,.76,bite+.22*near-.10)*(1.-smoothstep(.004,.026,d))*fresh;
        o.base=mix(o.base,o.base*1.55+vec3(.035,.025,.015),bare*.7);
        o.rough=mix(o.rough,.75,bare);
    }else if(i<2||i==7||i==5||i==2){
        // A crumbled edge shows the pale, dull core.
        float deep_=(i==0||i==1?.050:.020)*fresh;
        float chip=smoothstep(.0,.08,bite-.50-.42*smoothstep(0.,deep_,d))*step(d,deep_*1.2);
        o.base=mix(o.base,mix(vec3(.30,.29,.27),vec3(.44,.42,.39),s.m.r),chip*.60);
        o.base*=1.-1.4*chip*(1.-chip);
        bend+=out_*chip*.40;
        o.rough=mix(o.rough,.92,chip);
    }
}
