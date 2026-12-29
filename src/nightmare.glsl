// What Glitch does to the whole picture while the player is between two places.
// Part of lens.frag, fed by src/nightmare.rs. The beats are explained in src/rift.rs.
//
// The picture falls apart in one of nine ways and comes together in one of eight.
// Every way answers the same questions for a pixel: where in the picture does it look,
// when did its piece come loose (nmLoose), when did it come home (nmHome). What it
// shows follows from that: the old place, the bare data of the world, whoever looks
// back (visitors.glsl), or the new place. The middle always comes home first.
//
// While nothing is going on, lens.frag is used in a version without all this. There is a
// third one (NM_AFTER) that knows only what may stay behind afterwards, aftershock.glsl.
#ifdef NM_ASLEEP
vec2 nightmareBend(vec2 uv){return uv;}
bool nightmareBare(){return false;}
vec3 nightmareLight(vec2 uv,vec3 rgb){return rgb;}
vec3 nightmareInk(vec2 uv,vec3 shown){return shown;}
#else
uniform vec4 rift;          // x: seconds since the press, below 0 = nothing going on,
                            // y: seed 0..1, z: 1 = calm version, w: who shows up
uniform vec4 riftMood;      // x: way to fall apart, y: way to come together,
                            // z: how awake the program is 0..1, w: metres to the walker
uniform vec4 riftBody;      // the player's body in third person: middle, half height, w: 1 = there
uniform vec3 riftFeet;      // where the player arrives
uniform sampler2D riftOld;      // the last picture before the jump
uniform sampler2D riftLetters;  // rows of 42 coarse letters, 6 x 8 pixels each: the
                                // alphabet, then what there is to say (nightmare.rs)
uniform float riftWorld;        // what the world is made of: 0 the ledger, 1 a cloud of
                                // points, 2 slices, 3 writing
uniform vec4 riftSize;          // letters in the message, then in each of its two lines,
                                // w: the row with the wrong word for a sign
#define RIFT_LANDING .165       // the same as LANDING and LENGTH in rift.rs
#define RIFT_LENGTH .42
#define NM_TURN .115            // from here on the way to come together counts
#define NM_WIDE vec2(lens.x/lens.y,1.)

// The piece this pixel belongs to, found once in nightmareBend.
vec3 nmDice=vec3(0.);   // three random numbers of the piece
vec2 nmMid=vec2(.5);    // its middle
vec2 nmIn=vec2(.5);     // where in the piece this pixel is, 0..1
vec2 nmSize=vec2(1.);
float nmHome=9.;        // seconds since it came back into place, below 0 = not yet
float nmLoose=-1.;      // seconds since it tore loose, below 0 = not yet
// What some of the ways need besides.
vec2 nmOld=vec2(-1.);   // look here in the old picture instead
float nmShade=1.;       // light on it
float nmLine=0.;        // a bright seam
float nmBar=0.;         // the black bar between two pictures of a tube
float nmFew=0.;         // 1: only four colours
vec2 nmCell=vec2(0.);   // number of the coarse dot

float nmHash(vec2 p){
    p=fract(p*vec2(.1031,.1030)+rift.y*.731);
    p+=dot(p,p.yx+33.33);
    return fract((p.x+p.y)*p.x*43.7);
}
// Squares of numbers that may be negative. pow() is not defined for those, and some
// graphics cards answer with garbage.
float nmSq(float x){return x*x;}
// Remainder of whole numbers. mod() is not exact on every graphics card and may answer
// 5.9999 instead of 0, which is another letter.
float nmMod(float x,float n){return floor(mod(x+.5,n));}
// A step counter for things that jump about. Slow in the calm version.
float nmTurn(float pace){return floor(rift.x*(rift.z>.5?9.:pace));}

// Letter `i` of a row of the sheet. `f` runs from 0 to 1 across its field, y upwards.
float nmSheet(float row,float i,vec2 f){
    if(i<0.||f.x<0.||f.x>1.||f.y<0.||f.y>1.)return 0.;
    return texture2D(riftLetters,vec2((floor(i)*6.+f.x*6.)/256.,(row+1.-f.y)/16.)).r;
}
// One letter of the alphabet: figures first, then A to Z.
float nmLetter(float i,vec2 f){return nmSheet(0.,i,f);}
float nmBright(vec3 c){return dot(c,vec3(.3,.55,.15));}

// Rows of different height, each cut into blocks of different width.
void nmCut(vec2 uv){
    float rows=11.,row=floor(uv.y*rows),pick=nmHash(vec2(row,3.));
    if(pick>.42){rows=33.;row=floor(uv.y*rows);}
    if(pick>.82){rows=99.;row=floor(uv.y*rows);}
    float own=row+rows*7.;
    float columns=floor(mix(3.,15.,nmHash(vec2(own,5.))));
    float shift=nmHash(vec2(own,9.));
    float x=uv.x*columns+shift,column=floor(x);
    nmDice=vec3(nmHash(vec2(own,column+20.)),nmHash(vec2(own+3.,column+50.)),nmHash(vec2(own+9.,column+90.)));
    nmMid=vec2((column+.5-shift)/columns,(row+.5)/rows);
    nmIn=vec2(fract(x),fract(uv.y*rows));
    nmSize=vec2(1./columns,1./rows);
    nmLoose=rift.x-.008-.042*nmDice.x;
    float out2=length((nmMid-.5)*vec2(1.15,1.));
    nmHome=rift.x-RIFT_LANDING-.105*out2-.022*nmDice.y;
}
// Colours run down a column: it shows the brightest place above, not too far away.
vec2 nmMelt(vec2 uv,float x,float run,float grain){
    float best=-1.,from=uv.y;
    for(int i=0;i<12;i++){
        float y=uv.y+run*(float(i)+grain)/12.;
        if(y>.999)break;
        float b=nmBright(texture2D(frame,vec2(x,y)).rgb);
        b=b/(.12+b)-.030*float(i);
        if(b>best){best=b;from=y;}
    }
    return vec2(run>.001?x:uv.x,from);
}
// The picture as a sheet of paper with a door of two leaves in the middle and a flap on
// each side. `flap` is how far each is folded back (right, left, top, bottom), `door` the
// same for the leaves. Returns where on the sheet this pixel looks. False: past the paper.
bool nmFold(inout vec2 uv,vec4 flap,float door){
    const float K=.95;      // how strong the perspective is
    vec2 wide=NM_WIDE,q=(uv-.5)*wide,m=abs(q),way=vec2(q.x<0.?-1.:1.,q.y<0.?-1.:1.);
    vec2 h=vec2(.235*wide.x,.25);
    float a,u,v,c,s,rest;
    if(m.x>h.x){
        a=q.x>0.?flap.x:flap.y;c=cos(a);s=sin(a);
        rest=c-m.x*K*s;
        if(rest<.02)return false;
        u=(m.x-h.x)/rest;v=q.y*(1.+K*u*s);
        if(u>.5*wide.x-h.x||abs(v)>.5)return false;
        q=vec2(way.x*(h.x+u),v);
    }else if(m.y>h.y){
        a=q.y>0.?flap.z:flap.w;c=cos(a);s=sin(a);
        rest=c-m.y*K*s;
        if(rest<.02)return false;
        u=(m.y-h.y)/rest;v=q.x*(1.+K*u*s);
        if(u>.5-h.y||abs(v)>h.x)return false;
        q=vec2(v,way.y*(h.y+u));
    }else{
        a=door;c=cos(a);s=sin(a);
        u=(h.x-m.x)/max(.02,c+m.x*K*s);v=q.y*(1.+K*u*s);
        if(u>h.x||abs(v)>h.y)return false;
        q=vec2(way.x*(h.x-u),v);
    }
    // Paper that turns away gets less light. Its folds are dashed, its rims white.
    float bent=smoothstep(0.,.25,a);
    nmShade=mix(1.,.30+.70*c,bent);
    float w=1.6/lens.y*(1.+K*u*s);
    float fold1=smoothstep(w*1.5,w*.5,u)*step(.45,fract((q.x+q.y)*42.));
    vec2 rim=min(.5*wide-abs(q),abs(abs(q)-h));
    float net=smoothstep(w,0.,min(abs(fract(q.x*16.)-.5),abs(fract(q.y*16.)-.5))/16.);
    nmLine=bent*(fold1+.9*smoothstep(w*2.,w*.6,min(rim.x,rim.y))+.22*net);
    uv=q/wide+.5;
    return true;
}
// Eight ways to fall apart besides the blocks. Numbers as in rift.rs.
vec2 nmTear(vec2 uv,float way){
    float T=rift.x,calm=rift.z,strength=calm>.5?.35:1.;
    vec2 wide=NM_WIDE,q=(uv-.5)*wide;
    float line=floor(uv.y*180.);
    nmDice=vec3(nmHash(vec2(line,31.)),nmHash(vec2(line,32.)),nmHash(vec2(line,33.)));
    nmHome=-1.;
    if(way<1.5){
        // Columns melt. The data comes out behind them, from the top.
        float n=floor(230.*wide.x),k=floor(uv.x*n);
        nmDice=vec3(nmHash(vec2(k,3.)),nmHash(vec2(floor(k/8.),4.)),nmHash(vec2(floor(k/37.),6.)));
        float late=.018*nmDice.x+.030*nmDice.y+.022*nmDice.z;
        nmLoose=T-.004-late-.036*(1.-uv.y);
        float run=smoothstep(0.,.045,T-.3*late)*(1.-smoothstep(.075,.105,T));
        uv=nmMelt(uv,(k+.5)/n,run*strength*(.05+.75*nmDice.x*nmDice.y+.15*nmDice.z),nmDice.x);
        nmLine=exp(-abs(nmLoose-.013)*420.)*.55*strength;
        fringe+=.004*run*strength;
    }else if(way<2.5){
        // Blocks of the old picture keep moving with the camera, long after it is gone.
        vec2 grid=floor(vec2(18.*wide.x,18.)*.5)*2.;
        if(nmHash(floor(uv*grid*.5)+71.)>.55)grid*=.5;
        if(nmHash(floor(uv*grid*.5)+17.)>.86)grid*=.5;
        vec2 cell=floor(uv*grid);
        float own=grid.x*3.1;
        nmDice=vec3(nmHash(cell+own),nmHash(cell+own+40.),nmHash(cell+own+90.));
        nmMid=(cell+.5)/grid;
        nmIn=fract(uv*grid);
        nmSize=1./grid;
        // They get stuck one after the other. Motion comes in whole steps, as it does in
        // a damaged film, and goes with the flight: away from the middle.
        float stuck=T-.034*nmDice.x*(.5+nmDice.y);
        if(stuck>0.||calm>.5){
            float step1=(floor(stuck*60.)+1.)/60.;
            vec2 move=(nmMid-.5)*step1*(4.+9.*nmDice.x)+(nmDice.yz-.5)*step1*step(.55,nmDice.x)*vec2(4.6,2.2);
            nmOld=uv-move*strength;
            // Some blocks have only one column or one row left of what they showed.
            if(nmDice.y>.70)nmOld.x=mix(nmMid.x-move.x,nmOld.x,.06);
            else if(nmDice.y<.20)nmOld.y=mix(nmMid.y-move.y,nmOld.y,.06);
        }
        nmLoose=T-.050-.050*nmDice.z;
    }else if(way<3.5){
        // The tube lost its hold: pictures run through, with a black bar between them.
        // The first one is the old place, all others are data.
        float hold=smoothstep(0.,.02,T)*(1.-smoothstep(.095,.114,T));
        float turn=calm>.5?.12*sin(T*27.):2.7*pow(clamp(T/.112,0.,1.),1.5);
        float y=uv.y-turn*(rift.y>.5?1.:-1.);
        float k=floor(y),f=fract(y);
        float bar=.10*smoothstep(0.,.012,T);
        nmBar=calm>.5?0.:step(1.-bar,f);
        nmCell=vec2(uv.x,(f-1.+bar)/max(bar,.001));
        // Lines lean over, worst next to the bar.
        float lean=(f-.5)*(.26+.6*T/.1)*(rift.y>.25&&rift.y<.75?1.:-1.)+.30*exp(-(1.-bar-f)*26.);
        lean+=(nmDice.x-.5)*.020+.012*sin(f*40.+T*160.);
        uv=vec2(fract(uv.x+lean*hold*strength*(calm>.5?.2:1.)),min(f/(1.-bar),.999));
        nmLoose=max(k==0.&&T<.095?-1.:T,T-.088);
        if(calm>.5)nmLoose=T-.045-.04*nmDice.x;
        fringe+=.008*hold*strength;
    }else if(way<4.5){
        // Mirrors: two halves first, then more and more wedges.
        float a=atan(q.y,q.x),r=length(q),part;
        float folds=T<.026||calm>.5?2.:T<.052?6.:T<.080?10.:16.;
        if(folds<3.){
            part=q.x<0.?0.:1.;
            uv.x=.5+abs(uv.x-.5)*(rift.y>.5?1.:-1.)*smoothstep(-.01,.012,T);
            nmLine=smoothstep(1.6/lens.y,.4/lens.y,abs(q.x));
            nmLoose=T-(part<.5?.022:.040);
        }else{
            float seg=6.2831853/folds,spin=a+rift.y*6.28+T*5.;
            part=floor(spin/seg);
            float in1=abs(mod(spin,seg)-.5*seg);
            // Each wedge shows the same piece of the world, which wanders outwards.
            // Those that still show the old place look to its sides, where the light is.
            float to=mod(part,2.)<.5?in1+rift.y*9.+floor(T*30.)*1.1:in1+(rift.y>.5?-.35:2.6)+floor(T*30.)*.12;
            vec2 at=r*vec2(cos(to),sin(to));
            uv=clamp(at/wide*(1.15-2.*T)+.5,.002,.998);
            nmLine=.8*smoothstep(2./lens.y,.6/lens.y,r*min(in1,.5*seg-in1));
            nmLoose=T-(mod(part,2.)<.5?.0:.060);
        }
        nmDice=vec3(nmHash(vec2(part,folds)),nmHash(vec2(part,folds+4.)),nmHash(vec2(part,folds+9.)));
    }else if(way<5.5){
        // A tunnel: the picture hangs in the picture, again and again, and all of them
        // rush towards the eye. Every other one is made of data.
        float fly=170.*T*T,in1=smoothstep(0.,.022,T),level=0.,size=1.,spin=rift.y>.5?.16:-.16;
        vec2 to=q;
        for(int i=0;i<9;i++){
            float k=float(i),s=exp((fly-k)*.52)*(i>0?in1:1.),a=spin*(k-fly)*(i>0?1.:in1);
            vec2 p=vec2(cos(a)*q.x-sin(a)*q.y,sin(a)*q.x+cos(a)*q.y)/s;
            if(abs(p.x)<.5*wide.x&&abs(p.y)<.5){to=p;level=k;size=s;}
        }
        uv=to/wide+.5;
        nmDice=vec3(nmHash(vec2(level,3.)),nmHash(vec2(level,4.)),nmHash(vec2(level,5.)));
        nmIn=uv;
        vec2 rim=min(uv,1.-uv)*lens.xy*size;
        nmLine=(level>.5||T>.02?1.:0.)*smoothstep(3.2,1.2,min(rim.x,rim.y))*exp(-.16*max(0.,level-fly));
        nmShade=exp(-.13*max(0.,level-fly));
        nmLoose=mod(level,2.)>.5?T+.02:T-.085;
        if(level>1.5&&nmLoose<.012)nmOld=uv;
    }else if(way<6.5){
        // Nothing breaks. A wave runs away from the player and leaves only the edges.
        float far=length(positionAt(uv));
        nmLoose=T+.010-.070*(1.-exp(-far*.055));
        uv.x+=.0022*sin(uv.y*70.+T*260.)*smoothstep(0.,.03,T)*(1.-smoothstep(.07,.11,T))*strength;
        nmLine=exp(-abs(nmLoose-.012)*500.)*.35;
    }else if(way<7.5){
        // Coarse dots in four colours.
        float rows=T<.018?180.:T<.040?120.:T<.068?72.:T<.092?45.:90.;
        if(calm>.5)rows=120.;
        vec2 grid=vec2(floor(rows*wide.x),rows);
        nmCell=floor(uv*grid);
        vec2 big=floor(nmCell/8.);
        nmDice=vec3(nmHash(big+3.),nmHash(big+40.),nmHash(big+90.));
        uv=(nmCell+.5)/grid;
        nmFew=smoothstep(0.,.012,T)*(calm>.5?.7:1.);
        nmLoose=T-.030-.040*nmDice.x;
    }else{
        // The world is only printed on paper, and the paper is folded open.
        vec4 when=T-vec4(.0,.007,.014,.004)-.010*rift.y;
        vec4 flap=1.75*smoothstep(0.,.062,when);
        float door=1.55*smoothstep(.040,.098,T);
        vec2 was=uv;
        bool paper=nmFold(uv,flap*(calm>.5?.8:1.),door);
        if(!paper)uv=was;
        nmLoose=paper?-.03:T+.02;
    }
    return clamp(uv,.001,.999);
}
// Seven ways to come together besides the blocks. The middle is there at the landing.
vec2 nmJoin(vec2 uv,float way){
    float T=rift.x,late=T-RIFT_LANDING,calm=rift.z,strength=calm>.5?.35:1.;
    vec2 wide=NM_WIDE,q=(uv-.5)*wide;
    float line=floor(uv.y*180.),out2=length((uv-.5)*vec2(1.15,1.));
    nmDice=vec3(nmHash(vec2(line,31.)),nmHash(vec2(line,32.)),nmHash(vec2(line,33.)));
    nmLoose=1.;
    if(way<1.5){
        // Columns run back up.
        float n=floor(230.*wide.x),k=floor(uv.x*n);
        nmDice=vec3(nmHash(vec2(k,3.)),nmHash(vec2(floor(k/8.),4.)),nmHash(vec2(floor(k/37.),6.)));
        nmHome=late-.105*out2-.016*nmDice.x-.012*nmDice.y;
        float snap=nmHome<0.?0.:exp(-nmHome*48.);
        uv=nmMelt(uv,mix(uv.x,(k+.5)/n,step(.05,snap)),snap*strength*(.05+.6*nmDice.x*nmDice.y),nmDice.x);
        nmLine=snap*.12;
    }else if(way<2.5){
        // The tube catches the picture: it rolls once more and stands still.
        nmHome=late-.085*abs(uv.y-.5)*2.*abs(uv.y-.5)-.006*nmDice.x;
        float snap=nmHome<0.?0.:exp(-nmHome*50.);
        float roll=late<0.?0.:.30*exp(-late*85.);
        float y=uv.y+roll*strength*(rift.y>.5?1.:-1.);
        nmBar=calm>.5||late<0.?0.:step(1.,y)*step(y,1.05)+step(y,0.)*step(-.05,y);
        nmCell=vec2(uv.x,fract(y)*20.);
        float side1=(uv.y-.5)*2.;
        uv=vec2(fract(uv.x+snap*strength*(.5*side1*side1*side1+(nmDice.y-.5)*.10*abs(side1))),fract(y));
        fringe+=.006*snap*strength;
    }else if(way<3.5){
        // The paper is folded flat again, the door in the middle first.
        vec4 when=late-vec4(.052,.074,.030,.064);
        vec4 flap=1.72*(1.-smoothstep(-.055,.0,when));
        float door=1.5*(1.-smoothstep(-.022,.003,late));
        vec2 was=uv;
        bool paper=late>-.022&&nmFold(uv,flap,door);
        if(!paper)uv=was;
        nmHome=paper?.2:-1.;
        nmLine*=1.-smoothstep(.06,.10,late);
    }else if(way<4.5){
        // Coarse dots that get finer and finer.
        vec2 grid=floor(vec2(22.*wide.x,22.)),big=floor(uv*grid);
        nmDice=vec3(nmHash(big+3.),nmHash(big+40.),nmHash(big+90.));
        nmMid=(big+.5)/grid;
        nmHome=late-.105*length((nmMid-.5)*vec2(1.15,1.))-.018*nmDice.y;
        float finer=floor(nmHome/.0085);
        if(nmHome>=0.&&finer<5.){
            grid*=exp2(finer+1.);
            nmCell=floor(uv*grid);
            uv=mix(uv,(nmCell+.5)/grid,strength>.5?1.:.5);
            nmFew=(1.-finer/5.)*(calm>.5?.6:1.);
        }
    }else if(way<5.5){
        // Frames inside frames, the smallest first. The outer ones arrive too large.
        float m=max(abs(uv.x-.5),abs(uv.y-.5))*2.,rings=7.,ring=floor(m*rings);
        nmDice=vec3(nmHash(vec2(ring,3.)),nmHash(vec2(ring,4.)),nmHash(vec2(ring,5.)));
        nmHome=late-.090*ring/rings-.004;
        float snap=nmHome<0.?0.:exp(-nmHome*48.);
        uv=.5+(uv-.5)*(1.-.40*snap*strength*(.25+ring/rings));
        vec2 rim=abs((abs(gl_FragCoord.xy/lens.xy-.5)*2.-ring/rings))*.5*lens.xy;
        nmLine=snap*smoothstep(3.,1.,m*rings-ring<.5?min(rim.x,rim.y)*step(.5,ring):9.)*strength;
        fringe+=.004*snap*strength;
    }else if(way<6.5){
        // Mirrors swing back, wedge by wedge.
        float folds=14.,seg=6.2831853/folds,r=length(q),a=atan(q.y,q.x)+rift.y*6.28,part=floor(a/seg);
        nmDice=vec3(nmHash(vec2(part,3.)),nmHash(vec2(part,4.)),nmHash(vec2(part,5.)));
        nmHome=late-.100*r*(.45+.55*nmDice.x)-.004;
        float snap=nmHome<0.?0.:exp(-nmHome*46.);
        float to=a+(mod(a,seg)-.5*seg)*-2.*step(.5,snap)+(nmDice.y-.5)*1.3*snap*strength-rift.y*6.28;
        uv=r*vec2(cos(to),sin(to))/wide+.5;
        float in1=mod(a,seg);
        nmLine=snap*strength*smoothstep(3./lens.y,.8/lens.y,r*min(in1,seg-in1));
    }else{
        // The wire fills with substance, from the middle outwards, uneven like a stain
        // and in small squares.
        vec2 at=(floor(q*58.)+.5)/58.;
        float stain=sin(at.x*17.+rift.y*9.)*sin(at.y*21.+rift.y*31.)+.6*sin(at.x*47.+at.y*39.);
        nmDice.x=nmHash(floor(q*58.));
        out2=length(at/wide*vec2(1.15,1.));
        nmHome=late-.105*out2-.010*(1.+stain*.6)*smoothstep(0.,.12,out2)-.012*nmDice.x;
        nmLine=nmHome<-.010?0.:(nmHome<0.?.9:exp(-nmHome*120.)*.9)*strength;
        nmLine*=.12+nmLetter(floor(nmHash(floor(q*58.)+nmTurn(30.))*36.),fract(q*58.)*1.2-.1);
    }
    return clamp(uv,.001,.999);
}
// In third person the player stands in the middle of it all. The body goes to pieces of
// its own, which are smaller, and in keeping with the rest.
vec2 nmBody(vec2 uv,vec2 screen){
    vec2 b=(screen-riftBody.xy)*NM_WIDE/riftBody.z;
    float near1=1.-smoothstep(.95,1.35,length(b*vec2(1.7,1.)));
    if(near1<=0.)return uv;
    float T=rift.x,way=T<NM_TURN?riftMood.x:riftMood.y,late=T-RIFT_LANDING;
    float apart=T<NM_TURN?smoothstep(.0,.06,T):late<0.?1.:exp(-late*26.);
    apart*=near1*(rift.z>.5?.35:1.);
    vec2 unit=riftBody.z/NM_WIDE;
    float row=floor(b.y*19.+.7*sin(b.y*7.)),h=nmHash(vec2(row,nmTurn(24.)));
    bool melt=abs(way-1.)<.5,twin=abs(way-(T<NM_TURN?4.:6.))<.5,rings=abs(way-5.)<.5;
    if(melt)uv.y+=unit.y*apart*1.2*nmSq(nmHash(vec2(floor(b.x*34.),7.)));
    else if(twin)uv.x+=unit.x*apart*(b.x>0.?-1.:1.)*(.25+.5*step(.5,h));
    else if(rings)uv=riftBody.xy+(uv-riftBody.xy)*(1.+apart*1.6*fract(length(b)*3.));
    else uv.x+=unit.x*apart*(h-.5)*(.35+1.5*step(.74,nmHash(vec2(row,9.))));
    return clamp(uv,.001,.999);
}
// The way everybody knows: blocks that slip, freeze and snap back into place.
vec2 nmBlocks(vec2 uv){
    nmCut(uv);
    float strength=rift.z>.5?.35:1.;
    // Tearing: the blocks slip further and further. Rows go together, more or less.
    float tear=smoothstep(0.,.05,rift.x)*(1.-smoothstep(.05,.10,rift.x));
    float slip=(nmDice.z-.5)*tear*.22;
    // Reassembly: a block appears beside its place and snaps in.
    float snap=nmHome<0.?0.:exp(-nmHome*55.);
    slip+=(nmDice.z-.5)*snap*.16*step(.35,nmDice.y);
    fringe+=(slip*.12+.010*tear*(nmDice.x-.3)+.006*snap)*strength;
    uv.x+=slip*strength;
    // Here and there the colours run down the screen like wet paint.
    float strand=nmHash(vec2(floor(uv.x*150.),77.));
    float run=(tear+snap*.6)*step(.62,nmDice.y);
    float from=floor(uv.y*7.+strand)/7.+(1.-strand)*.1;
    uv.y=mix(uv.y,max(uv.y,from),run*strength);
    return clamp(uv,.001,.999);
}
// Where a pixel looks in the picture.
#ifdef NM_AFTER
vec2 nightmareBend(vec2 uv){return uv;}
bool nightmareBare(){return false;}
#else
vec2 nightmareBend(vec2 uv){
    float T=rift.x;
    if(T<0.||T>RIFT_LENGTH)return uv;
    vec2 screen=uv;
    float way=T<NM_TURN?riftMood.x:riftMood.y;
    if(way<.5)uv=nmBlocks(uv);
    else uv=T<NM_TURN?nmTear(uv,way):nmJoin(uv,way);
    // An attentive program lets go of the corners a little later.
    float out2=length((screen-.5)*vec2(1.15,1.));
    if(nmHome<.15)nmHome-=.045*riftMood.z*smoothstep(.25,.75,out2);
    // The last colour echo, wide at first and gone at the end.
    float echo=1.-smoothstep(RIFT_LANDING,.40,T);
    fringe+=.0045*echo*smoothstep(.01,.04,T)*(rift.z>.5?.35:1.);
    if(riftBody.w>.5)uv=nmBody(uv,screen);
    return uv;
}
// Is this piece showing data right now? Known once nightmareBend has run.
bool nightmareBare(){return rift.x>=0.&&rift.x<=RIFT_LENGTH&&(nmBar>.5||nmLoose>.012&&nmHome<0.);}
#endif
// Changes to the light of the scene, before it is turned into display colours.
vec3 nightmareLight(vec2 uv,vec3 rgb){
    return rgb;
}

// --- the bare data of the world ---------------------------------------------------

// One letter of the message of this jump, or nothing.
float nmWord(float i,vec2 f){return i<riftSize.x?nmSheet(1.,i,f):0.;}

// The world as wire. Every edge is drawn twice, once for each eye, and the two do not
// agree about where it is.
vec3 nmWire(vec2 uv,vec3 shown){
    vec2 px=1./lens.xy;
    vec3 sum=vec3(.004,.006,.012)+shown*.05;
    float off=(.0025+.0065*smoothstep(.02,.09,rift.x))*(rift.z>.5?.3:1.);
    for(int i=0;i<2;i++){
        // Exactly on the dots of the picture, or walls seen from the side fill with lines.
        vec2 at=(floor((uv+vec2(i>0?off:-off,i>0?.0015:-.0015))*lens.xy)+.5)*px;
        float here=1./-positionAt(at).z;
        float edge=abs(1./-positionAt(at+vec2(px.x,0.)).z+1./-positionAt(at-vec2(px.x,0.)).z-2.*here)
            +abs(1./-positionAt(at+vec2(0.,px.y)).z+1./-positionAt(at-vec2(0.,px.y)).z-2.*here);
        edge/=here;
        // Where the light changes, the wire has a finer mesh.
        float seam=abs(nmBright(texture2D(frame,at+px).rgb)-nmBright(texture2D(frame,at-px).rgb));
        float ink=smoothstep(.0010,.005,edge)+.55*smoothstep(.02,.16,seam/(here*.4+.10));
        sum+=(i>0?vec3(1.,.07,.30):vec3(.05,.95,1.))*min(ink,1.)*(.30+.70*exp(-.035/here));
    }
    return sum;
}
// Three more things the world can be made of. `q` is the place on the surface, `far` how
// far away it is, `dot1` how many metres a pixel is there, `tone` the colour for that.

// A cloud of points, as if somebody had measured everything and nobody had filled it in.
// The longer it lasts, the further the points come away from the walls.
vec3 nmPoints(vec2 q,vec3 p,float far,float dot1,vec3 tone,vec3 shown){
    vec3 sum=vec3(0.);
    float light=clamp(1.15*pow(max(nmBright(shown),0.),.50),0.,1.);
    // High up is hot, the ground is cold.
    vec3 dye=mix(tone,vec3(1.,.16,.44),smoothstep(1.2,5.5,p.y-riftFeet.y)*.75);
    for(int k=0;k<2;k++){
        // Two layers, one twice as fine as the other.
        float mesh=exp2(ceil(log2(max(dot1,.0005)*(k==0?7.:3.6)))),own=float(k)*37.;
        vec2 c=q/mesh,id=floor(c);
        vec3 luck=vec3(nmHash(id+own),nmHash(id+own+40.),nmHash(id+own+90.));
        vec2 at=(luck.xy-.5)*(.5+(rift.z>.5?.0:3.)*max(0.,rift.x-.03));
        float d=length(fract(c)-.5-at)*mesh,size=dot1*(k==0?1.1+1.1*luck.z:.85);
        float there=step(k==0?.30:.55,luck.z*.75+light*.6);
        sum+=mix(dye,vec3(.9,1.,.97),light*.6)*smoothstep(size*1.5,size*.5,d)*there*(k==0?.42+1.5*light:.20+1.2*light);
    }
    return sum*(.40+.60*exp(-far*.022))+dye*light*light*.16;
}
// The world cut into slices, like a map with lines of height. On the ground they lie
// around the player as rings. All of them climb slowly.
vec3 nmSlices(vec3 p,bool level,float far,float dot1,float facing,vec3 tone,vec3 shown){
    float gap=max(.125,exp2(floor(log2(max(far,.1)*.045)+1.)));
    float h=level?length(p.xz-riftFeet.xz):p.y-riftFeet.y;
    h=h/gap-rift.x*(rift.z>.5?1.5:7.);
    float line=floor(h+.5),off=abs(h-line)*gap,light=pow(max(nmBright(shown),0.),.55);
    // Every fourth one is counted, and drawn stronger.
    float strong=step(mod(line,4.),.5),wide=dot1*(strong>.5?2.2:1.2)/max(level?facing:1.,.18);
    float ink=smoothstep(wide*1.5,wide*.4,off);
    // Between them the surface is only a shade that gets lighter from slice to slice.
    vec3 c=tone*(.035+.05*fract(h+.5)+.16*floor(light*4.+.5)*.25);
    c+=mix(tone*(.40+.9*light),vec3(1.,.16,.48),strong*.85)*ink;
    return c*(.4+.6*exp(-far*.02));
}
// The picture is nothing but writing. Bright places get dense letters.
vec3 nmText(vec2 uv,vec3 tone){
    vec2 grid=vec2(floor(52.*lens.x/lens.y*1.28),52.),cell=floor(uv*grid);
    vec3 c=texture2D(frame,(cell+.5)/grid).rgb;
    float l=min(2.1*pow(max(nmBright(c),0.),.46),1.05),luck=nmHash(cell);
    l+=(luck-.5)*.12;
    float kind=l<.09?-1.:l<.17?38.:l<.25?1.:l<.36?7.:l<.48?3.:l<.62?5.:l<.80?8.:22.;
    // Here and there it is a word instead: what this jump has to say.
    float lane=nmHash(vec2(floor(cell.y),9.));
    vec2 f=fract(uv*grid)*vec2(1.2,1.25)-vec2(.05,.12);
    float ink=lane>.86&&l>.10?nmSheet(1.,nmMod(cell.x+floor(rift.x*(rift.z>.5?6.:40.))+floor(lane*90.),riftSize.x+2.),f)
        :kind<0.?0.:nmLetter(kind,f);
    // It keeps the colours of the place, only stronger.
    float most=max(c.r,max(c.g,c.b));
    vec3 dye=mix(tone,pow(c/max(most,.0001),vec3(1.5)),smoothstep(.0,.008,most)*.88);
    if(lane>.86)dye=vec3(1.,.12,.46);
    return dye*(ink*(.34+1.25*l)+.13*l*l);
}
vec3 nmWorld(vec2 uv,vec3 shown){
    if(abs(riftMood.x-6.)<.5||(rift.x>NM_TURN&&rift.x<RIFT_LENGTH&&abs(riftMood.y-7.)<.5))return nmWire(uv,shown);
    vec2 px=1./lens.xy;
    float light=nmBright(shown);
    // The hands stay: a hologram of fine lines, lit like the real ones.
    if(texture2D(depthMap,uv).r<.12){
        float rim=abs(nmBright(texture2D(frame,uv+px*vec2(2.,0.)).rgb)-nmBright(texture2D(frame,uv-px*vec2(2.,0.)).rgb));
        rim+=abs(nmBright(texture2D(frame,uv+px*vec2(0.,2.)).rgb)-nmBright(texture2D(frame,uv-px*vec2(0.,2.)).rgb));
        rim=smoothstep(.01,.10,rim);
        float line=.35+.65*step(.4,fract(gl_FragCoord.y*180./lens.y));
        return vec3(.16,.90,.95)*(.05+2.2*light)*line+vec3(.55,1.,.97)*rim*.8;
    }
    vec3 at=positionAt(uv);
    float z=-at.z,far=length(at);
    vec3 a=positionAt(uv+px*vec2(1.5,0.)),b=positionAt(uv+px*vec2(0.,1.5));
    vec3 a2=positionAt(uv-px*vec2(1.5,0.)),b2=positionAt(uv-px*vec2(0.,1.5));
    // 1 over the distance changes evenly across a flat surface, so every unevenness
    // is an edge.
    float here=1./z;
    float edge=(abs(1./-a.z+1./-a2.z-2.*here)+abs(1./-b.z+1./-b2.z-2.*here))*z;
    vec3 n=cross(a-at,b-at);
    n/=max(1e-9,length(n));
    n=n.x*eyeRight+n.y*eyeUp-n.z*eyeAhead;
    vec3 p=eyeAt+at.x*eyeRight+at.y*eyeUp-at.z*eyeAhead;
    // The surface as a sheet of paper: across and up (or north, on floors).
    vec3 m=abs(n);
    bool level=m.y>.6;
    // Turned so that writing on it can be read from here.
    vec2 q;
    if(!level)q=m.x>m.z?vec2(n.x>0.?-p.z:p.z,p.y):vec2(n.z>0.?p.x:-p.x,p.y);
    else{
        if(abs(eyeAhead.z)>abs(eyeAhead.x))q=eyeAhead.z<0.?vec2(p.x,-p.z):vec2(-p.x,p.z);
        else q=eyeAhead.x>0.?vec2(p.z,p.x):vec2(-p.z,-p.x);
        if(n.y<0.)q.y=-q.y;
    }
    float facing=clamp(abs(dot(n,at.x*eyeRight+at.y*eyeUp-at.z*eyeAhead))/far*5.,0.,1.);
    float dot1=z*2.*view.x/lens.y;       // metres per pixel out there
    // Cold ramp with distance: ice, then a poisonous teal, then deep violet.
    vec3 tone=mix(vec3(.50,1.,.94),vec3(.04,.62,.66),smoothstep(1.5,11.,far));
    tone=mix(tone,vec3(.20,.16,.78),smoothstep(9.,34.,far));
    vec3 sum=vec3(0.);
    if(riftWorld>2.5)sum=nmText(uv,tone);
    else if(far<170.&&riftWorld>.5){
        sum=riftWorld<1.5?nmPoints(q,p,far,dot1,tone,shown):nmSlices(p,level,far,dot1,facing,tone,shown);
    }else if(far<170.){
        // A grid whose meshes double in size with distance.
        float mesh=max(.25,exp2(floor(log2(z*.11)+1.)));
        vec2 g=abs(fract(q/mesh-.5)-.5)*mesh;
        vec2 thin=smoothstep(vec2(dot1*1.9),vec2(dot1*.5),g);
        sum+=tone*max(thin.x,thin.y)*.34*facing;
        sum+=(tone+.3)*smoothstep(dot1*4.,dot1*2.5,max(g.x,g.y))*facing;
        // Voss's ledger covers every surface: rows of figures and bars that run
        // sideways, each at its own pace, and now and then what the player owes.
        float tall=exp2(ceil(log2(z*.034)));
        float line=floor(q.y/tall),lane=nmHash(vec2(line,mesh*3.+(level?5.:0.)));
        float pace=(lane-.5)*90.*(rift.z>.5?.4:1.);
        vec2 c=vec2(q.x/(tall*.8)+rift.x*pace+lane*50.,q.y/tall);
        vec2 cell=floor(c),f=fract(c)*vec2(1.25,1.45)-vec2(.05,.2);
        float kind=nmHash(vec2(line,mesh+40.)),ink;
        // Gaps between the entries.
        float entry=step(.38,nmHash(vec2(floor(c.x/7.),line+9.)));
        if(kind<.55)ink=nmLetter(floor(nmHash(cell)*10.),f)*entry;
        else if(kind<.80)ink=step(nmHash(vec2(floor(c.x*5.),line)),.5)*step(.18,fract(c.y))*.55*entry;
        else ink=nmWord(nmMod(cell.x,riftSize.x+2.),f);
        vec3 dye=kind<.80?tone:vec3(1.,.12,.46);
        sum+=dye*ink*step(.30,lane)*(.25+.75*lane)*facing*(kind<.80?.85:.95);
        // Lamps and signs shine through as flat steps of colour.
        sum+=tone*floor(light*5.+.35)*.085;
    }else{
        // Nothing but sky: rain of single bits, and a horizon of thin lines.
        vec2 c=uv*vec2(lens.x/lens.y*64.,30.);
        float lane=nmHash(vec2(floor(c.x),61.));
        float fall=fract(c.y/30.+rift.x*(2.5+3.*lane)+lane*9.);
        sum+=mix(vec3(.16,.10,.55),vec3(.5,.9,1.),pow(fall,9.))*pow(fall,3.)*step(.55,lane)
            *step(.3,fract(c.x))*step(.35,fract(c.y))*.75;
    }
    // Outlines: thin ice where two surfaces meet, magenta around things.
    float drawn=riftWorld<.5?1.:riftWorld<1.5?.30:riftWorld<2.5?.55:.18;
    sum+=tone*smoothstep(.0012,.006,edge)*.55*drawn;
    sum+=vec3(1.,.10,.52)*smoothstep(.05,.30,edge)*.9*drawn;
    // A scan runs away from the player and lights up what it passes.
    float front=(rift.x-.035)*330.;
    float ring=exp(-abs(far-front)*(far<front?.55:3.)/(1.+front*.05));
    sum+=tone*ring*(.16+sum*1.5);
    return sum;
}

// Loose letters in the air that rush past while the camera flies.
vec3 nmRush(vec2 uv){
    vec2 s=(uv-.5)*vec2(lens.x/lens.y,1.);
    float z=-positionAt(uv).z;
    vec3 sum=vec3(0.);
    for(int i=0;i<4;i++){
        float phase=fract(float(i)*.25+rift.x*(rift.z>.5?2.:4.5)+rift.y);
        float away=mix(9.,.35,phase);
        if(away>z)continue;
        vec2 c=s*away/.34+float(i)*13.7;
        vec2 cell=floor(c);
        float h=nmHash(cell+float(i)*31.);
        if(h<.90)continue;
        vec2 f=fract(c);
        float ink=nmLetter(floor(nmHash(cell+3.)*36.),f*vec2(1.5,1.3)-vec2(.2,.15));
        sum+=mix(vec3(.35,.90,1.),vec3(1.,.15,.55),step(.97,h))*ink*smoothstep(0.,.35,phase)*smoothstep(1.,.8,phase)*.8;
    }
    return sum;
}

// SHARED_VISITORS
// SHARED_AFTERSHOCK
// Four colours are enough: black, one cold and one hot, and white. In between there
// are only patterns of dots.
vec3 nmFour(vec3 c){
    vec2 a=mod(nmCell,4.),b=floor(a*.5),d=mod(a,2.);
    float grain=(fract(b.x*.5+b.y*b.y*.75)*.25+fract(d.x*.5+d.y*d.y*.75))-.47;
    float l=pow(max(nmBright(c),0.),.80)*1.35+grain*.42;
    vec3 cold=rift.y<.33?vec3(.02,.46,.50):rift.y<.66?vec3(.05,.44,.30):vec3(.17,.13,.56);
    cold=mix(cold,vec3(.36,.03,.20),riftMood.z*.8);
    vec3 dye=c.r>max(c.g,c.b)*1.06?vec3(.80,.04,.27):cold;
    return l<.30?vec3(.012,.004,.020):l<.86?dye:vec3(.80,.94,.88);
}
// The bar between two pictures of a tube, with the marks nobody is meant to see.
vec3 nmBlank(){
    vec2 b=nmCell*vec2(lens.x/lens.y*30.,7.);
    float ink=nmLetter(floor(nmHash(floor(b)+nmTurn(30.))*36.),fract(b)*1.3-.12)*step(1.,b.y)*step(b.y,6.);
    float marks=step(.5,fract(nmCell.x*22.))*step(nmCell.y,.14);
    return vec3(.010,.012,.016)+vec3(.55,.9,.9)*ink*.35*step(.55,nmHash(vec2(floor(b.x/5.),floor(b.y))))+vec3(.8)*marks;
}
// Changes to the finished colours, 0..1.
#ifdef NM_AFTER
vec3 nightmareInk(vec2 uv,vec3 shown){return nmAfter(uv,shown);}
#else
vec3 nightmareInk(vec2 uv,vec3 shown){
    if(rift.x<0.||rift.x>RIFT_LENGTH)return shown;
    float T=rift.x,calm=rift.z;
    vec2 screen=gl_FragCoord.xy/lens.xy;
    vec3 c=shown;
    bool data=nightmareBare();
    if(nmBar>.5)c=nmBlank();
    else if(data){
        float there=nmThere(uv);
        // Nobody would see the world behind a picture that covers everything.
        if(there<.999||!nmFull()){
            c=nmWorld(uv,shown)+nmRush(uv);
            // The more awake the program is, the more its own colour comes in from the sides.
            float red=riftMood.z*smoothstep(.15,.75,length(screen-.5)+.35*(nmDice.x-.5)+.35*riftMood.z);
            c=mix(c,vec3(1.,.10,.30)*(nmBright(c)*1.25+.02),red*.72);
            if(nmFew>0.)c=mix(c,nmFour(c*.62),nmFew);
        }
        // Pictures that fill the screen hide the walker, everybody else stands beside him.
        bool full=nmFull()||rift.w<1.5||abs(rift.w-4.)<.5;
        if(full)c=nmWalker(uv,c);
        c=nmVisitor(uv,c,there);
        if(!full)c=nmWalker(uv,c);
        // Some blocks still hold on to the place that was left, in wrong colours.
        float hold=nmDice.y>.80&&riftMood.x<.5?.085+.06*nmDice.x:.0;
        if(T<hold&&!(abs(rift.w-2.)<.5&&there>.5)){
            vec2 back=mix(uv,vec2(.5),T*1.6);
            vec3 old=texture2D(riftOld,back).rgb;
            float l=floor(nmBright(old)*6.+.5)/6.;
            vec3 odd=nmDice.z>.7?mix(vec3(.09,.0,.06),vec3(1.,.22,.55),l):mix(vec3(.0,.05,.07),vec3(.45,1.,.86),l);
            c=mix(old,odd,.85)*(.75+.25*step(.4,fract(screen.y*lens.y/4.)));
        }
    }else if(nmHome<0.){
        if(nmOld.x>-.5){
            // Pieces of the last picture, with the edges of the new one on top.
            vec2 pan=fwidth(shown.rg)+fwidth(shown.bg);
            c=texture2D(riftOld,clamp(nmOld,.002,.998)).rgb;
            float l=nmBright(c);
            if(riftMood.x<2.5){
                c=mix(c,nmDice.x>.5?vec3(.9,.10,.40)*l*1.9:vec3(.15,.95,.90)*l*1.6,step(.84,nmDice.z)*.75);
                c+=(vec3(.10,.80,.76)*pan.y+vec3(.9,.1,.4)*pan.x)*.9*smoothstep(.01,.05,T);
            }else c=mix(c,l*(nmDice.x>.5?vec3(1.25,.30,.62):vec3(.45,1.25,1.15)),.75);
        }else if(nmFew>0.)c=mix(shown,nmFour(shown),nmFew);
        else{
            // Not torn loose yet. A few blocks lose their colours just before.
            float l=floor(nmBright(shown)*5.+.5)/5.;
            c=mix(shown,l*vec3(.25,.95,1.05),step(.6,nmDice.y)*smoothstep(-.02,0.,nmLoose)*.8);
        }
    }else{
        // Back in place: too few colours at first, and a bright frame that dies away.
        float fresh=exp(-nmHome*38.);
        vec3 few=floor(shown*4.+.5)/4.;
        c=mix(shown,mix(few,nmBright(few)*vec3(.4,1.15,1.),.5),fresh);
        if(nmFew>0.)c=mix(shown,nmFour(shown),min(1.,nmFew*1.4));
        vec2 rim=min(nmIn,1.-nmIn)*nmSize*lens.xy;
        float frame1=smoothstep(2.2,.8,min(rim.x,rim.y));
        c+=vec3(.25,1.,.85)*frame1*fresh*(calm>.5?.2:.6);
    }
    c=c*nmShade+mix(vec3(.45,1.,.92),vec3(1.,.35,.55),step(.5,riftMood.z)*.8)*nmLine*(calm>.5?.3:.75);
    // Thin lines over everything, the last thing to go.
    float lines=smoothstep(.0,.03,T)*(1.-smoothstep(.22,.41,T));
    float bar=.5+.5*sin(screen.y*lens.y*2.0944);
    c*=1.-.26*lines*bar;
    // A pale band rolls down the picture on arrival.
    float roll=screen.y-(1.-(T-RIFT_LANDING)*4.6);
    c+=c*.5*lines*step(RIFT_LANDING,T)*exp(-roll*roll*240.)*(1.-calm);
    if(calm>.5)c=min(c,vec3(.72));
    return c;
}
#endif
#endif
