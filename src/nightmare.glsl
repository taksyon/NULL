// What Glitch does to the whole picture while the player is between two places.
// Part of lens.frag, fed by src/nightmare.rs. The beats are explained in src/rift.rs.
//
// The picture is cut into blocks. Every block goes its own way: it tears loose at a
// slightly different moment, shows the last picture before the jump or the bare data
// of the world, and snaps back into place, the ones in the middle first.
uniform vec4 rift;          // x: seconds since the press, below 0 = nothing going on,
                            // y: seed 0..1, z: 1 = calm version, w: who shows up 0..3
uniform vec3 riftFeet;      // where the player arrives
uniform sampler2D riftOld;      // the last picture before the jump
uniform sampler2D riftLetters;  // 40 coarse letters in a row, 6 x 8 pixels each
uniform float riftWord[12];     // the word of this jump, as places on that sheet
uniform vec2 riftSize;          // x: how many letters it has
#define RIFT_LANDING .165       // the same as LANDING in rift.rs

// The block this pixel belongs to, found once in nightmareBend.
vec3 nmDice=vec3(0.);   // three random numbers of the block
vec2 nmMid=vec2(.5);    // its middle
vec2 nmIn=vec2(.5);     // where in the block this pixel is, 0..1
vec2 nmSize=vec2(1.);
float nmHome=9.;        // seconds since it came back into place, below 0 = not yet
float nmLoose=-1.;      // seconds since it tore loose, below 0 = not yet

float nmHash(vec2 p){
    p=fract(p*vec2(.1031,.1030)+rift.y*.731);
    p+=dot(p,p.yx+33.33);
    return fract((p.x+p.y)*p.x*43.7);
}
// Squares of numbers that may be negative. pow() is not defined for those, and some
// graphics cards answer with garbage.
float nmSq(float x){return x*x;}
// A step counter for things that jump about. Slow in the calm version.
float nmTurn(float pace){return floor(rift.x*(rift.z>.5?9.:pace));}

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
// Where a pixel looks in the picture.
vec2 nightmareBend(vec2 uv){
    if(rift.x<0.)return uv;
    nmCut(uv);
    float strength=rift.z>.5?.35:1.;
    // Tearing: the blocks slip further and further. Rows go together, more or less.
    float tear=smoothstep(0.,.05,rift.x)*(1.-smoothstep(.05,.10,rift.x));
    float slip=(nmDice.z-.5)*tear*.22;
    // Reassembly: a block appears beside its place and snaps in.
    float snap=nmHome<0.?0.:exp(-nmHome*55.);
    slip+=(nmDice.z-.5)*snap*.16*step(.35,nmDice.y);
    fringe+=(slip*.12+.010*tear*(nmDice.x-.3)+.006*snap)*strength;
    // The last colour echo, wide at first and gone at the end.
    float echo=1.-smoothstep(RIFT_LANDING,.40,rift.x);
    fringe+=.0045*echo*smoothstep(.01,.04,rift.x)*strength;
    uv.x+=slip*strength;
    // Here and there the colours run down the screen like wet paint.
    float strand=nmHash(vec2(floor(uv.x*150.),77.));
    float run=(tear+snap*.6)*step(.62,nmDice.y);
    float from=floor(uv.y*7.+strand)/7.+(1.-strand)*.1;
    uv.y=mix(uv.y,max(uv.y,from),run*strength);
    return clamp(uv,.001,.999);
}
// Changes to the light of the scene, before it is turned into display colours.
vec3 nightmareLight(vec2 uv,vec3 rgb){
    return rgb;
}

// --- the bare data of the world ---------------------------------------------------

// One letter of the sheet. `f` runs from 0 to 1 across its field, y upwards.
float nmLetter(float i,vec2 f){
    if(i<0.||f.x<0.||f.x>1.||f.y<0.||f.y>1.)return 0.;
    return texture2D(riftLetters,vec2((floor(i)*6.+f.x*6.)/256.,1.-f.y)).r;
}
// One letter of the word of this jump, or nothing.
float nmWord(float i){
    for(int k=0;k<12;k++)if(abs(float(k)-i)<.5)return riftWord[k];
    return -1.;
}
float nmBright(vec3 c){return dot(c,vec3(.3,.55,.15));}

vec3 nmWorld(vec2 uv,vec3 shown){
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
    if(far<170.){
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
        else ink=nmLetter(nmWord(mod(cell.x,riftSize.x+2.)),f);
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
    sum+=tone*smoothstep(.0012,.006,edge)*.55;
    sum+=vec3(1.,.10,.52)*smoothstep(.05,.30,edge)*.9;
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

// --- somebody looks back ----------------------------------------------------------

// Brightness of the huge eye. `q` runs from -.5 to .5 from bottom to top.
float nmEye(vec2 q){
    float lid=.27*(1.-pow(abs(q.x)/.74,2.2));
    float open=smoothstep(0.,.03,lid-abs(q.y));
    vec2 o=q-vec2(.03*(rift.y-.5),0.);
    float r=length(o),turn=atan(o.y,o.x);
    float iris=smoothstep(.215,.20,r);
    float spokes=.55+.45*sin(turn*34.+sin(r*60.)*1.5);
    float v=.34*(1.-smoothstep(.25,.75,abs(q.x)));
    v=mix(v,.30+.60*spokes*smoothstep(.07,.17,r),iris);
    v=mix(v,1.,smoothstep(.022,.0,abs(r-.205)));
    v*=smoothstep(.078,.09,max(abs(o.x)*1.9,abs(o.y)*.72));      // the pupil, upright
    v=max(v,smoothstep(.034,.02,length(o-vec2(.085,.09))));     // a light in it
    // Shadow of the upper lid, then the lids themselves and the folds around them.
    v*=.35+.65*smoothstep(0.,.13,lid-q.y);
    float fold=smoothstep(.022,.0,abs(abs(q.y)-lid-.012))+.5*smoothstep(.018,.0,abs(q.y-lid*1.3-.06))*step(abs(q.x),.62);
    return clamp(mix(fold,v,open),0.,1.);
}
// How far the huge face stands out of the screen, in the same units as `q`.
float nmRelief(vec2 q){
    float jaw=mix(.17,.34,smoothstep(-.47,.02,q.y))-.05*smoothstep(.2,.5,q.y);
    vec2 e=vec2(q.x/jaw,q.y/.49);
    float h=.30*sqrt(max(0.,1.-dot(e,e)));
    vec2 s=vec2(abs(q.x),q.y);
    vec2 eye1=(s-vec2(.125,.07))*vec2(11.,15.);
    h-=.115*exp(-dot(eye1,eye1));                                                     // sockets
    h+=.038*exp(-nmSq((q.y-.145+2.8*nmSq(s.x-.10))*24.))*smoothstep(.27,.17,s.x); // brow
    float ridge=.022+.030*smoothstep(.05,-.10,q.y);
    h+=.085*exp(-q.x*q.x/(ridge*ridge))*smoothstep(-.135,-.10,q.y)*smoothstep(.17,-.09,q.y); // nose
    h+=.035*exp(-nmSq((s.x-.19)*11.)-nmSq((q.y+.02)*11.));                        // cheekbones
    h-=.045*exp(-nmSq((s.x-.17)*13.)-nmSq((q.y+.17)*8.));                         // hollow cheeks
    h+=.030*exp(-nmSq((q.y+.355)*16.)-q.x*q.x*70.);                                 // chin
    return h;
}
// Brightness of the huge face, lit from below left, with a mouth that is too wide.
float nmFace(vec2 q){
    q=(q-vec2(0.,.0))*.98;
    float h=nmRelief(q),t=.006;
    float jaw=mix(.17,.34,smoothstep(-.47,.02,q.y))-.05*smoothstep(.2,.5,q.y);
    if(length(vec2(q.x/jaw,q.y/.49))>.985)return 0.;
    vec3 n=normalize(vec3(h-nmRelief(q+vec2(t,0.)),h-nmRelief(q+vec2(0.,t)),t));
    float v=.10+1.05*max(0.,dot(n,normalize(vec3(-.62,.30,.60))))+.35*max(0.,dot(n,normalize(vec3(.9,-.35,.25))));
    vec2 s=vec2(abs(q.x),q.y);
    vec2 eye1=(s-vec2(.125,.07))*vec2(11.,15.);
    v*=1.-.93*exp(-dot(eye1,eye1)*.9);
    // The mouth: a grin with too many teeth.
    float grin=q.y+.235-1.3*q.x*q.x;
    float gape=.030*(1.-smoothstep(.08,.20,s.x));
    float mouth=smoothstep(.006,.0,abs(grin)-gape)*step(s.x,.20);
    float teeth=step(.24,fract(q.x*34.))*step(.004,abs(grin))*(1.-s.x*3.);
    v=mix(v,.85*teeth,mouth);
    return clamp(max(v,1.4*smoothstep(.016,.008,length(s-vec2(.122,.066)))),0.,1.);
}
// How far a point is outside of somebody in a long coat, in metres. The arms hang
// straight down and are a little too long. `p.y` 0 is the floor.
float nmPerson(vec2 p){
    float x=abs(p.x);
    float d=length((p-vec2(.012,1.72))*vec2(1.28,1.))-.128;                       // head
    d=min(d,max(x-.058,abs(p.y-1.54)-.10));                                       // neck
    float slope=1.555-.30*max(0.,x-.05)-2.6*nmSq(max(0.,x-.10));                    // shoulders fall away
    float coat=.245-.05*smoothstep(1.35,.98,p.y)+.07*smoothstep(1.,.35,p.y);
    float cloth=max(max(x-coat,p.y-slope),.34-p.y+.03*sin(p.x*40.));
    float arm=max(abs(x-.225-.10*(1.42-p.y))-.043,max(p.y-slope-.012,.60-p.y));
    // Sleeve and coat grow together at the shoulder.
    float near1=max(.09-abs(cloth-arm),0.);
    d=min(d,min(cloth,arm)-near1*near1*2.8);
    return min(d,max(abs(x-.10)-.062,abs(p.y-.2)-.2));                            // legs
}
// The word of this jump, `size` high, from the point `at` on.
float nmSay(vec2 q,vec2 at,float size){
    vec2 c=(q-at)/vec2(size*.75,size);
    float i=floor(c.x);
    if(c.y<0.||c.y>1.||i<0.||i>=riftSize.x)return 0.;
    return nmLetter(nmWord(i),vec2(fract(c.x),c.y));
}
vec3 nmVisitor(vec2 uv,vec3 world){
    float calm=rift.z;
    // There for a few pictures only. The calm version fades it in and out.
    float in1=calm>.5?.06:.094,out1=calm>.5?.20:.158;
    float there=calm>.5?smoothstep(in1,in1+.05,rift.x)*smoothstep(out1,out1-.05,rift.x)*.6
        :step(in1,rift.x)*step(rift.x,out1+.03*nmDice.y);
    if(there<=0.)return world;
    // The hands stay in front of whatever it is.
    if(texture2D(depthMap,uv).r<.12)there*=.22;
    vec2 q=(uv-.5)*vec2(lens.x/lens.y,1.);
    // Some lines slip sideways, as in a bad recording.
    float line=floor(q.y*46.);
    float bad=step(.80,nmHash(vec2(line,nmTurn(40.)+5.)));
    q.x+=bad*(nmHash(vec2(line,2.))-.5)*(rift.w<.5?.13:.05)*(1.-.7*calm);
    vec3 hot=vec3(1.,.09,.36),pale=vec3(1.,.80,.86),sum=world;
    if(rift.w<1.5){
        // The eye is written with letters, the face is made of square dots.
        vec2 grid=rift.w<.5?vec2(74.,54.):vec2(120.),cell=floor(q*grid),f=fract(q*grid);
        vec2 mid=(cell+.5)/grid;
        float v,body;
        if(rift.w<.5){
            v=nmEye(mid);
            float ink=nmLetter(floor(nmHash(cell+nmTurn(20.))*36.),f*1.2-.05);
            body=max(ink*smoothstep(.04,.45,v),smoothstep(.62,.95,v)*(1.-.35*step(.8,f.y)));
        }else{
            v=nmFace(mid);
            // Brighter places get bigger dots, as in a newspaper.
            float dot1=sqrt(v)*.62;
            body=step(max(abs(f.x-.5),abs(f.y-.5)),dot1)*step(.03,v);
        }
        vec3 c=mix(hot*(.22+v),pale,smoothstep(.55,1.,v))*body;
        // Black behind it, the data of the world only at the rim.
        float hole=rift.w<.5?length(q/vec2(.86,.42)):length(q/vec2(.50,.62));
        sum=world*(.10+.75*smoothstep(.75,1.25,hole))+c*(rift.w<.5?1.1:.86);
    }else if(rift.w<2.5){
        // The word fills the picture, its slices do not quite meet.
        float size=min(.62,1.62/(riftSize.x*.75));
        float slice=floor((q.y+size*.5)/size*5.);
        q.x+=(nmHash(vec2(slice,8.))-.5)*.020;
        vec2 at=vec2(-.5*riftSize.x*size*.75+size*.06,-.5*size);
        float w=nmSay(q,at,size),r=nmSay(q+vec2(.009,0.),at,size),b=nmSay(q-vec2(.009,0.),at,size);
        float rows=.55+.45*step(.35,fract(uv.y*lens.y/6.));
        sum=world*.22+vec3(1.,.12,.36)*r*.75*rows+vec3(.05,.55,.62)*b*.6*rows+pale*w*.62*rows;
        // The same word again and again, small, above and below.
        for(int k=0;k<6;k++){
            float y=(float(k)-2.5)*.165;
            y+=y>0.?.06:-.12;
            sum+=hot*.55*nmSay(q,vec2(mix(-.85,.35,nmHash(vec2(float(k),4.))),y),.045);
        }
    }else{
        // People stand where the player is about to be. All of them face the camera.
        sum*=.55;
        vec3 ahead=normalize(vec3(eyeAhead.x,0.,eyeAhead.z)),side=normalize(vec3(eyeRight.x,0.,eyeRight.z));
        vec2 s=(q*2.)*view.x;
        // Red mist behind them, so that they stand out black. It hangs at the
        // height of the horizon, wherever the player looks.
        float rise=s.y*eyeUp.y+eyeAhead.y;
        float mist=exp(-nmSq((rise-.02)*3.4))*exp(-s.x*s.x*.55);
        sum+=hot*mist*(.42+.20*step(.5,fract(gl_FragCoord.y*110./lens.y)))*vec3(.75,.8,.9);
        for(int k=0;k<6;k++){
            float i=float(k),h=nmHash(vec2(i,14.));
            float deep=6.6-.95*i;
            // Two rows, left and right in turn, like people who wait for somebody.
            float turn1=mod(i,2.)<.5?1.:-1.;
            float across=turn1*(.62+.40*i+.35*(h-.5));
            vec3 to=riftFeet+ahead*deep+side*across-eyeAt;
            float vz=dot(to,eyeAhead);
            if(vz<.6)continue;
            vec2 p=s*vz-vec2(dot(to,eyeRight),dot(to,eyeUp));
            p/=1.02+.16*h;
            float d=nmPerson(p),dot1=vz*2.*view.x/lens.y;
            float inside=smoothstep(dot1,-dot1,d);
            // Nearly black, with light creeping around the edge and broken lines.
            float glow1=exp(min(d,0.)*28.);
            float rows=step(.5,fract(gl_FragCoord.y*110./lens.y));
            vec3 cloth=vec3(.018,.0,.012)+hot*glow1*glow1*glow1*(.25+.3*rows);
            sum+=hot*.30*exp(-max(d,0.)*13.);
            sum=mix(sum,cloth,inside);
            // Two small lights where the eyes are.
            sum+=pale*1.8*smoothstep(.019,.009,length(vec2(abs(p.x-.012)-.043,p.y-1.735)));
        }
    }
    return mix(world,sum,there);
}

// Changes to the finished colours, 0..1.
vec3 nightmareInk(vec2 uv,vec3 shown){
    if(rift.x<0.)return shown;
    float T=rift.x,calm=rift.z;
    vec2 screen=gl_FragCoord.xy/lens.xy;
    vec3 c=shown;
    // Is this block showing data right now?
    bool data=nmLoose>.012&&nmHome<0.;
    if(data){
        c=nmWorld(uv,shown)+nmRush(uv);
        c=nmVisitor(uv,c);
        // Some blocks still hold on to the place that was left, in wrong colours.
        float hold=nmDice.y>.80?.085+.06*nmDice.x:.0;
        if(T<hold){
            vec2 back=mix(uv,vec2(.5),T*1.6);
            vec3 old=texture2D(riftOld,back).rgb;
            float l=floor(nmBright(old)*6.+.5)/6.;
            vec3 odd=nmDice.z>.7?mix(vec3(.09,.0,.06),vec3(1.,.22,.55),l):mix(vec3(.0,.05,.07),vec3(.45,1.,.86),l);
            c=mix(old,odd,.85)*(.75+.25*step(.4,fract(screen.y*lens.y/4.)));
        }
    }else if(nmHome<0.){
        // Not torn loose yet. A few blocks lose their colours just before.
        float l=floor(nmBright(shown)*5.+.5)/5.;
        c=mix(shown,l*vec3(.25,.95,1.05),step(.6,nmDice.y)*smoothstep(-.02,0.,nmLoose)*.8);
    }else{
        // Back in place: too few colours at first, and a bright frame that dies away.
        float fresh=exp(-nmHome*38.);
        vec3 few=floor(shown*4.+.5)/4.;
        c=mix(shown,mix(few,nmBright(few)*vec3(.4,1.15,1.),.5),fresh);
        vec2 rim=min(nmIn,1.-nmIn)*nmSize*lens.xy;
        float frame1=smoothstep(2.2,.8,min(rim.x,rim.y));
        c+=vec3(.25,1.,.85)*frame1*fresh*(calm>.5?.2:.6);
    }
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
