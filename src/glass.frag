#version 120
// The glass of windows: what is mirrored in it, what sticks to it, and what one sees through
// it. glass.glsl has the optics, panes.rs says what kind of window this is.
//
// Nothing here lays a veil over the whole pane. What gives glass away is small and sharp:
// pictures of lamps that slide over it, a band of white enamel so that nobody walks into it,
// wire, dust in the corners, drops on the outside, and old glass that bends what is behind.
uniform float lampShown[10];    // see glass.glsl
#define GLASS_LAMP(i) lampShown[i]
// SHARED_LIGHT
// SHARED_GLASS
varying vec3 p;
varying vec4 at;                // metres from the middle of the pane, and half its size
varying vec3 who;               // its middle along the window and above the floor; its number
uniform vec3 eye,weather;       // weather: the clock
uniform vec3 facing;            // which way the glass faces, towards the eye
uniform vec4 style;             // kind of glass, print, dust, 1 if panes stand edge to edge
uniform vec4 wet;               // rain on this side, on the other, mist, extra mirror of a coated pane
uniform vec4 worn;              // finger marks, scratches, 1 for the stamp of toughened glass
uniform vec3 boxLow,boxHigh;    // the room in front of it
uniform vec4 small;             // where the small picture of that room lies (outlook.rs)
uniform vec4 seat;              // the place it was taken from; how much of the light is on now
uniform vec4 beyond;            // light of the room behind it, and how sheltered that is
uniform vec4 rear;              // where the small picture of what is behind the glass lies
uniform vec4 life;              // how much of the light behind it is on now
uniform vec4 screen;            // 1 / size of the picture; z: 1 if there is one of what is behind;
                                // w: how much to use of the true mirror picture
uniform vec3 part;              // that picture fills this part of its texture; size of a texel
uniform vec4 turn;              // where along and up in the pane lead in the picture
uniform vec4 lay;               // the frame covers this much of a pane; size of the window; side
uniform vec3 cut;               // x: 1 to keep only what one cannot see through, for its distance
uniform sampler2D wear,behind,deep,mirrored,signs,outlooks;
// Neon signs in front of the window: middle and half width, direction and half height,
// place in the picture of neon.rs, and the two colours with their brightness.
#define SIGNS 3
uniform vec4 signAt[SIGNS],signAlong[SIGNS],signArea[SIGNS],signOne[SIGNS],signTwo[SIGNS];
// Those behind it: middle and size in square metres, and colour. They sparkle in the drops.
uniform vec4 gleamAt[SIGNS],gleamOf[SIGNS];
// Words on the glass (enamel.rs): middle along the window and above the floor, and half their
// size; place in the picture of neon.rs; colour and ink: 0 enamel, 1 gold leaf, 2 a sticker
// with white letters, 3 one with dark letters, 4 the back of a sticker.
#define WORDS 2
uniform vec4 wordAt[WORDS],wordArea[WORDS],wordInk[WORDS],stamp;


float hash(float n){return fract(sin(n*12.9898)*43758.5453);}
float hash(vec2 q){vec3 t=fract(vec3(q.xyx)*.1031);t+=dot(t,t.yzx+33.33);return fract((t.x+t.y)*t.z);}
vec2 hash2(vec2 q){vec3 t=fract(vec3(q.xyx)*vec3(.1031,.1030,.0973));t+=dot(t,t.yzx+33.33);return fract((t.xx+t.yz)*t.zy);}
// A smooth random line: one hill or valley for every step of x.
float wander(float x){float i=floor(x),f=x-i;return mix(hash(i),hash(i+1.),f*f*(3.-2.*f));}
// How much of a pixel lies within `half_` metres of a line that is `d` away. `px`: size of
// the pixel. A line thinner than a pixel gets paler and does not flicker.
float stroke(float d,float half_,float px){
    return clamp((half_-abs(d))/px+.5,0.,1.)*min(1.,2.*half_/px);
}
// The same for lines that repeat. From afar only their average is left.
float comb(float x,float pitch,float half_,float px){
    float d=(fract(x/pitch)-.5)*pitch;
    return mix(stroke(d,half_,px),2.*half_/pitch,smoothstep(.45,.95,px/pitch));
}
float dots(vec2 q,vec2 pitch,float r,vec2 px){
    vec2 d=(fract(q/pitch)-.5)*pitch;
    float soft=max(px.x,px.y);
    float one=clamp((r-length(d))/soft+.5,0.,1.)*min(1.,3.1*r*r/(soft*soft)+.2);
    return mix(one,3.14159*r*r/(pitch.x*pitch.y),smoothstep(.45,.95,max(px.x/pitch.x,px.y/pitch.y)));
}

// What is printed on the glass so that nobody walks into it. White enamel, burnt in. It is
// the handwriting of the company: nerves and memories, a little different on every storey.
// `q`: metres along the window, and above the floor. `low`: where the pane begins.
float printed(float what,vec2 q,float low,vec2 px){
    if(what<.5||q.y<.3||q.y>1.9)return 0.;
    if(what<1.5){
        // An impulse that runs along a nerve, drawn by many short strokes.
        const float pitch=.0135;
        float x=(floor(q.x/pitch)+.5)*pitch;
        float s=fract(x/3.4+.21)*3.4;
        float up=.013+.150*exp(-pow((s-1.62)/.036,2.))+.034*exp(-pow((s-1.38)/.075,2.))+.050*exp(-pow((s-1.98)/.120,2.));
        float down=.013+.070*exp(-pow((s-1.70)/.034,2.))+.030*exp(-pow((s-1.555)/.025,2.));
        // The nerve is never quite silent.
        up+=.008*hash(floor(x/pitch));down+=.008*hash(floor(x/pitch)+7.);
        float y=q.y-1.22;
        float body=clamp((up-y)/px.y+.5,0.,1.)*clamp((down+y)/px.y+.5,0.,1.);
        // Its neighbours were recorded as well, above and below it like the lines of a score.
        const float row_=.054;
        for(int i=0;i<2;i++){
            float n=floor(y/row_+.5)-float(i),far=abs(n);
            if(n==0.||far>3.)continue;
            float loud=smoothstep(.52,.80,texture2D(wear,vec2(x*.31+n*.13,n*.37+.11),-9.).r);
            float high=.0055-.0008*far+.0045*hash(floor(x/pitch)+n*17.)+.058*loud*loud;
            float h=y-n*row_;
            body=max(body,(.95-.14*far)*clamp((high-h)/px.y+.5,0.,1.)*clamp((high*.55+h)/px.y+.5,0.,1.));
        }
        return comb(q.x,pitch,.0024,px.x)*body;
    }
    if(what<2.5){
        // Offices: lines with gaps like a script, thicker towards the middle. Between two full
        // ones, or it would look like a strip of fog from the other end of the room.
        const float pitch=.021;
        float edge=stroke(abs(q.y-1.2285)-.2205,.0026,px.y);
        float n=floor(q.y/pitch),y=(n+.5)*pitch;
        if(abs(y-1.2285)>.205)return edge;
        float thick=.0022+.0028*smoothstep(.21,.0,abs(y-1.2285));
        float long_=.7+1.9*hash(n*3.7);
        float gap=abs(fract(q.x/long_+hash(n))-.5)*long_;
        return max(edge,comb(q.y,pitch,thick,px.y)*clamp((gap-.030)/px.x+.5,0.,1.));
    }
    if(what<3.5){
        // Labs: a grid of dots, large at the bottom, gone at the top.
        const vec2 pitch=vec2(.024,.0415);
        float r=.0070*smoothstep(1.72,1.04,q.y)*smoothstep(.72,.90,q.y);
        if(r<.0004)return 0.;
        return min(1.,dots(q,pitch,r,px)+dots(q+pitch*.5,pitch,r,px));
    }
    if(what<4.5){
        // The archive: punched tape, the oldest memory there is.
        const float pitch=.024;
        float row=(q.y-1.16)/pitch;
        float edge=stroke(q.y-1.125,.0016,px.y)+stroke(q.y-1.363,.0016,px.y);
        if(row<0.||row>8.)return edge;
        float on=step(.52,hash(floor(vec2(q.x/pitch,row))));
        float r=abs(row-3.5)<.5?.0032:.0075*on;
        return edge+(r>0.?dots(vec2(q.x,q.y-1.16),vec2(pitch),r,px):0.);
    }
    if(what<5.5){
        // The garden: blades of grass. Below a high window they grow out of the frame.
        float y=q.y-max(.86,low);
        float x=q.x+.55*y*y;
        const float pitch=.019;
        float n=floor(x/pitch);
        float tall=.13+.44*hash(n)*hash(n*.37+2.)+.10*sin(n*.09)*sin(n*.031+1.);
        float thin=.0021*(1.-y/tall)+.0006;
        return y<0.||y>tall?0.:comb(x,pitch,thin,px.x)*.9;
    }
    if(what<6.5){
        // The penthouse: gold leaf. Half suns between two lines, one next to the other.
        const float wide=.29,turn_=.2094;
        float y=q.y-1.08,soft=max(px.x,px.y);
        float edge=stroke(y,.0042,px.y)+stroke(y-.172,.0042,px.y);
        if(y<0.||y>.172)return edge;
        vec2 d=vec2((fract(q.x/wide)-.5)*wide,y);
        float r=length(d);
        float rays=comb(atan(d.x,d.y)*r,turn_*r,.0007+.0165*r,soft)*clamp((.128-r)/soft+.5,0.,1.)*clamp((r-.046)/soft+.5,0.,1.);
        return min(1.,edge+rays+stroke(r-.141,.0024,soft)+stroke(r-.036,.0020,soft));
    }
    if(what<7.5){
        // A room for talks: bars that get thinner upwards and downwards, narrow enough to
        // look through.
        const float pitch=.026;
        float n=(floor(q.y/pitch)+.5)*pitch;
        float thick=.0043*smoothstep(.33,.02,abs(n-1.25));
        return thick<.0004?0.:comb(q.y,pitch,thick,px.y);
    }
    // Security: slanted bars between two lines.
    float edge=stroke(q.y-1.10,.0022,px.y)+stroke(q.y-1.25,.0022,px.y);
    float in_=clamp((q.y-1.118)/px.y+.5,0.,1.)*clamp((1.232-q.y)/px.y+.5,0.,1.);
    return edge+in_*comb(q.x+q.y*.8,.046,.0105,px.x+px.y*.8);
}

// Dots against slipping on glass that one walks on. They swell and fade in rings around the
// middle of the floor, like the iris of an eye. `q`: metres from the middle.
float tread(vec2 q,vec2 px){
    const float pitch=.034;
    vec2 g=(floor(q/pitch)+.5)*pitch;
    float far=length(g);
    float ring=.5+.5*sin(far*5.2-1.1*sin(atan(g.y,g.x)*8.)*smoothstep(1.,4.,far));
    float r=.0060*smoothstep(.16,.90,ring);
    return r<.0012?0.:dots(q,vec2(pitch),r,px);
}

// Lettering and stickers. rgb: their colour, a: how much of the pixel they cover.
vec4 written(vec2 q,vec2 px,out float gold){
    vec4 sum=vec4(0.);
    gold=0.;
    for(int i=0;i<WORDS;i++){
        if(wordAt[i].z<=0.)continue;
        vec2 size=max(wordAt[i].zw,vec2(1e-3)),d=(q-wordAt[i].xy)/size;
        vec2 uv=mix(wordArea[i].xw,wordArea[i].zy,clamp(d*.5+.5,0.,1.));
        // The picture knows how far a point is from the edge of a letter, and how much of
        // it is letter on average, for a look from afar.
        float texel=length(vec2(dFdx(uv.x),dFdy(uv.x)))*2048.,soft=clamp(texel*.035,.02,.5);
        vec4 s=texture2D(signs,uv);
        float body=mix(smoothstep(.5-soft,.5+soft,s.r),s.a,smoothstep(1.5,3.,texel));
        float ink=wordInk[i].a;
        vec2 rim=(1.-abs(d))*size;
        float in_=clamp(rim.x/px.x+.5,0.,1.)*clamp(rim.y/px.y+.5,0.,1.);
        vec4 one=vec4(wordInk[i].rgb,body*in_);
        if(ink>1.5){
            // Paper, a little worn at the edge.
            float torn=.0035*texture2D(wear,q*3.1).r;
            float paper=clamp((min(rim.x,rim.y)-torn)/max(px.x,px.y)+.5,0.,1.);
            vec3 letters=ink<2.5?vec3(.62):vec3(.02);
            one=vec4(ink>3.5?vec3(.30,.29,.26):mix(wordInk[i].rgb,letters,one.a),paper);
        }else if(ink>.5)gold=max(gold,one.a);
        sum=mix(sum,vec4(one.rgb,1.),one.a);
    }
    if(sum.a>0.)sum.rgb/=sum.a;
    return sum;
}

// Greasy hands: fingers that touched the glass here and there at the height of a hand, and
// slipped. Some only wiped along it.
float touched(vec2 q,float many){
    vec2 cell=vec2(.53,.42),g=vec2(q.x,q.y-1.0)/cell;
    float id=floor(g.x),h=hash(id*3.1+7.);
    if(g.y<0.||g.y>1.||h>many)return 0.;
    vec2 d=(vec2(fract(g.x),g.y)-vec2(.35+.3*hash(id+1.3),.4+.3*hash(id+2.1)))*cell;
    float lean=(hash(id+4.7)-.5)*1.6,slip=hash(id+8.9);
    d=vec2(cos(lean)*d.x+sin(lean)*d.y,cos(lean)*d.y-sin(lean)*d.x);
    float sum=0.;
    for(int i=0;i<4;i++){
        float n=float(i),firm=hash(id*1.7+n*2.3);
        vec2 f=d-vec2((n-1.5)*.0205,.024-.008*abs(n-1.3)*abs(n-1.3)-.006*firm);
        float tip=smoothstep(1.,.35,length(f/vec2(.0082,.0115)))*step(.25,firm);
        float smear=smoothstep(1.,.0,abs(f.x+.12*f.y)/.0095)*smoothstep(.004,-.012,f.y)*smoothstep(-.05-.10*slip,-.01,f.y);
        sum=max(sum,max(tip*(1.-.6*slip),.6*slip*smear)*(.4+.6*firm));
    }
    return sum;
}
// Somebody wanted to look out and wiped the dirt aside with a sleeve: two short strokes that
// cross at the height of a face. An arm turns around its elbow, so each is a bow. x: how clean
// it is there, y: dirt that was pushed aside, most of it to where the stroke ends.
vec2 wiped(vec2 q,vec2 half_,float seed,vec2 rough){
    float who_=hash(seed*1.3+2.);
    if(who_<.35)return vec2(0.);
    vec2 sum=vec2(0.),mid=vec2((hash(seed*2.1+1.)-.5)*half_.x*.9,(who_-.55)*half_.y*.7);
    for(int k=0;k<2;k++){
        float n=float(k),a=hash(seed*1.7+n*3.7+3.),b=hash(seed*2.9+n*5.9+4.);
        float far=.36+.34*a,wide=.055+.040*b,lean=(b-.5)*1.3+(n-.5)*1.1;
        vec2 up_=vec2(sin(lean),cos(lean)),d=q-mid+up_*far+(vec2(b,a)-.5)*.14;
        float r=length(d),across=abs(r-far)/wide+.7*(rough.x-.5);
        if(across>1.5||dot(d,up_)<0.)continue;
        // What the cloth has left runs along the stroke.
        float round_=(d.x*up_.y-d.y*up_.x)/r,end_=round_*(a<.5?-1.:1.)+.35*(rough.y-.5);
        vec4 left=texture2D(wear,vec2(r*2.7,round_*.09+n*.37+seed));
        across+=.8*(left.r-.5);
        end_+=.20*(left.g-.5);
        float long_=smoothstep(-.52,-.30,end_)*smoothstep(.44,.36,end_);
        sum.x=max(sum.x,long_*smoothstep(1.05,.65,across)*(.45+1.1*(left.b-.25)));
        sum.y=max(sum.y,max(.35*long_*smoothstep(.22,.0,abs(across-1.05)),smoothstep(.09,.0,abs(end_-.43))*smoothstep(1.,.5,across))*smoothstep(.35,.60,rough.y));
    }
    return clamp(sum,0.,1.);
}
// Scratches: keys, belts and buckles, a few strokes next to each other.
float scratched(vec2 q,vec2 px){
    float sum=0.,soft=max(px.x,px.y);
    const vec2 cell=vec2(.33,.27);
    for(int k=0;k<3;k++){
        float n=float(k);
        vec2 g=q/cell+n*vec2(7.31,3.17),id=floor(g),d=(g-id-.5)*cell;
        float h=hash(id+n*1.7),a=(hash(id+n+5.)-.5)*2.6;
        if(h<.5)continue;
        d=vec2(cos(a)*d.x+sin(a)*d.y,cos(a)*d.y-sin(a)*d.x);
        d.y+=d.x*d.x*(h-.75)*5.;
        float row=clamp(floor(d.y/.009+.5),-1.,1.),m=hash(id+row*3.3+n);
        float half_=.025+.07*m,long_=smoothstep(half_,half_*.2,abs(d.x-.03*(m-.5)));
        sum=max(sum,step(.3,m)*long_*stroke(d.y-row*.009-.003*(m-.5),.0006*(.25+long_),soft));
    }
    return sum;
}

// Where the most water comes down it keeps to a bed of its own, from top to bottom. These
// strands still show from the other end of a hall, when drops have long become too small.
// xy: place in it, across from -1 to 1 and how it leans up or down, z: how much of the pixel it
// covers, w: half its width.
vec4 strand(vec2 q,float many,float seed,float px,float t){
    const float apart=.21;
    float n=floor(q.x/apart);
    vec2 g=hash2(vec2(n,seed*97.));
    if(g.x>many*.80)return vec4(0.);
    // It falls straight, until a grain of dust sends it to the side.
    float k=q.y*(2.3+1.9*g.y)+g.y*37.,step_=floor(k),id=n*7.3+seed*11.;
    float to=mix(hash(step_+id),hash(step_+1.+id),smoothstep(.66,.98,k-step_));
    float d=q.x-(n+.5)*apart-.090*(to-.5);
    if(abs(d)>.022)return vec4(0.);
    d-=.014*(wander(q.y*9.+id)-.5);
    // Water does not flow evenly. It hangs in long drops, with thin places between them, and
    // all of that creeps down.
    float y=q.y*27.+t*.35+id*3.,thick=wander(y);
    float half_=.0009+.0040*smoothstep(.22,.95,thick)+.0008*wander(y*3.1);
    return vec4(clamp(d/half_,-1.,1.),(wander(y+1.)-thick)*.9+.35*(wander(y*2.3+5.)-.5),stroke(d,half_,px)*mix(.28,1.,smoothstep(.12,.62,thick)),half_);
}

// Water on the outside of a window. xy: place in the drop, -1 to 1, z: how much of the pixel
// is water. `big`: how many pixels the drop is wide, half of it. `flows`: how much of the water
// is a strand and no drop. Small drops hang. A few large ones run, wait, and run again, and
// leave a track.
vec3 water(vec2 q,float many,float seed,vec2 px,float t,bool lies,out float big,out float flows){
    vec3 sum=vec3(0.);
    float soft=max(px.x,px.y);
    big=0.;flows=0.;
    // The wind throws it against the glass in gusts, here more and there less.
    float drops=min(1.,many*1.25)*(lies?1.:smoothstep(.22,.68,texture2D(wear,q*vec2(.61,.23)+seed*3.).r));
    for(int k=0;k<3;k++){
        // Beads, heavy ones, and close to the eye the fine spray between them.
        float size=k==0?.021:k==1?.058:.0105;
        if(k==2&&soft>.0017)break;
        vec2 c=q/size+seed*17.+float(k)*5.3,id=floor(c),f=c-id-.5;
        vec2 both_=hash2(id);
        float h=both_.x,g=both_.y;
        if(h>drops*(k==1?.52:.84))continue;
        // Large ones grow until they are too heavy.
        float age=k==1?fract(t*.021+g):1.;
        float r=(k==0?.045+.090*g*g:k==1?.042+.042*g*g:.055+.035*g)*sqrt(age)*size;
        vec2 d=(f-(vec2(fract(h*91.7),fract(g*57.3))-.5)*.7)*size;
        float far=length(d);
        if(far>r*1.35+soft)continue;
        // No two have the same outline. Heavy ones hang down a little.
        vec2 e=d/max(far,1e-6),two=vec2(e.x*e.x-e.y*e.y,2.*e.x*e.y),odd=fract(vec2(h,g)*vec2(23.1,31.9))-.5;
        d.y*=d.y>0.?.82:1.04;
        d*=1.+.32*dot(two,odd)+.18*(two.x*e.x-two.y*e.y)*(odd.x+odd.y);
        float s=length(d)/r;
        float body=clamp((1.-s)*r/soft+.5,0.,1.)*min(1.,r/soft)*(k==1?smoothstep(1.,.93,age):1.);
        sum=mix(sum,vec3(d/r,1.),body);
        big=mix(big,r/soft,body);
    }
    if(lies){
        // Nothing runs on a skylight. Every drop that arrives sends out a small ring.
        for(int k=0;k<2;k++){
            vec2 c=q/.19+float(k)*3.7,id=floor(c);
            float h=hash(id),beat=t*(1.1+.9*h)+h*17.,n=floor(beat),ph=beat-n;
            vec2 d=(c-id-.5-(vec2(hash(id+n*.37),hash(id+n*.73+5.))-.5)*.6)*.19;
            float r=length(d);
            float ring=smoothstep(.0045,.0,abs(r-.006-.05*sqrt(ph)))*(1.-ph)*(1.-ph)*many;
            sum=mix(sum,vec3(d/max(r,1e-4),1.),ring*step(hash(id+n*1.91),.7)*min(1.,.004/soft));
        }
        big=9.;
        return sum;
    }
    // The ones that run.
    const float wide=.115;
    float col=floor(q.x/wide),h=hash(col+seed*13.);
    if(h<many*.85){
        // It is straight for a while and swerves where it met another drop.
        float bent_=sin(q.y*7.3+h*40.),x=(col+.5+.45*(hash(col+3.3+seed)-.5))*wide+.0055*bent_*bent_*bent_+.0012*sin(q.y*41.+h*11.);
        if(abs(q.x-x)<.0095){
            const float tall=3.4;
            float pace=.045+.05*hash(col*1.7+seed);
            float ph=fract(t*pace+h*9.);
            // Stick and slip: it stands nearly still, then rushes on.
            float way=ph-.95*sin(ph*31.4159)/31.4159;
            float head=2.2-tall*way;         // height above the middle of the pane
            vec2 d=vec2(q.x-x,q.y-head);
            float r=.0034+.0016*hash(col+9.1);
            float s=length(vec2(d.x,d.y*(d.y>0.?.55:.9)))/r;
            float body=clamp((1.-s)*r/soft+.5,0.,1.)*min(1.,r/soft);
            sum=mix(sum,vec3(d/r*vec2(1.,.7),1.),body);
            big=mix(big,r/soft,body);
            // The track: a thin film that breaks up into beads. It has taken the others along.
            if(d.y>0.){
                sum.z*=1.-smoothstep(.0095,.0055,abs(d.x))*smoothstep(1.7,.5,d.y);
                float left=smoothstep(.75,.0,d.y);
                float film=stroke(d.x,.0017*left,px.x)*smoothstep(.30,.02,d.y)*.7;
                float n=floor(q.y/.017+h),bead=(fract(q.y/.017+h)-.5)*.017;
                float br=.0024*left*(.3+.7*hash(n+col*7.));
                float bs=length(vec2(d.x,bead))/max(br,1e-4);
                film=max(film,clamp((1.-bs)*br/soft+.5,0.,1.)*min(1.,br/soft)*step(.0004,br));
                film*=1.-sum.z;
                sum=mix(sum,vec3(d.x/.0028,0.,1.),film);
                big=mix(big,.0020/soft,film);
                flows=film/max(sum.z,1e-3);
            }
        }
    }
    vec4 bed=strand(q,many,seed,px.x,t);
    if(bed.z>0.){
        sum=mix(sum,vec3(bed.xy,1.),bed.z);
        big=mix(big,bed.w/soft,bed.z);
        flows=mix(flows,1.,bed.z/max(sum.z,1e-3));
    }
    return sum;
}

// Between the drops the water hangs together and runs down in lanes. They bend what is behind
// them to the side, so that lights behind a wet window are never quite still. z: how much of
// it there is.
vec3 film(vec2 q,float t,float px){
    // A lane is a finger wide. Finer things belong to the texture and not to water.
    vec4 a=texture2D(wear,vec2(q.x*1.27,q.y*.105+t*.008),clamp(3.2-log2(max(px*650.,1.)),1.5,3.2));
    return vec3((a.r-.5)*3.,(a.g-.5)*.5,smoothstep(.35,.62,a.b));
}

// The room or the street in front of the window, blurred, as it was seen from one place. Where
// the mirrored line of sight meets a wall decides which part of it to take.
vec3 surroundings(vec3 r,vec3 U,vec3 W,vec3 N){
    vec3 away=vec3(greaterThan(r,vec3(0.)));
    vec3 wall=mix(boxLow,boxHigh,away)-p;
    vec3 far=max(wall*sign(r),vec3(.05))/max(abs(r),vec3(1e-4));
    vec3 q=p+r*min(far.x,min(far.y,far.z))-seat.xyz;
    vec3 d=vec3(dot(q,U),dot(q,W),max(dot(q,N),0.));
    d/=abs(d.x)+abs(d.y)+d.z+1e-5;
    vec4 c=texture2D(outlooks,small.xy+(vec2(d.x+d.y,d.x-d.y)*.5+.5)*small.zw);
    if(small.z<=0.)c=vec4(room.rgb*(.30+.12*r.y),1.-room.a);
    return c.rgb*seat.w+c.a*nightAir(r);
}

// Old glass was drawn from a tub and is never quite flat. How it leans at a point, about -1
// to 1: long soft waves, mostly one above the other.
vec2 ream(vec2 q,float seed){
    vec2 s=vec2(.30,1.)*cos(q.y*6.7+q.x*1.3+seed*2.1);
    s+=vec2(-.45,.70)*cos(q.y*13.1-q.x*3.7+seed*3.7);
    s+=vec2(.75,.35)*cos(q.x*8.9+q.y*3.1+seed*1.3);
    s+=vec2(.16,.42)*cos(q.y*25.7+q.x*4.9+seed*5.9);
    return s*.42;
}

// Neon signs in front of the window, each a flat picture at its place in the street.
vec3 neon(vec3 r){
    vec3 sum=vec3(0.);
    for(int i=0;i<SIGNS;i++){
        if(signOne[i].a<=0.)break;
        vec3 along=signAlong[i].xyz,out_=vec3(-along.z,0.,along.x);
        float to=dot(r,out_);
        float t=dot(signAt[i].xyz-p,out_)/(to<0.?min(to,-1e-4):1e-4);
        vec3 d=p+r*t-signAt[i].xyz;
        vec2 q=vec2(dot(d,along)/max(signAt[i].w,1e-3),d.y/max(signAlong[i].w,1e-3));
        vec2 uv=mix(signArea[i].xw,signArea[i].zy,clamp(q*.5+.5,0.,1.));
        vec4 s=texture2D(signs,uv);
        if(t<=0.||abs(q.x)>1.||abs(q.y)>1.)continue;
        vec3 tint=mix(signOne[i].rgb,signTwo[i].rgb,s.b);
        sum+=tint*(smoothstep(.42,.58,s.r)*smoothstep(.25,.6,s.a)*2.6+s.g*.35)*signOne[i].a;
    }
    return sum;
}

// An old crack that runs in from the side and splits once. Somebody has put tape over it.
// x: how much of the pixel it covers, y: how the glass leans next to it, z: tape.
vec3 cracked(vec2 q,vec2 half_,float seed,vec2 px){
    float s=hash(seed+2.7)<.5?-1.:1.,h=hash(seed+5.1);
    vec2 d=vec2(half_.x-s*q.x,q.y-half_.y*(1.1*h-.55));
    float lean=(hash(seed+8.3)-.5)*1.3-.9*(h-.5),long_=min(half_.x*1.7,.75+.8*hash(seed+1.9));
    d=vec2(cos(lean)*d.x+sin(lean)*d.y,cos(lean)*d.y-sin(lean)*d.x);
    float t=d.x,soft=max(px.x,px.y);
    float c=.022*sin(t*5.3+seed*3.)+.007*sin(t*15.+seed*7.)+.0022*sin(t*61.);
    float one=d.y-c,thin=smoothstep(long_,long_*.55,t)*step(-.05,t);
    float line=stroke(one,.0009+.0010*thin,soft)*step(t,long_);
    float from=long_*.34,u=t-from,two=one-u*(h<.5?-.62:.62)-.16*u*u;
    line=max(line,stroke(two,.0012,soft)*step(0.,u)*step(u,long_*.42)*.8);
    // It glints here and there, where its face catches the light.
    line*=thin*(.35+.65*smoothstep(-.3,.9,sin(t*23.+seed*5.)+.6*sin(t*71.)));
    float tape=0.;
    for(int k=0;k<2;k++){
        vec2 e=vec2(t-long_*(k==0?.24:.60),one-(k==0?0.:.03));
        e=abs(vec2(e.x+.18*e.y,e.y))-vec2(.024,.085+.025*h);
        tape=max(tape,clamp(.5-max(e.x,e.y+.003*sin(e.x*900.+seed))/soft,0.,1.));
    }
    return vec3(line,sign(one)*thin*smoothstep(.22,.0,abs(one)),tape);
}

// Where one looks to through a drop. Light is bent where it enters the water and once more on
// the round side of the drop, up to 30 degrees altogether. The short formula follows Snell's
// law closely. `s`: place in the drop, -1 to 1.
vec3 bent_by(vec2 s,vec3 v,vec3 U,vec3 W){
    return normalize(-v-(U*s.x+W*s.y)*(.24+.36*dot(s,s)));
}
vec3 behind_(vec3 way,vec3 N,vec3 U,vec3 W){
    vec3 o=vec3(dot(way,U),dot(way,W),max(-dot(way,N),0.));
    o/=abs(o.x)+abs(o.y)+o.z+1e-5;
    vec4 c=texture2D(outlooks,rear.xy+(vec2(o.x+o.y,o.x-o.y)*.5+.5)*rear.zw);
    return rear.z>0.?c.rgb*life.x+c.a*nightAir(way):beyond.rgb*.5;
}
// Every drop is a small lens. It shows what lies behind the window upside down, and lamps and
// signs there as bright points. `fine`: 1 if it is large enough for a picture. From afar it is
// a mere point that gathers the light of all it can see. A strand of water (`flows`) is round
// only across. It throws light to the sides, so it is bright at the height of every lamp.
vec3 lens_(vec2 s,float fine,float flows,vec3 v,vec3 N,vec3 U,vec3 W){
    vec3 way=bent_by(s*fine,v,U,W),sum=vec3(0.);
    if(fine>0.)sum=behind_(way,N,U,W)*(1.4*fine);
    vec2 aside=mix(vec2(0.,.8),vec2(.8,0.),step(.5,flows));
    if(fine<1.)sum+=(behind_(bent_by(aside,v,U,W),N,U,W)+behind_(bent_by(-aside,v,U,W),N,U,W))*(.7-.7*fine);
    float from=mix(.60,.955,fine),to_=mix(1.,.996,fine),much=mix(.42,1.,fine),line=flows*(1.-fine);
    for(int i=0;i<LAMPS;i++){
        float reach=lampAt[i].w;
        if(reach<=0.)break;
        vec3 to=lampAt[i].xyz-p;
        float d2=dot(to,to),ahead=dot(to,way);
        if(ahead<=0.||d2>reach*reach||ahead*ahead<from*from*d2)continue;
        float fade=1.-d2*d2/(reach*reach*reach*reach),near_=smoothstep(from,to_,ahead*inversesqrt(d2));
        if(line>0.)near_=mix(near_,5.*smoothstep(.10,.01,abs(dot(to,W)*inversesqrt(d2)+v.y+.3*s.y))*smoothstep(.60,.80,ahead*inversesqrt(d2)),line);
        sum+=lampColor[i].rgb*fade*fade/(1.+.32*d2)*3.6*much*near_;
    }
    for(int i=0;i<SIGNS;i++){
        if(gleamAt[i].w<=0.)break;
        vec3 to=gleamAt[i].xyz-p;
        float d2=dot(to,to)+1e-3,ahead=dot(to,way);
        if(ahead<=0.||ahead*ahead<(from-.02)*(from-.02)*d2)continue;
        float near_=smoothstep(from-.02,to_,ahead*inversesqrt(d2));
        // A sign is no point: it shows in a strand over the whole of its height.
        if(line>0.)near_*=mix(1.,1.3*smoothstep(.10,.01,abs(to.y*inversesqrt(d2)+v.y+.3*s.y)-.5*sqrt(gleamAt[i].w/d2)),line);
        sum+=gleamOf[i].rgb*(34.*gleamAt[i].w/(d2+34.*gleamAt[i].w))*1.6*much*near_;
    }
    return sum;
}

// What is there for a moment, flashlights and explosions, shines on whatever sticks to the
// glass. A flashlight that points at it is mirrored as well.
void sudden(vec3 N,vec3 v,vec3 r,inout vec3 front,inout vec3 back,inout vec3 image){
    if(torchAt[0].w>0.){
        front+=torchLight(p,N,N,vec3(3.14159),vec3(0.),1.);
        back+=torchLight(p,-N,-N,vec3(3.14159),vec3(0.),1.);
        for(int i=0;i<TORCHES;i++){
            vec3 d=torchAt[i].xyz-p;
            float ahead=dot(d,r),miss=length(d-r*ahead),soft=max(fwidth(miss),.002);
            float into=smoothstep(.55,.97,-dot(normalize(d),torchDir[i]));
            if(torchAt[i].w<=0.||dot(d,N)<=0.||ahead<=0.)continue;
            float glare=smoothstep(.30,.0,miss);
            image+=TORCH_COLOR*torchAt[i].w*into*(9.*clamp((.030-miss)/soft+.5,0.,1.)*min(1.,.060/soft)+.16*glare*glare*glare);
        }
    }
    if(glareAt.w>0.){
        vec3 to=glareAt.xyz-p;
        float d2=max(dot(to,to),.04),fade=max(0.,1.-d2/(glareAt.w*glareAt.w)),side=dot(to,N)*inversesqrt(d2);
        vec3 light=glareColor*(fade*fade/(1.+.32*d2));
        front+=light*max(side,0.);
        back+=light*max(-side,0.);
    }
}

void main(){
    // Between its corners a number that is the same everywhere still wobbles in the last
    // digit, and hash() would turn that into noise.
    float number=floor(who.z*64.+.5)/64.;
    // panes.rs adds 16 to the number of a pane with a crack.
    bool split=number>8.;
    if(split)number-=16.;
    vec3 v=eye-p;
    float dist=length(v);
    v/=dist;
    vec3 N=facing;
    bool lies=abs(N.y)>.5;
    vec3 U=abs(N.x)>.5?vec3(0.,0.,1.):vec3(1.,0.,0.),W=lies?vec3(0.,0.,1.):vec3(0.,1.,0.);
    float face=max(dot(N,v),.001),kind=style.x;
    vec2 px=max(fwidth(at.xy),vec2(1e-5)),q=at.xy+who.xy;

    // --- What nobody can see through ---
    float leaf;
    vec4 word=written(q,px,leaf);
    float enamel=lies?0.:printed(style.y,q,q.y-at.y-at.w+lay.x-.02,px)*.93;
    float gold=step(5.5,style.y)*step(style.y,6.5);
    if(style.y>9.5)enamel=.80*tread(q,px);
    float wire=0.;
    if(kind>1.5){
        // Two threads twisted around each other where they meet.
        vec2 w=q+.0013*vec2(sin(q.y*31.+number*9.),sin(q.x*37.+number*5.)),wpx=px;
        // Diamonds in the station, squares everywhere else.
        if(lay.w>.5){
            w=vec2(w.x+w.y,w.x-w.y)*.7071;
            wpx=vec2(length(px)*.75);
        }
        // From afar it is drawn a little too thick, or nobody would see it.
        const float pitch=.034;
        vec2 thick=clamp(wpx*.28,.0009,.0021);
        float a=comb(w.x,pitch,thick.x,wpx.x),b=comb(w.y,pitch,thick.y,wpx.y);
        wire=1.-(1.-a)*(1.-b);
        vec2 knot=(fract(w/pitch)-.5)*pitch;
        wire=max(wire,clamp((.0028-length(knot))/max(wpx.x,wpx.y)+.5,0.,1.)*smoothstep(.3,.1,max(wpx.x,wpx.y)/pitch));
    }
    // A skylight is a grid of iron bars with panes in between.
    float bar=0.,flank=0.;
    if(style.y>8.5&&style.y<9.5){
        vec2 cell=2.*at.zw/max(vec2(1.),floor(2.*at.zw/vec2(.62,1.6)+.5));
        vec2 d=(fract((at.xy+at.zw)/cell+.5)-.5)*cell;
        vec2 one=clamp((vec2(.021)-abs(d))/px+.5,0.,1.);
        bar=max(one.x,one.y);
        flank=one.x>=one.y?d.x/.021:d.y/.021;
    }
    if(cut.x>.5){
        if(max(max(enamel,word.a),max(bar,wire))<.55)discard;
        gl_FragColor=vec4(0.);
        return;
    }

    // Metres to where the frame covers the glass: at the sides, below and above. Does this
    // side of the pane end at the wall, or at the next pane?
    float end=step(lay.y-.05,abs(who.x+sign(at.x)*at.z));
    float side=at.z-abs(at.x)-lay.x*max(end,1.-style.w);
    float down=at.y+at.w-lay.x,up=at.w-at.y-lay.x;
    float edge=min(side,min(down,up));

    // --- Its shape ---
    // No pane stands exactly like the next, so what they mirror breaks at every joint.
    vec2 bend=(vec2(hash(number),hash(number+3.1))-.5)*.0075,lens=vec2(0.);
    if(kind<.5){
        // Rollers carried it while it was hot.
        bend+=vec2(.0006*sin(at.x*3.1+number),.0011*sin(at.y*23.+number*6.28));
    }else{
        // What is behind old glass swims as one walks by.
        lens=ream(q,number);
        bend+=lens*(kind<1.5?.017:.007);
        lens*=kind<1.5?.0085:.0030;
    }
    float runs_=0.,rain=max(wet.x,wet.y);
    if(rain>0.&&!lies){
        vec3 w=film(q+number,weather.x,px.x);
        lens+=w.xy*.0100*rain;
        bend+=w.xy*.012*wet.x;
        runs_=w.z*rain;
    }
    vec3 crack=vec3(0.);
    if(split){
        crack=cracked(at.xy,at.zw-lay.x,number,px);
        bend+=crack.y*vec2(.006,.010);
        lens+=crack.y*vec2(.0015,.0035);
    }

    // --- What is mirrored ---
    float share=glassMirror(face);
    share+=wet.w*(1.-share);
    vec3 r=reflect(-v,normalize(N+U*bend.x+W*bend.y));
    vec3 image,front,back,veil;
    glassLamps(p,N,v,r,image,front,back,veil);
    vec2 here=gl_FragCoord.xy*screen.xy;
    vec3 sharp=image*glassShine(share);
    image=sharp;
    if(screen.w<1.)image+=surroundings(r,U,W,N)+neon(r);
    if(screen.w>0.){
        // The true picture. Thick glass has a second face a little further back, and what
        // it mirrors lies next to the first picture.
        vec2 slide=2.*(bend.x*turn.xy+bend.y*turn.zw)*.75;
        vec3 flat_=(v-N*face)/face;
        vec2 ghost=(dot(flat_,U)*turn.xy+dot(flat_,W)*turn.zw)*(kind<.5?.030:.008)/dist;
        // Two places next to each other for each of the two, or thin things look like beads.
        vec2 end_=vec2(part.x)-part.yz,a=(here+slide)*part.x,b=a-ghost*part.x,to_a=part.yz*vec2(.9,.5),to_b=part.yz*vec2(-.5,.9);
        vec4 one=.5*(texture2D(mirrored,clamp(a+to_a,part.yz,end_))+texture2D(mirrored,clamp(a-to_a,part.yz,end_)));
        vec4 two=.5*(texture2D(mirrored,clamp(b+to_b,part.yz,end_))+texture2D(mirrored,clamp(b-to_b,part.yz,end_)));
        // That picture knows nothing brighter than white paper in the sun of a screen. A lamp
        // is many times brighter, which is why one sees it in glass at all. At a flat angle
        // it must not outshine the lamp itself.
        // The small lights that people wear are no lamps. mirrored.rs marks people in the
        // fourth channel.
        float worn_=smoothstep(1.2,2.5,max(one.a,two.a));
        vec3 both=.55*one.rgb+.45*two.rgb;
        float strong=max(both.r,max(both.g,both.b)),sure=smoothstep(.05,.30,strong);
        both=mix(both*mix(1.,glassShine(share),smoothstep(.8,1.8,strong)),min(both,vec3(.9)),max(worn_,glassNear));
        // That picture is small, and a lamp far back in the room is only a smear in it. But it
        // tells that nothing stands in front of the lamp, which is then drawn sharp.
        both=max(both,sharp*sure);
        image=mix(image,both,screen.w);
    }
    sudden(N,v,r,front,back,image);
    vec3 fall=front*.318+room.rgb,behindFall=back*.318+beyond.rgb;

    // --- What makes it dirty ---
    // Dust: in the lower corners, along the bottom, and where water has dried. The middle of a
    // pane that is looked after is clean.
    vec4 cloud=vec4(.5),fine=vec4(.5);
    float dust=0.,old=smoothstep(.6,1.,style.z);
    if(edge<.55||style.z>.4||wet.z>0.){
        cloud=texture2D(wear,q*vec2(.37,.29)+number*.71);
        fine=texture2D(wear,q*1.9+number);
        float rag=.55*(cloud.r-.5)+.25*(fine.r-.5);
        float corner=smoothstep(.34,.0,length(vec2(max(side,0.),max(down,0.)*1.25))+.45*rag);
        float bottom=smoothstep(.11,.0,down+.22*rag);
        float border=smoothstep(.030,.0,edge+.05*rag),runs=0.;
        if(lies){corner=smoothstep(.16,.0,edge+.3*rag);bottom=0.;runs=smoothstep(.50,.75,cloud.r)*.6;}
        else if(style.z>.4)runs=smoothstep(.55,.80,texture2D(wear,vec2(q.x*1.7,q.y*.09)+number).b)*smoothstep(.40,.65,cloud.r);
        dust=style.z*(.62*corner+.50*bottom+.40*border+.10*runs)*(.55+.9*fine.g*fine.r);
    }
    // Nobody has cleaned the oldest ones for years. Dirty rain has dried on them, in patches and
    // in runs like those on the walls.
    if(old>0.){
        float patch_=smoothstep(.45,.62,texture2D(wear,q*.17+number*.37,1.).r);
        float run=texture2D(wear,vec2(q.x*.43+number,q.y*.043),1.).r+.26*(texture2D(wear,vec2(q.x*1.6,q.y*.11)+number,1.).g-.5);
        dust+=old*(.27*smoothstep(.47,.64,run)*(.45+.55*patch_)+.09*patch_)*(.55+.75*fine.r);
        if(!lies){
            vec2 arm=wiped(at.xy,at.zw,number,vec2(fine.r,fine.g));
            dust+=old*(.040+.16*arm.y);
            dust*=1.-.88*arm.x;
        }
    }
    dust=clamp(dust,0.,.75);
    float grease=0.,scratch=0.;
    if(worn.x>0.&&dist<5.)grease=touched(q,worn.x)*smoothstep(5.,2.5,dist);
    if(worn.y>0.)scratch=scratched(q,px)*worn.y;
    // The mark of the maker in the lower corner says that it is safety glass.
    if(worn.z!=0.&&dist<4.){
        vec2 d=(vec2(at.x*worn.z-(at.z-lay.x-.13),down-.075))/vec2(.050,.0092);
        vec4 s=texture2D(signs,mix(stamp.xw,stamp.zy,clamp(d*.5+.5,0.,1.)));
        scratch=max(scratch,.45*smoothstep(.44,.56,s.r)*step(max(abs(d.x),abs(d.y)),1.)*smoothstep(4.,2.,dist));
    }
    // Steam from the kitchen settles on cold glass, thickest below. Now and then a drop gets
    // too heavy and runs, and leaves a clear line.
    float mist=0.;
    vec3 hangs=vec3(0.);
    if(wet.z>0.){
        float tall=2.*at.w,h=(at.y+at.w)/tall;
        float top=.66+.5*(cloud.r-.5)+.06*sin(q.x*2.3+number)+.035*sin(q.x*7.1+number*3.);
        mist=wet.z*smoothstep(top+.08,top-.42,h)*(.82+.5*(fine.g-.5));
        const float wide=.105;
        float n=floor(q.x/wide),k=hash(n+number*3.),m=hash(n*1.9+number+4.);
        float x=(n+.5+.6*(m-.5))*wide+.0045*sin(q.y*17.+k*30.)+.0017*sin(q.y*53.+m*11.);
        float from=top-.05-.35*m,to=from-.12-.55*k*k,on=step(.30,k);
        mist*=1.-.93*on*stroke(q.x-x,.0013+.0016*m,px.x)*smoothstep(from,from-.04,h)*step(to,h);
        vec2 d=vec2(q.x-x,(h-to)*tall)/(.0030+.0015*m);
        d.y*=d.y>0.?.55:.9;
        hangs=vec3(d,on*clamp((1.-length(d))*.004/px.x+.5,0.,1.));
    }

    // --- Rain ---
    vec2 slope=vec2(0.);
    float drop_=0.,wide_=9.,flows=0.;
    if(rain>0.&&dist<18.){
        vec3 w=water(lies?q:at.xy,rain,hash(number+1.7),px,weather.x,lies,wide_,flows);
        drop_=w.z*smoothstep(18.,9.,dist);
        slope=w.xy;
        // Water washes the dust away. Seen from inside, steam on the pane hides it.
        dust*=1.-.8*drop_;
        if(wet.y>0.)drop_*=1.-.75*min(mist,1.);
    }
    if(hangs.z>drop_){slope=hangs.xy;drop_=hangs.z;wide_=.0035/px.x;}

    // --- All of it together, from back to front ---
    float open_=1.;                 // how much one can still see through
    vec3 lit=vec3(0.);
#define LAYER(cover,color) lit=mix(lit,color,cover);open_*=1.-(cover)
    LAYER(wire,vec3(.30,.29,.27)*(fall+.25*behindFall)+image*.12);
    LAYER(bar,vec3(.050,.055,.058)*(fall*(1.15-.55*flank)+.10*behindFall));
    // White enamel stores light like the signs of an escape route. Where a lamp shines on it
    // nobody notices. In the dark it glows faintly, and one still sees that there is glass.
    vec3 stored=style.y<9.?vec3(.0085,.0185,.0165):vec3(0.);
    LAYER(enamel,mix(vec3(.70)*fall+vec3(.22)*behindFall+stored,vec3(1.,.70,.34)*(fall*1.3+image*.7),gold));
    LAYER(word.a,mix(word.rgb*(fall*.95+.10*behindFall),vec3(1.,.70,.34)*(fall*.6+image*.6),leaf));
    float solid=1.-open_;
    LAYER(crack.z*.62,vec3(.36,.29,.17)*(fall+.55*behindFall));
    LAYER(dust,vec3(.34,.31,.26)*(.75*fall+(.65+.45*old)*behindFall)+veil*(.05+.06*old));
    LAYER(mist*.72,vec3(.42)*(.55*fall+.95*behindFall)+veil*.03);
    lit+=(grease*vec3(.055)+scratch*vec3(.26))*(fall+.8*behindFall)*open_+veil*(.03*grease+.05*scratch)*open_;
    lit+=crack.x*(glassEdge(kind)*.9+.35)*(fall+behindFall+image*.5)*open_;
    open_*=(1.-.45*scratch)*(1.-.6*crack.x);
    // Lamps behind running water draw it bright.
    lit+=veil*(.05*runs_)*open_;
    vec3 through=glassTint(face,kind)*(1.-share)*open_;
    // Close to the frame one looks through more of the green.
    if(kind<.5)through*=mix(vec3(1.),vec3(.72,.95,.86),smoothstep(.028,.0,edge)*.6);
    vec3 shine=image*share*(1.-.6*solid)*(1.-.8*max(dust,mist))*(1.-.5*grease);
    if(style.w>.5){
        // Edge to edge: a dark seam between two cut faces that glow a little.
        float e=at.z-abs(at.x)+end;
        float seam=clamp((.0035-e)/px.x+.5,0.,1.),bright=clamp((.0125-e)/px.x+.5,0.,1.)*(1.-seam);
        vec3 glow_=glassEdge(kind)*(fall+behindFall+image*.4)*.55;
        lit=mix(mix(lit,glow_,bright*.85),vec3(.012)*fall,seam);
        shine*=1.-max(seam,bright*.85);
        through*=1.-max(seam*.96,bright*.8);
    }
    // A drop shows what is behind it upside down, with a dark rim. Where there is a copy of
    // the picture a large one takes its details from there.
    vec2 shift=lens.x*turn.xy+lens.y*turn.zw;
    if(drop_>0.){
        float fine=smoothstep(1.2-.7*flows,3.5-1.7*flows,wide_),sharp_=lies?0.:.5*fine*screen.z;
        float inside=1.-fine*smoothstep(.70,.95,length(slope));
        shift=mix(shift,-(slope.x*turn.xy+slope.y*turn.zw)*(lies?.05:.42*fine),drop_);
        // The middle of a strand is flat, and one looks straight through it.
        float clear_=lies?0.:.34*flows*(1.-fine);
        if(!lies)through*=mix(1.,(.18+sharp_+clear_)*inside,drop_);
        lit+=drop_*lens_(slope,fine,flows,v,N,U,W)*(lies?.25:(.85-sharp_-clear_)*inside);
        // At the rim light cannot get out and turns back, so there it shows the light in front
        // of the glass. That also makes a small bright point where the surface faces a lamp.
        lit+=drop_*fall*(lies?0.:.10+.55*(1.-inside)*(.6+.4*slope.y)+.30*fine*smoothstep(.16,.03,length(slope-vec2(-.30,.42))));
        shine*=1.-.4*drop_;
    }

    float keep=dot(through,vec3(.30,.59,.11));
    float air=hazeAt(dist)*(1.-.8*room.a);
    vec3 rgb=(shine+lit)*(1.-air);
    keep=mix(keep,1.,air);
    if(screen.z>0.){
        // Blending can only darken what is behind. The rest is the difference between the
        // picture as it should be seen through here and as it is there already.
        vec3 plain=texture2D(behind,here).rgb,bent=plain;
        // What stands in front of the glass must not swim in it.
        if(dot(shift,shift)>0.&&texture2D(deep,here+shift).r>gl_FragCoord.z)bent=texture2D(behind,here+shift).rgb;
        if(mist>.02){
            // Fine drops scatter it.
            vec2 a=(turn.xy*.013+turn.zw*.005)*mist,b=(turn.zw*.013-turn.xy*.005)*mist;
            bent=.2*(bent+texture2D(behind,here+shift+a).rgb+texture2D(behind,here+shift-a).rgb
                +texture2D(behind,here+shift+b).rgb+texture2D(behind,here+shift-b).rgb);
        }
        rgb+=bent*mix(through,vec3(1.),air)-plain*keep;
    }
    if(quality.x<=0.){
        rgb=outputLight(rgb);
        keep*=1.-min(max(rgb.r,max(rgb.g,rgb.b)),1.);
    }
    gl_FragColor=vec4(rgb,1.-keep);
}
