// Who looks back in the third beat of a Glitch. Part of nightmare.glsl.
//
// `q` is a place on the screen: 0 in the middle, y from -.5 to .5, x wider than that.
// The numbers of the visitors are those of `who` in rift.rs. All of them are seen for
// four to six pictures, so each has to be understood at a glance.
const vec3 NM_HOT=vec3(1.,.09,.36),NM_PALE=vec3(1.,.80,.86);

// --- the first four: eye, face, word, crowd ---------------------------------------

// Brightness of the huge eye. `q` runs from -.5 to .5 from bottom to top.
float nmEye(vec2 q){
    float lid=.27*(1.-pow(abs(q.x)/.74,2.2));
    float open=smoothstep(0.,.03,lid-abs(q.y));
    vec2 o=q-vec2(.03*(rift.y-.5)*(1.-riftMood.z),0.);   // awake, it looks at the player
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

// One line of the message, `size` high, from the point `at` on. `row` 2 and 3 are its
// two halves, 1 is all of it.
float nmSay(vec2 q,vec2 at,float size,float row,float count){
    vec2 c=(q-at)/vec2(size*.75,size);
    float i=floor(c.x);
    if(c.y<0.||c.y>1.||i<0.||i>=count)return 0.;
    return nmSheet(row,i,vec2(fract(c.x),c.y));
}
// Where the player looks, without up and down, and what lies to the right of it.
vec3 nmAhead(){return normalize(vec3(eyeAhead.x,0.,eyeAhead.z));}
vec3 nmSide(){return normalize(vec3(eyeRight.x,0.,eyeRight.z));}
// The screen as seen by somebody who stands at `to`: metres from the feet. z: how far
// away, below .3 means behind the camera.
vec3 nmStand(vec2 q,vec3 to){
    to-=eyeAt;
    float z=dot(to,eyeAhead);
    return vec3(q*2.*view.x*z-vec2(dot(to,eyeRight),dot(to,eyeUp)),z);
}
// Lines of a screen, 110 from top to bottom.
float nmRows(){return step(.5,fract(gl_FragCoord.y*110./lens.y));}

// The outline of Voss, one step closer at every jump. He is not in the picture, he is
// drawn on it: a thin pale line, nothing inside, and the data around him goes dark.
vec3 nmWalker(vec2 uv,vec3 c){
    if(abs(rift.w-13.)<.5||rift.x<.035)return c;
    float deep=riftMood.w;
    vec3 p=nmStand((uv-.5)*NM_WIDE,vec3(eyeAt.x,riftFeet.y,eyeAt.z)+nmAhead()*deep-nmSide()*(.42+.085*deep));
    if(p.z<.6||abs(p.x)>1.6)return c;
    float dot1=p.z*2.*view.x/lens.y,d=nmPerson(p.xy);
    c*=1.-.97*smoothstep(dot1,-dot1,d);
    c*=1.-.85*exp(-max(d,0.)*mix(9.,3.,smoothstep(8.,30.,deep)))*smoothstep(-.4,.1,p.y);
    float line=smoothstep(dot1*2.2,dot1*.8,abs(d));
    float eyes=smoothstep(.022+dot1*.4,.012,length(vec2(abs(p.x-.012)-.043,p.y-1.735)));
    return c+NM_PALE*(line*.95+eyes*1.4);
}

// --- a hand on the inside of the screen --------------------------------------------

float nmLimb(vec2 p,vec2 a,vec2 b,float r0,float r1){
    vec2 d=b-a;
    float t=clamp(dot(p-a,d)/dot(d,d),0.,1.);
    return length(p-a-d*t)-mix(r0,r1,t);
}
float nmJoinUp(float a,float b,float k){
    float h=max(k-abs(a-b),0.)/k;
    return min(a,b)-h*h*k*.25;
}
// How far a point is outside of the hand.
float nmPalm(vec2 p){
    vec2 a=abs(p-vec2(.004,-.125))-vec2(.066,.085);
    float d=length(max(a,0.))+min(max(a.x,a.y),0.)-.036;
    d=nmJoinUp(d,nmLimb(p,vec2(-.076,-.05),vec2(-.137,.225),.034,.026),.022);
    d=nmJoinUp(d,nmLimb(p,vec2(-.026,-.03),vec2(-.042,.300),.036,.027),.018);
    d=nmJoinUp(d,nmLimb(p,vec2(.027,-.04),vec2(.057,.268),.034,.026),.018);
    d=nmJoinUp(d,nmLimb(p,vec2(.076,-.07),vec2(.147,.165),.030,.022),.022);
    d=nmJoinUp(d,nmLimb(p,vec2(-.060,-.190),vec2(-.190,-.080),.045,.034),.050);
    d=nmJoinUp(d,nmLimb(p,vec2(-.190,-.080),vec2(-.232,.020),.032,.025),.012);
    return nmJoinUp(d,nmLimb(p,vec2(.006,-.24),vec2(.030,-.75),.074,.092),.060);
}
float nmPad(vec2 p,vec2 at,vec2 size){vec2 d=(p-at)/size;return dot(d,d);}
// Where the skin touches the glass, below 1. All pads grow while it presses.
float nmTouch(vec2 p,float press){
    float d=nmPad(p,vec2(-.137,.222),vec2(.021,.029));
    d=min(d,nmPad(p,vec2(-.042,.296),vec2(.022,.030)));
    d=min(d,nmPad(p,vec2(.057,.264),vec2(.021,.029)));
    d=min(d,nmPad(p,vec2(.146,.162),vec2(.018,.025)));
    d=min(d,nmPad(p,vec2(-.231,.018),vec2(.020,.028)));
    // The joints below touch only when it presses hard.
    float more=1.6-.6*press;
    d=min(d,more*nmPad(p,vec2(-.114,.118),vec2(.020,.028)));
    d=min(d,more*nmPad(p,vec2(-.037,.178),vec2(.021,.032)));
    d=min(d,more*nmPad(p,vec2(.046,.150),vec2(.020,.030)));
    d=min(d,more*nmPad(p,vec2(.116,.066),vec2(.018,.026)));
    // The balls of the hand and of the thumb.
    d=min(d,nmPad(p,vec2(.002,-.052),vec2(.092,.024)));
    d=min(d,nmPad(p,vec2(.066,-.150),vec2(.030,.066)));
    d=min(d,nmPad(p,vec2(-.066,-.160),vec2(.036,.050)));
    return d/(.62+.48*press);
}
vec3 nmHand(vec2 q,vec3 world,float age){
    float press=smoothstep(0.,.7,age);
    q=(q-vec2(rift.y>.5?.04:-.04,.075))/(1.02+.10*press+.22*riftMood.z);
    if(rift.y>.5)q.x=-q.x;
    float e=.004,d=nmPalm(q);
    // A round body behind the glass, lit from above and from the side.
    float h=sqrt(clamp(-d*22.,0.,1.));
    vec2 slope=vec2(sqrt(clamp(-nmPalm(q+vec2(e,0.))*22.,0.,1.))-h,sqrt(clamp(-nmPalm(q+vec2(0.,e))*22.,0.,1.))-h);
    vec3 n=normalize(vec3(-slope,.16));
    float lit=.14+.80*max(0.,dot(n,normalize(vec3(-.55,.50,.50))))+.30*max(0.,dot(n,normalize(vec3(.8,-.3,.2))));
    float deep=nmTouch(q,press),touch=smoothstep(1.08,.86,deep);
    // The body is engraved: lines that follow its shape, thicker where it is brighter.
    float line=abs(fract((q.y+h*.016+.25*q.x)*88.)-.5)*2.;
    float ink=smoothstep(-.18,.18,lit*1.05-line)*step(d,0.);
    // The skin on the glass shows its own fine lines, curled up around each fingertip.
    float whorl=.5+.5*sin(sqrt(deep)*21.+3.*sin(q.x*70.)*sin(q.y*52.));
    vec3 c=world*.10*smoothstep(-.02,.30,d);
    c+=NM_HOT*ink*(.30+.75*lit);
    c=mix(c,mix(NM_HOT*.9,NM_PALE*1.02,.35+.65*whorl),touch*(.60+.40*press));
    c+=NM_PALE*smoothstep(.16,.0,abs(deep-1.12))*.45*step(d,0.);
    // Its warmth has fogged the glass.
    float fog=exp(-max(d,0.)*13.)*step(0.,d);
    vec2 cell=floor(q*62.);
    c+=NM_HOT*fog*(.24+.65*nmLetter(floor(nmHash(cell)*10.),fract(q*62.)*1.3-.15)*step(.35,nmHash(cell+9.)));
    return c;
}

// --- a corridor full of doors, and one of them opens -------------------------------

vec3 nmDoors(vec2 q,float age){
    const float W=1.30,TOP=2.75,EYE=1.52,GAP=2.35,FIRST=2.45;
    vec3 d=vec3(q*1.36,1.);
    d.x+=.10*(rift.y-.5);
    float ours=rift.y>.5?1.:-1.;    // on this side
    float tx=W/max(1.e-4,abs(d.x)),ty=(d.y<0.?EYE:TOP-EYE)/max(1.e-4,abs(d.y)),t=min(tx,ty);
    vec3 p=d*t;
    float h=p.y+EYE,side=d.x<0.?-1.:1.,z=p.z;
    float fog=exp(-z*.085),w=.0022*z+.004;
    float open=smoothstep(0.,.65,age);
    vec3 cold=vec3(.42,.05,.16),c=vec3(0.);
    // Light that comes out of the open door: across the floor and up the other wall,
    // with somebody's shadow in it.
    float reach=0.,from=abs(p.x-ours*W);
    float beam=abs(z-FIRST-.10*from)-(.46*open+.34*from*open),dark=abs(z-FIRST-.02-.10*from)-(.10+.085*from);
    if(tx<ty&&side!=ours)reach=smoothstep(.05,-.05,beam)*smoothstep(2.75,2.35,h)*.75;
    else if(ty<=tx&&d.y<0.)reach=smoothstep(.03,-.03,beam);
    reach*=1.-.96*smoothstep(.03,-.03,dark)*(tx<ty?smoothstep(2.05,1.95,h):1.);
    if(z>30.)return vec3(.05,.0,.02);
    if(tx<ty){
        float slot=floor((z-FIRST)/GAP+.5),at=z-FIRST-slot*GAP;
        vec2 leaf=vec2(abs(at)-.50,h-2.08);
        float door=max(leaf.x,leaf.y);
        // Wall with a rail, frames, and doors with two panels and a handle.
        c=cold*(.20+.10*step(h,1.02)+.05*sin(z*9.));
        c+=NM_HOT*.55*smoothstep(w,0.,abs(h-1.02))*step(0.,door);
        c+=NM_HOT*.75*smoothstep(w*1.8,0.,abs(door-.045));
        if(door<0.){
            c=cold*.30;
            vec2 panel=abs(vec2(at,h-1.52))-vec2(.33,.36),low=abs(vec2(at,h-.55))-vec2(.33,.36);
            c+=NM_HOT*.36*smoothstep(w,0.,min(abs(max(panel.x,panel.y)),abs(max(low.x,low.y))));
            c+=NM_PALE*smoothstep(.035,.02,length(vec2(at-.42*side,h-1.02)));
            // A line of light below every door. Somebody is at home everywhere.
            c+=NM_HOT*1.2*smoothstep(.045,.01,h)*(.4+.6*nmHash(vec2(slot,side)));
        }
        // Numbers above the doors.
        vec2 n=vec2(at*side*-1.+.13,h-2.20)/vec2(.11,.17);
        float digit=floor(n.x);
        if(digit>=0.&&digit<3.)c+=NM_PALE*.9*nmLetter(floor(nmHash(vec2(slot*3.+digit,side+4.))*10.),vec2(fract(n.x)*1.2,n.y));
        bool all=riftMood.z>.7&&nmHash(vec2(slot,side+8.))>.4;
        if((slot==0.&&side==ours||all)&&door<0.){
            // The room behind it is nothing but light, and somebody has been waiting.
            float swing=.50-1.*open;
            float hole=smoothstep(-.012,.012,at-swing);
            float who1=nmPerson(vec2(at-.06,h*1.03));
            vec3 inside=NM_PALE*(1.02-.12*h)*(.80+.20*nmRows());
            inside=mix(inside,vec3(.02,.0,.01),smoothstep(.012,-.012,who1));
            inside+=vec3(1.,.3,.4)*2.*smoothstep(.026,.014,length(vec2(abs(at-.072)-.045,h*1.03-1.735)));
            c=mix(c,inside,hole);
            c+=NM_PALE*.8*exp(-abs(at-swing)*40.)*open;
        }
    }else if(d.y<0.){
        vec2 tile=abs(fract(vec2(p.x,z)/.65)-.5)*.65;
        c=cold*(.20+.16*step(.5,fract((floor(p.x/.65)+floor(z/.65))*.5)));
        c+=NM_HOT*.18*smoothstep(w,0.,min(.325-tile.x,.325-tile.y));
        // A runner in the middle of it.
        c+=NM_HOT*.5*smoothstep(w*1.4,0.,abs(abs(p.x)-.62));
    }else{
        c=cold*.10;
        vec2 lamp=abs(vec2(p.x,mod(z,GAP*2.)-GAP))-vec2(.16,.5);
        c+=NM_HOT*(.5*smoothstep(.02,-.02,max(lamp.x,lamp.y))+.12*exp(-max(max(lamp.x,lamp.y),0.)*4.));
    }
    c+=mix(NM_HOT,NM_PALE,.72)*reach*(.75+.25*nmRows());
    return c*fog*(.86+.14*nmRows())+vec3(.10,.0,.035)*(1.-fog);
}

// --- the player, seen from behind, turning round ------------------------------------

// The player's body from behind: hood, coat, arms, boots, and the handle of the blade
// over the right shoulder. `turn` 0 to 1 is how far the head has come round.
float nmHero(vec2 p,float turn){
    float x=abs(p.x);
    float half1=p.y>.98?mix(.150,.212,smoothstep(.98,1.38,p.y)):mix(.275,.150,smoothstep(.40,.98,p.y));
    float d=max(max(x-half1,p.y-1.42),.42-p.y+.02*sin(p.x*31.));
    d=nmJoinUp(d,nmLimb(vec2(x,p.y),vec2(.0,1.50),vec2(.185,1.385),.085,.062),.05);
    // Hood: round behind, and its brim comes out as the head turns.
    float head=nmLimb(p,vec2(.012*turn,1.690),vec2(.004,1.560),.118,.112);
    head=nmJoinUp(head,nmLimb(p,vec2(.050*turn,1.735),vec2(.118*turn,1.690),.075,.040),.05);
    head=nmJoinUp(head,nmLimb(p,vec2(.050*turn,1.600),vec2(.098*turn,1.590),.070,.030),.04);
    d=nmJoinUp(d,head,.055);
    d=min(d,nmLimb(vec2(x,p.y),vec2(.232,1.355),vec2(.292,1.085),.064,.050));
    d=min(d,nmLimb(vec2(x,p.y),vec2(.292,1.085),vec2(.268,.830),.050,.036));
    d=min(d,nmLimb(vec2(x,p.y),vec2(.100,.46),vec2(.112,.075),.078,.058));
    d=min(d,nmLimb(vec2(x,p.y),vec2(.112,.050),vec2(.150,.035),.050,.036));
    return min(d,nmLimb(p,vec2(.120,1.380),vec2(.232,1.590),.019,.017));
}
vec3 nmSelf(vec2 q,vec3 world,float age){
    float turn=smoothstep(.10,.75,age);
    // As far from the camera all the time, although the camera is still on its way.
    vec3 p=nmStand(q,vec3(eyeAt.x,riftFeet.y,eyeAt.z)+nmAhead()*(1.80-.42*riftMood.z)+nmSide()*.13);
    // A light behind, so that the body stands out black.
    vec3 c=world*.30;
    float dot1=max(p.z,.4)*2.*view.x/lens.y;
    if(p.z<.45)return c;
    // A few slices of it have slipped.
    float cut1=floor(p.y*17.);
    p.x+=(nmHash(vec2(cut1,nmTurn(30.)))-.5)*(.004+.17*step(.90,nmHash(vec2(cut1,6.))))*(1.-.7*rift.z);
    c+=NM_HOT*.62*exp(-nmSq(p.x*1.05)-nmSq((p.y-1.35)*1.05))*(.55+.45*nmRows());
    float d=nmHero(p.xy,turn),inside=smoothstep(dot1,-dot1,d);
    // Light creeps around the edges. The ledger runs across the cloth.
    float rim=exp(min(d,0.)*48.);
    vec3 cloth=vec3(.012,.002,.012)+mix(NM_HOT,NM_PALE,rim*rim)*rim*(.45+.55*nmRows());
    vec2 cell=floor(p.xy*vec2(38.,30.));
    cloth+=NM_HOT*.20*nmLetter(floor(nmHash(cell+nmTurn(20.))*10.),fract(p.xy*vec2(38.,30.))*1.3-.15)*step(.62,nmHash(vec2(cell.y,3.)))*step(p.y,1.36);
    // What everybody knows who has ever looked at this back: the sheath across it and
    // the lights along the spine. They are the only cold thing in the picture.
    vec3 ice=vec3(.45,1.,.92);
    float sheath=nmLimb(p.xy,vec2(.125,1.375),vec2(-.185,.975),.030,.026);
    cloth=mix(cloth,vec3(.010,.0,.008),smoothstep(dot1,-dot1,sheath));
    cloth+=NM_HOT*.55*smoothstep(dot1*1.8,dot1*.5,abs(sheath));
    float spine=max(abs(p.x)-.0065,abs(fract((p.y-1.02)*12.5)-.5)/12.5-.026);
    cloth+=ice*1.1*smoothstep(dot1,-dot1,spine)*step(1.02,p.y)*step(p.y,1.42)*step(.0,sheath);
    cloth+=ice*1.1*smoothstep(dot1,-dot1,nmLimb(p.xy,vec2(-.128,1.050),vec2(-.162,1.005),.006,.006));
    cloth+=ice*.9*smoothstep(dot1,-dot1,max(abs(abs(p.x)-.262)-.010,abs(p.y-1.255-.4*(abs(p.x)-.262))-.007));
    c=mix(c+NM_HOT*.35*exp(-max(d,0.)*11.),cloth,inside);
    // Then the eye.
    float look=smoothstep(.55,.90,turn),eye1=length((p.xy-vec2(.088*turn+.010,1.682))*vec2(1.,1.7));
    c+=NM_PALE*2.4*look*smoothstep(.019,.009,eye1)+NM_HOT*look*.9*exp(-eye1*30.);
    return c;
}

// --- the city, upside down ----------------------------------------------------------

vec3 nmCity(vec2 q){
    // `y` grows downwards from the street, which is above. The haze glows where the
    // far towers end.
    float y=.5-q.y,calm=rift.z;
    vec3 c=NM_HOT*(.62*exp(-nmSq((y-.40)*3.1))*(.35+.65*exp(-q.x*q.x*2.2))+.035)*vec3(1.,.75,.85);
    // Rain that falls up.
    vec2 r=vec2(q.x*95.+q.y*4.,q.y*2.2-rift.x*(calm>.5?2.:9.));
    float lane=nmHash(vec2(floor(r.x),5.));
    c+=NM_PALE*.13*step(.84,lane)*step(.72,fract(r.y+lane*7.))*step(.3,fract(r.x));
    for(int k=0;k<5;k++){
        // From the far ones, small and pale in the haze, to the near ones at the sides.
        float i=float(k),many=17.-3.3*i,x=q.x*many+i*7.7+rift.y*31.,id=floor(x),f=fract(x);
        float h=nmHash(vec2(id,40.+i)),g=nmHash(vec2(id,50.+i)),wide=.30+.17*g;
        float mid=abs((id+.5-i*7.7-rift.y*31.)/many);
        if(k>1&&mid<.12+.09*i||k>2&&g<.25)continue;
        float tall=(.24+.115*i)*(.50+.70*h);
        // Two steps, then a mast.
        float off=abs(f-.5);
        float body=min(max(off-wide,(y-tall*.82)*many),max(off-wide*.62,(y-tall)*many));
        body=min(body,max(off-.012,(y-tall-.04-.06*h)*many));
        float inside=smoothstep(.02,.0,body),near1=(i+1.)/5.;
        vec3 wall=mix(NM_HOT*.17,vec3(.010,.0,.007),near1);
        // Windows in storeys, a few of them lit.
        vec2 grid=vec2(11.+floor(6.*g),many*8.),cell=floor(vec2(f,y)*grid),in1=fract(vec2(f,y)*grid);
        float floor1=nmHash(vec2(cell.y,id+i*9.)),lamp=step(.60+.34*step(.25,floor1),nmHash(cell+id*3.1+i*17.));
        lamp*=step(abs(in1.x-.5),.34)*step(abs(in1.y-.5),.22)*step(off,wide*.56)*step(y,tall*.96);
        vec3 tone=nmHash(cell+id+3.)>.80?NM_PALE:NM_HOT;
        wall+=tone*lamp*(.20+.75*near1);
        // Storeys as thin lines, and an edge of light on the side of the haze.
        wall+=NM_HOT*.10*near1*step(.82,in1.y);
        wall+=NM_HOT*.75*near1*smoothstep(-.05/(1.+i*.3),-.0,body)*(.4+.6*step(0.,(f-.5)*-q.x));
        c=mix(c,wall,inside);
        c+=NM_HOT*2.*smoothstep(.045,.0,length(vec2(f-.5,(y-tall-.04-.06*h)*many)))*step(.35,g);
    }
    // Somebody stands on the ceiling of the world and looks down at us.
    vec2 p=(vec2(q.x-(rift.y-.5)*.12,y-.004))*mix(5.6,4.0,riftMood.z);
    float d=nmPerson(p);
    c+=NM_HOT*.50*exp(-max(d,0.)*4.);
    c=mix(c,vec3(.01,.0,.008)+NM_HOT*.7*exp(min(d,0.)*24.),smoothstep(.02,-.02,d));
    c+=NM_PALE*2.2*smoothstep(.028,.014,length(vec2(abs(p.x-.012)-.045,p.y-1.735)));
    return c*(.84+.16*nmRows());
}

// --- a heart that misses a beat -----------------------------------------------------

float nmBeat(float t){
    return .09*exp(-nmSq((t+.17)*26.))-.10*exp(-nmSq((t+.030)*75.))+1.*exp(-nmSq(t*62.))
        -.26*exp(-nmSq((t-.034)*66.))+.17*exp(-nmSq((t-.20)*17.));
}
// Height of the trace at x. Between .06 and .42 there should have been a beat.
float nmTrace(float x,float k){
    float at=nmBeat(x+.58)+nmBeat(x+.24)+nmBeat(x-.60)*1.15;
    // Something small moves where the beat is missing.
    at+=.045*sin(x*160.+k)*exp(-nmSq((x-.22)*9.));
    return at*.30;
}
vec3 nmPulse(vec2 q,float age){
    vec2 mesh=abs(fract(q*20.)-.5),fine=abs(fract(q*100.)-.5);
    vec3 c=NM_HOT*(.10*smoothstep(.46,.50,max(mesh.x,mesh.y))+.035*smoothstep(.40,.5,max(fine.x,fine.y)));
    // The same heart many times, each a little later, like hills behind each other.
    for(int k=0;k<9;k++){
        float i=float(k),base=.40-.095*i;
        float x=q.x+(nmHash(vec2(i,3.))-.5)*.05*(k==4?0.:1.),size=k==4?1.:.42+.2*nmHash(vec2(i,8.));
        if(k==4)base=-.06;
        float y=nmTrace(x,i*3.)*size,e=.0015;
        float slope=(nmTrace(x+e,i*3.)*size-y)/e;
        float d=(q.y-base-y)/sqrt(1.+slope*slope);
        if(k!=4){
            c*=1.-.5*smoothstep(.0,-.02,q.y-base-y)*smoothstep(-.07,-.03,q.y-base);
            c+=NM_HOT*.34*smoothstep(.0030,.0008,abs(d));
        }else{
            c+=mix(NM_HOT,NM_PALE,.75)*(smoothstep(.0075,.0035,abs(d))*1.25);
            c+=NM_HOT*.55*exp(-abs(d)*55.);
        }
    }
    // The beat that did not come.
    vec2 gap=abs(q-vec2(.21,.10))-vec2(.115,.20);
    float box=max(gap.x,gap.y);
    c+=NM_PALE*.8*smoothstep(.0030,.0010,abs(box))*step(-.035,min(gap.x,gap.y));
    c+=NM_HOT*.10*step(box,0.);
    vec2 n=(q-vec2(.165,.12))/vec2(.09,.12);
    if(n.x>0.&&n.x<1.)c+=NM_PALE*.95*nmLetter(36.,n*vec2(1.2,1.));
    // How many a minute. It counts down.
    float left=floor(mix(44.,0.,smoothstep(0.,.9,age)));
    vec2 m=(q-vec2(.46,.17))/vec2(.155,.23);
    float digit=floor(m.x);
    if(digit>=0.&&digit<2.)c+=NM_PALE*nmLetter(digit<.5?floor(left/10.):nmMod(left,10.),vec2(fract(m.x)*1.15,m.y))*(.7+.3*nmRows());
    return c*(.80+.20*nmRows());
}

// --- the ledger of what everybody owes ----------------------------------------------

vec3 nmLedger(vec2 q,float age){
    // The page leans back a little.
    q.x-=.05*(rift.y-.5);
    q/=1.+.42*q.y;
    q.x+=.06*q.y;
    const float TALL=.112;
    float line=floor((q.y+.62)/TALL),y=fract((q.y+.62)/TALL),row=10.-line;
    vec3 c=NM_HOT*.035;
    c+=NM_HOT*.16*smoothstep(.035,.0,y);
    if(row<0.||row>10.)return c;
    // Row 8 is the player. Awake, it writes nothing but that name.
    float you=row==8.||riftMood.z>.72?1.:0.,name=you>.5?7.:nmMod(row,7.);
    float gone=row==5.?1.:0.;
    float h=.62,t=(y-.24)/h,size=TALL*h*.75;
    float x=(q.x+.74)/size;
    vec3 tone=you>.5?NM_PALE:NM_HOT*mix(.95,.40,nmHash(vec2(row,4.)));
    float ink=nmSheet(4.+name,floor(x),vec2(fract(x),t))*step(0.,x)*step(x,12.);
    // Dots, then the sum. Its last figures run too fast to be read.
    float dots=step(12.5,x)*step(x,15.5)*step(.45,fract(x*2.))*step(abs(t-.08),.06);
    float at=floor(x)-16.,f=fract(x);
    if(at>=0.&&at<9.){
        float pace=floor(rift.x*(rift.z>.5?9.:60.)*(at/8.));
        float figure=floor(nmHash(vec2(row*13.+at,at>3.&&gone<.5?pace:1.))*10.);
        if(you>.5&&at<2.)figure=9.;
        ink+=nmLetter(gone>.5?0.:figure,vec2(f,t));
        // Points between the thousands.
        ink+=step(abs(f-.93),.05)*step(abs(t-.05),.06)*step(1.5,nmMod(at,3.));
    }
    ink+=dots*.6;
    c+=tone*ink*(you>.5?1.05:.85);
    if(you>.5){
        float bar=step(abs(y-.55),.47)*step(q.x,.80)*step(-.78,q.x);
        c+=NM_HOT*.26*bar;
        c*=1.+.3*nmRows();
    }
    // One name has been crossed out, by hand and more than once.
    if(gone>.5){
        c*=.55;
        float reach=mix(-.78,.62,smoothstep(0.,.45,age));
        for(int k=0;k<3;k++){
            float i=float(k),mid=.54+.10*(i-1.)+.05*sin(q.x*(9.+4.*i)+i*2.)+.10*(q.x-.1)*(i-1.);
            c+=NM_PALE*.95*smoothstep(.055,.025,abs(y-mid))*step(q.x,reach-.06*i)*step(-.79+.02*i,q.x);
        }
    }
    return c*(.78+.22*nmRows());
}

// --- hundreds of eyes ----------------------------------------------------------------

vec3 nmEyes(vec2 q,float age){
    vec3 c=vec3(.020,.0,.010);
    float calm=rift.z;
    // Two layers: small ones far away, large ones in front.
    for(int k=0;k<2;k++){
        float n=k==0?17.:8.4-2.2*riftMood.z;
        vec2 g=q*vec2(.62,1.)*n+float(k)*3.7;
        g.x+=.5*mod(floor(g.y),2.);
        vec2 cell=floor(g),luck=vec2(nmHash(cell+float(k)*50.),nmHash(cell+30.+float(k)*50.));
        if(k==1&&luck.x<.52)continue;
        float size=k==0?.62+.38*luck.y:.80+.25*luck.y;
        vec2 p=(fract(g)-.5-(luck.yx-.5)*.16)/size;
        // Each opens at its own moment, some blink once more.
        float wake=smoothstep(0.,.22,age-.72*nmHash(cell+7.)+.10);
        if(calm<.5)wake*=1.-step(.93,nmHash(cell+nmTurn(60.)));
        float lid=.30*wake*(1.-pow(min(abs(p.x)/.46,1.),2.1)),in1=smoothstep(0.,.035,lid-abs(p.y));
        float line=smoothstep(.040,.012,abs(abs(p.y)-lid))*step(abs(p.x),.46);
        // All of them look at the player: towards the middle of the picture.
        vec2 mid=(cell+.5-vec2(.5*mod(cell.y,2.),0.)-float(k)*3.7)/n/vec2(.62,1.);
        vec2 look=-mid*vec2(.17,.12)*(1.-.6*riftMood.z);
        float r=length(p-look);
        float iris=smoothstep(.215,.19,r),pupil=smoothstep(.105,.085,r)*(1.-smoothstep(.030,.018,length(p-look-vec2(.05,.05))));
        vec3 ball=mix(NM_PALE*(.60+.35*luck.y),NM_HOT*(.55+.5*smoothstep(.08,.20,r)),iris);
        ball*=(1.-pupil)*(.40+.60*smoothstep(0.,.16,lid-p.y));
        float far=k==0?.42+.25*luck.x:1.;
        // The front ones stand on a dark ground, so that the small ones end behind them.
        if(k==1)c*=1.-.92*smoothstep(1.05,.80,length(p*vec2(1.9,2.6)));
        c=mix(c,ball*far,in1);
        c+=NM_HOT*line*far*.9;
        // Skin around them.
        c+=NM_HOT*.13*far*smoothstep(.030,.010,abs(abs(p.y)-lid*1.35-.05))*step(abs(p.x),.36)*wake;
    }
    return c*(.74+.26*nmRows());
}

// --- a child has drawn a house --------------------------------------------------------

float nmStroke(vec2 p,vec2 a,vec2 b){
    vec2 d=b-a;
    float t=clamp(dot(p-a,d)/dot(d,d),0.,1.);
    return length(p-a-d*t);
}
float nmBox(vec2 p,vec2 a,vec2 b){
    return min(min(nmStroke(p,a,vec2(b.x,a.y+.004)),nmStroke(p,vec2(b.x,a.y),b)),min(nmStroke(p,b,vec2(a.x-.004,b.y)),nmStroke(p,vec2(a.x,b.y+.006),a)));
}
// Somebody made of strokes: a head without a face, a body, two arms and two legs.
float nmKid(vec2 p,float size){
    p/=size;
    float d=abs(length(p-vec2(0.,.150))-.032);
    d=min(d,nmStroke(p,vec2(0.,.117),vec2(.003,.050)));
    d=min(d,nmStroke(p,vec2(.0,.100),vec2(-.052,.078)));
    d=min(d,nmStroke(p,vec2(.0,.100),vec2(.052,.082)));
    d=min(d,nmStroke(p,vec2(.003,.052),vec2(-.026,.0)));
    return min(d,nmStroke(p,vec2(.003,.052),vec2(.028,.0)))*size;
}
vec3 nmHouse(vec2 q,float age){
    // An unsteady hand, and a picture that is not held still.
    float turn=nmTurn(16.);
    q+=.0035*vec2(sin(q.y*47.+turn*2.),sin(q.x*41.+turn*3.))+.0018*sin(q.yx*163.+turn);
    q/=1.02+.10*riftMood.z;
    float d=nmBox(q,vec2(-.30,-.20),vec2(.14,.10));                       // walls
    d=min(d,min(nmStroke(q,vec2(-.35,.095),vec2(-.075,.33)),nmStroke(q,vec2(-.085,.33),vec2(.19,.09))));   // roof
    d=min(d,nmBox(q,vec2(-.115,-.20),vec2(-.03,-.045)));                    // door
    d=min(d,nmBox(q,vec2(-.255,-.03),vec2(-.165,.06)));                     // windows
    d=min(d,nmBox(q,vec2(.02,-.03),vec2(.105,.06)));
    d=min(d,min(nmStroke(q,vec2(-.21,-.03),vec2(-.212,.06)),nmStroke(q,vec2(-.255,.014),vec2(-.165,.018))));
    d=min(d,min(nmStroke(q,vec2(.062,-.03),vec2(.060,.06)),nmStroke(q,vec2(.02,.018),vec2(.105,.014))));
    d=min(d,min(nmStroke(q,vec2(.055,.205),vec2(.055,.315)),min(nmStroke(q,vec2(.055,.315),vec2(.11,.315)),nmStroke(q,vec2(.11,.315),vec2(.11,.160)))));
    d=min(d,min(nmStroke(q,vec2(-.82,-.205),vec2(-.1,-.195)),nmStroke(q,vec2(-.12,-.195),vec2(.86,-.21))));   // ground
    // Smoke: one long curl.
    float s=clamp((q.y-.32)/.17,0.,1.);
    d=min(d,abs(q.x-.085-.030*sin(s*17.)*(.3+s))/1.7+step(q.y,.32)+step(.49,q.y));
    // The family: two grown up, one small.
    d=min(d,min(nmKid(q-vec2(.30,-.20),1.05),nmKid(q-vec2(.44,-.20),.98)));
    float who1=nmKid(q-vec2(.565,-.20),.66);
    // Chalk breaks up on rough paper.
    float grain=nmHash(floor(q*240.))*.55+nmHash(floor(q*95.))*.45;
    float chalk=smoothstep(.0085,.0030,d+.0045*grain);
    vec3 c=vec3(.014,.004,.012)+vec3(.05,.01,.03)*nmHash(floor(q*150.));
    c+=NM_PALE*.95*chalk*(.55+.45*grain);
    // The sun is red and has too many rays.
    vec2 o=q-vec2(-.60,.30);
    float r=length(o),a=atan(o.y,o.x);
    float sun=min(abs(r-.070),abs(fract(a*2.865)-.5)*r*.35+step(r,.095)+step(.150+.03*sin(a*9.),r));
    c+=NM_HOT*1.15*smoothstep(.0085,.0025,sun+.004*grain);
    // Somebody is at the window.
    float eyes=length(vec2(abs(q.x+.235)-.010,q.y-.036));
    c+=NM_HOT*1.6*smoothstep(.0065,.003,eyes);
    // The small one has been scribbled over, again and again, harder than anything else.
    c+=NM_PALE*.9*smoothstep(.0085,.0030,who1+.0045*grain);
    vec2 k=q-vec2(.565,-.145);
    float rub=1.;
    for(int i=0;i<4;i++){
        float n=float(i),b=.7+n*.9+rift.y*2.;
        vec2 e=vec2(cos(b)*k.x+sin(b)*k.y,-sin(b)*k.x+cos(b)*k.y);
        float reach=.075+.012*n;
        rub=min(rub,abs(e.y-.052*sin(e.x*72.+n*2.))/3.4+step(reach,abs(e.x)));
    }
    c+=NM_HOT*1.25*smoothstep(.0060,.0020,rub+.0015*grain)*step(length(k)*9.,.55+age*1.2);
    // It is an old recording of a drawing.
    float bar=.62+.38*step(.36,fract(gl_FragCoord.y*160./lens.y));
    return c*bar;
}

// --- a room that is not there ----------------------------------------------------------

// Where a line of sight meets a box. x: how far, below 0 is a miss. yzw: its side.
vec4 nmCrate(vec3 o,vec3 d,vec3 at,vec3 half1){
    vec3 k=1./(abs(d)+1.e-5)*(1.-2.*step(d,vec3(0.))),n=k*(o-at),e=abs(k)*half1,a=-n-e,b=-n+e;
    float near1=max(max(a.x,a.y),a.z),far=min(min(b.x,b.y),b.z);
    if(near1>far||far<0.)return vec4(-1.);
    return vec4(near1,-sign(d)*step(a.yzx,a.xyz)*step(a.zxy,a.xyz));
}
// The chair: seat, back, four legs and two rails. It faces the player.
vec4 nmChair(vec3 o,vec3 d){
    vec4 best=vec4(-1.),hit;
    for(int i=0;i<9;i++){
        vec3 at,size;
        if(i==0){at=vec3(0.,.455,0.);size=vec3(.215,.018,.210);}
        else if(i==1){at=vec3(0.,.900,.205);size=vec3(.195,.060,.012);}
        else if(i==2){at=vec3(0.,.715,.202);size=vec3(.195,.032,.011);}
        else if(i<7){
            float s=mod(float(i),2.)<.5?-1.:1.,b=i<5?-1.:1.;
            at=vec3(.190*s,b>0.?.480:.220,.190*b);size=vec3(.017,b>0.?.480:.220,.017);
        }else{
            float s=i==7?-1.:1.;
            at=vec3(.190*s,.200,0.);size=vec3(.010,.012,.190);
        }
        hit=nmCrate(o,d,at,size);
        if(hit.x>0.&&(best.x<0.||hit.x<best.x))best=hit;
    }
    return best;
}
vec3 nmRoom(vec2 q){
    vec3 o=vec3(0.,1.46,0.),d=normalize(vec3(q.x*1.16,q.y*1.12-.27,1.));
    vec3 chair=vec3(.10*(rift.y-.5),0.,2.75-.65*riftMood.z),lamp=vec3(chair.x,1.98,chair.z-.42);
    float yaw=(rift.y-.5)*.9*(1.-riftMood.z),cs=cos(yaw),sn=sin(yaw);
    // The room around: 3.8 m wide, 2.7 m high, 5.4 m deep.
    vec3 low=vec3(-1.9,0.,-1.),high=vec3(1.9,2.7,4.7);
    vec3 to=(mix(low,high,step(0.,d))-o)/(abs(d)+1.e-5)*(1.-2.*step(d,vec3(0.)));
    float t=min(to.x,min(to.y,to.z));
    vec3 n=t==to.x?vec3(-sign(d.x),0.,0.):t==to.y?vec3(0.,-sign(d.y),0.):vec3(0.,0.,-1.);
    // The chair stands turned a little.
    vec3 lo=o-chair,co=vec3(cs*lo.x-sn*lo.z,lo.y,sn*lo.x+cs*lo.z),cd=vec3(cs*d.x-sn*d.z,d.y,sn*d.x+cs*d.z);
    vec4 hit=nmChair(co,cd);
    bool wood=hit.x>0.&&hit.x<t;
    if(wood){t=hit.x;n=vec3(cs*hit.y+sn*hit.w,hit.z,-sn*hit.y+cs*hit.w);}
    vec3 p=o+d*t,l=lamp-p;
    float far=length(l),cone;
    l/=far;
    // A lamp with a shade: a hard circle of light below, a trace of it everywhere else.
    cone=smoothstep(.46,.60,l.y);
    float light=(.06+max(0.,dot(n,l)))*(.10+1.25*cone)/(.35+.42*far*far);
    float paint=.62;
    if(!wood){
        if(n.y>.5){
            // Its shadow lies on the floor.
            vec3 f=p-chair,fo=vec3(cs*f.x-sn*f.z,f.y+.002,sn*f.x+cs*f.z),fl=vec3(cs*l.x-sn*l.z,l.y,sn*l.x+cs*l.z);
            if(nmChair(fo,fl).x>0.)light*=.05;
            vec2 slab=abs(fract(p.xz/.40)-.5);
            paint=.50-.26*smoothstep(.475,.495,max(slab.x,slab.y));
            // A drain, and what ran into it.
            float drain=length(p.xz-chair.xz-vec2(.62,-.52));
            paint*=1.-.75*step(drain,.085)*step(.35,fract(p.x*52.));
            paint*=1.-.55*smoothstep(.50,.0,abs(p.x-chair.x-.30+.12*sin(p.z*7.))+max(0.,abs(p.z-chair.z+.32)-.26));
        }else if(n.y<-.5)paint=.22;
        else{
            vec2 w=vec2(abs(n.x)>.5?p.z:p.x,p.y),tile=abs(fract(w/vec2(.20,.10)+vec2(.5*mod(floor(w.y/.10),2.),0.))-.5);
            paint=w.y<1.42?.50-.22*max(step(.480,tile.x),step(.455,tile.y)):.36;
            paint*=.72+.28*sin(w.x*3.1+1.7*sin(w.y*2.3))*sin(w.y*2.1);
            paint*=1.-.45*smoothstep(.5,0.,w.y);
        }
    }else paint=.75;
    float v=paint*light+.010*paint;
    // The lamp itself hangs in the picture, and the air below it is full of dust.
    vec3 b=o-lamp;
    float along=-dot(b,d),miss=length(b+d*along),high1=o.y+d.y*along-lamp.y,out1=length((o+d*along-lamp).xz);
    if(along<t){
        v+=.045*smoothstep(.62,.50,(lamp.y-(o.y+d.y*along))<0.?1.:out1/max(.05,-high1+.10));
        float shade=max(out1-.045-.62*max(0.,.21-high1)*step(0.,high1),max(-high1,high1-.21));
        v=mix(v,.018,smoothstep(.006,-.002,shade));
        v=mix(v,.012,smoothstep(.006,.002,out1)*step(.2,high1));
        v+=1.6*smoothstep(.075,.045,miss)*step(high1,.012);
    }
    v=v/(.42+v)*1.32;
    // Film from another time: hardly any colour, and grain.
    float grain=nmHash(gl_FragCoord.xy*.37+nmTurn(60.))-.5;
    v=max(0.,v+grain*.075*(.35+v));
    return mix(vec3(.93,1.,.82),vec3(1.,.93,.86),v)*v*(1.-.55*dot(q,q));
}

// --- Voss has arrived --------------------------------------------------------------------

vec3 nmVoss(vec2 q,vec3 world,float age){
    vec2 p=q*(1.22-.16*smoothstep(0.,1.,age))+vec2(0.,1.555);
    float line=floor(p.y*60.);
    p.x+=(nmHash(vec2(line,nmTurn(40.)))-.5)*(.012+.16*step(.93,nmHash(vec2(line,nmTurn(20.)+3.))))*(1.-.7*rift.z);
    float d=nmPerson(p);
    vec3 c=world*.12+NM_HOT*(.42+.25*nmRows())*exp(-max(d,0.)*3.4);
    // The outline again and again, the way he has come.
    float rings=smoothstep(.0045,.0015,abs(mod(d,.062)-.031))*step(0.,d)*exp(-d*5.);
    c+=NM_PALE*rings*.75;
    float inside=smoothstep(.003,-.003,d);
    vec3 cloth=vec3(.008,.0,.006)+NM_HOT*.55*exp(min(d,0.)*30.)*nmRows();
    // Letters move in the dark of him.
    vec2 cell=floor(p*vec2(44.,36.));
    cloth+=NM_HOT*.20*nmLetter(floor(nmHash(cell+nmTurn(20.))*36.),fract(p*vec2(44.,36.))*1.3-.15)*step(.60,nmHash(cell+2.))*smoothstep(1.62,1.35,p.y);
    c=mix(c,cloth,inside);
    c+=NM_PALE*1.15*smoothstep(.0055,.0020,abs(d));
    float eyes=length(vec2(abs(p.x-.012)-.043,(p.y-1.735)*1.35));
    c+=NM_PALE*2.4*smoothstep(.017,.010,eyes)+NM_HOT*1.1*exp(-eyes*34.);
    return c;
}

// --- all of them -------------------------------------------------------------------------

// There for a few pictures only, from x to y. The calm version fades it in and out. For
// an attentive program they stay two pictures longer, where the view is hidden anyway.
vec2 nmWhen(){return rift.z>.5?vec2(.06,.20):vec2(.094,.158+.035*riftMood.z);}
// How much of the visitor this pixel shows.
float nmThere(vec2 uv){
    vec2 t=nmWhen();
    float there=rift.z>.5?smoothstep(t.x,t.x+.05,rift.x)*smoothstep(t.y,t.y-.05,rift.x)*.6
        :step(t.x,rift.x)*step(rift.x,t.y+.03*nmDice.y);
    // The hands stay in front of whatever it is. Only in the room there are none.
    if(there>0.&&texture2D(depthMap,uv).r<.12&&(rift.w<11.5||rift.w>12.5))there*=.22;
    return there;
}
// Some visitors bring a picture of their own that leaves nothing of the world.
bool nmFull(){return rift.w>4.5&&rift.w<12.5&&abs(rift.w-6.)>.5;}
vec3 nmVisitor(vec2 uv,vec3 world,float there){
    if(there<=0.)return world;
    float calm=rift.z,heed=riftMood.z;
    vec2 when=nmWhen();
    float age=clamp((rift.x-when.x)/(when.y-when.x),0.,1.);
    vec2 q=(uv-.5)*NM_WIDE;
    // Some lines slip sideways, as in a bad recording.
    float line=floor(q.y*46.);
    float bad=step(.80,nmHash(vec2(line,nmTurn(40.)+5.)));
    q.x+=bad*(nmHash(vec2(line,2.))-.5)*(rift.w<.5?.13:rift.w>8.5&&rift.w<9.5?.012:rift.w>11.5&&rift.w<12.5?0.:.05)*(1.-.7*calm);
    vec3 hot=NM_HOT,pale=NM_PALE,sum=world;
    if(rift.w<1.5){
        // The eye is written with letters, the face is made of square dots.
        vec2 grid=rift.w<.5?vec2(74.,54.):vec2(120.),cell=floor(q*grid),f=fract(q*grid);
        vec2 mid=(cell+.5)/grid*(1.-.22*heed);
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
        // The word fills the picture, its slices do not quite meet. Long ones need two lines.
        bool two=riftSize.z>.5;
        float size=min(two?.30:.62,1.62/(max(riftSize.y,riftSize.z)*.75));
        float row=2.;
        vec2 p=q;
        if(two){row=q.y>0.?2.:3.;float mid=.055;row=q.y>mid?2.:3.;p.y+=(q.y>mid?-.5*size-.030:.5*size+.030)-mid;}
        float count=row<2.5?riftSize.y:riftSize.z;
        float slice=floor((p.y+size*.5)/size*5.);
        p.x+=(nmHash(vec2(slice+row*9.-18.,8.))-.5)*.020;
        vec2 at=vec2(-.5*count*size*.75+size*.06,-.5*size);
        float w=nmSay(p,at,size,row,count),r=nmSay(p+vec2(.009,0.),at,size,row,count),b=nmSay(p-vec2(.009,0.),at,size,row,count);
        float rows=.55+.45*step(.35,fract(uv.y*lens.y/6.));
        sum=world*.22+vec3(1.,.12,.36)*r*.75*rows+vec3(.05,.55,.62)*b*.6*rows+pale*w*.62*rows;
        // The same word again and again, small, above and below.
        for(int k=0;k<6;k++){
            float y=(float(k)-2.5)*.165;
            y+=y>0.?.06:-.12;
            if(two&&abs(y-.03)<size+.06)continue;
            sum+=hot*.55*nmSay(q,vec2(mix(-.85,.35,nmHash(vec2(float(k),4.))),y),.045,1.,riftSize.x);
        }
    }else if(rift.w<3.5){
        // People stand where the player is about to be. All of them face the camera.
        sum*=.55;
        vec3 ahead=nmAhead(),side=nmSide();
        vec2 s=(q*2.)*view.x;
        // Red mist behind them, so that they stand out black. It hangs at the
        // height of the horizon, wherever the player looks.
        float rise=s.y*eyeUp.y+eyeAhead.y;
        float mist=exp(-nmSq((rise-.02)*3.4))*exp(-s.x*s.x*.55);
        sum+=hot*mist*(.42+.20*nmRows())*vec3(.75,.8,.9);
        for(int k=0;k<6;k++){
            float i=float(k),h=nmHash(vec2(i,14.));
            float deep=(6.6-.95*i)*(1.-.45*heed);
            // Two rows, left and right in turn, like people who wait for somebody.
            float turn1=mod(i,2.)<.5?1.:-1.;
            float across=turn1*(.62+.40*i+.35*(h-.5))*(1.-.35*heed);
            vec3 p=nmStand(q,riftFeet+ahead*deep+side*across);
            if(p.z<.6)continue;
            p.xy/=1.02+.16*h;
            float d=nmPerson(p.xy),dot1=p.z*2.*view.x/lens.y;
            float inside=smoothstep(dot1,-dot1,d);
            // Nearly black, with light creeping around the edge and broken lines.
            float glow1=exp(min(d,0.)*28.);
            vec3 cloth=vec3(.018,.0,.012)+hot*glow1*glow1*glow1*(.25+.3*nmRows());
            sum+=hot*.30*exp(-max(d,0.)*13.);
            sum=mix(sum,cloth,inside);
            // Two small lights where the eyes are.
            sum+=pale*1.8*smoothstep(.019,.009,length(vec2(abs(p.x-.012)-.043,p.y-1.735)));
        }
    }
    else if(rift.w<4.5)sum=nmHand(q,world,age);
    else if(rift.w<5.5)sum=nmDoors(q,age);
    else if(rift.w<6.5)sum=nmSelf(q,world,age);
    else if(rift.w<7.5)sum=nmCity(q);
    else if(rift.w<8.5)sum=nmPulse(q,age);
    else if(rift.w<9.5)sum=nmLedger(q,age);
    else if(rift.w<10.5)sum=nmEyes(q,age);
    else if(rift.w<11.5)sum=nmHouse(q,age);
    else if(rift.w<12.5)sum=nmRoom(q);
    else sum=nmVoss(q,world,age);
    return mix(world,sum,there);
}
