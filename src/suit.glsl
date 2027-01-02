// The player's suit. Included by actor.frag, and only the player's own body and arms get here,
// so nobody else pays for it. The fourth number of a corner's colour says what a part is made of;
// tools/suit_shapes.py has the same list. Except on the under-suit there is no picture for any
// of it. meshUV.x says how much light the suit itself lets through to a place, and meshUV.y how
// much an edge has been rubbed (on hoses: metres along them).
//
// All of it is nearly black. What tells the parts apart is how they shine: cloth hardly, paint a
// little, lacquer like water, and rubbed edges like the metal they are.
const float FABRIC=10.,SHELL=20.,WEAVE=30.,GUNMETAL=40.,HOSE=50.,GLASS=60.,LENS=70.,LIGHT=80.;

// A coat of water or lacquer mirrors the place around it.
vec3 sheen(vec3 N,vec3 v,vec3 f0,float dull,float much,float far){
    vec3 share=fresnel(f0,clamp(dot(N,v),0.,1.))*much;
    if(share.g<.003)return vec3(0.);
    return mirrored(reflect(-v,N),dull,quality.x>0.?smoothstep(7.,4.,far):0.)*share;
}
vec3 suit(vec3 N,vec3 v){
    float kind=col.a*255.,far=length(eye-p),nv=clamp(dot(N,v),0.,1.);
    #define IS(k) (abs(kind-k)<4.)
    if(IS(LIGHT)){
        // Thin tubes: brightest in the middle, a little uneven from piece to piece.
        float piece=.80+.35*fract(sin(dot(floor(local.xy*90.),vec2(12.9,78.2)))*437.5);
        return linearColor(col.rgb)*piece*(1.1+1.1*nv*nv)*(1.-torn.z);
    }
    // Blade, sheath and launcher come from armor.rs and say with their colour alone what they are.
    bool weapon=kind>100.,cloth=kind<4.;
    if(weapon&&max(max(col.r,col.g),col.b)>.94)return linearColor(col.rgb)*1.8*(1.-torn.z);
    float light=cloth?col.g:weapon?1.:meshUV.x,rub=cloth||IS(HOSE)?0.:meshUV.y;
    float ao=light*(1.-shade.w);
    float near=quality.x>0.?smoothstep(2.4,.7,far):0.,open_=1.-room.a;
    // Which way is this surface built? The unposed body knows, however it stands now.
    vec3 k=abs(cross(dFdx(local),dFdy(local)));
    bool top=k.y>k.x&&k.y>k.z;
    vec2 q=top?local.xz:k.x>k.z?local.zy:local.xy;
    float pixel=max(length(dFdx(q)),length(dFdy(q)));   // metres
    vec4 wide=texture2D(wear,q*1.7+.13),grain=texture2D(wear,q*6.1);
    float wet=open_*weather.y*smoothstep(-.6,.5,N.y);
    vec3 base=col.rgb,flat_=N,tilt=vec3(0.);
    float rough=.6,metal=0.,blade=0.;
    // Directions on the surface, for everything that is woven or ribbed.
    vec3 across=normalize(cross(vec3(.05,1.,.02),N)),up_=cross(N,across);
    smoothN=N;
    if(cloth){
        // Woven muscle and rubber ribs, painted by tools/suit_cloth.py.
        base=texture2D(paint,meshUV).rgb;
        vec4 f=texture2D(finish,meshUV);
        vec2 slope=f.ag*2.-1.;
        rough=f.r;
        float rubber=smoothstep(.62,.50,rough);
        // Single threads, as soon as a pixel is small enough to show them.
        float seen=near*smoothstep(.0005,.0002,pixel)*(1.-rubber);
        if(seen>0.){
            vec2 w=vec2(sin((q.x+q.y)*5200.),sin((q.x-q.y)*5200.));
            slope+=w*.13*seen;
            base*=1.+.22*w.x*w.y*seen;
        }
        float steep=dot(slope,slope);
        if(steep>.8)slope*=sqrt(.8/steep);
        N=towards(bumped(N,slope),v);
        base*=.66+.24*wide.g;
        fuzz=.35*(1.-rubber)*(1.-wet);
        coat=(.05+.24*rubber)+.55*wet;coatRough=mix(.44,.24,wet);
    }else if(IS(FABRIC)){
        // Coated shell cloth: a fine grid of stronger threads, and dents that stay in it.
        vec2 g=abs(fract(q*170.)-.5);
        float grid=smoothstep(.40,.47,max(g.x,g.y))*near*smoothstep(.0022,.0009,pixel);
        tilt=across*(wide.g-.5)*.34+up_*(wide.a-.5)*.30+across*(grain.g-.5)*.10;
        base*=.66+.26*wide.r+.26*grid;
        rough=.66-.10*grid+.16*(grain.r-.5);
        fuzz=.12*(1.-wet);
        coat=.22+.70*wet;coatRough=mix(.46,.20,wet);
    }else if(IS(WEAVE)){
        // Carbon in lacquer: bundles that go over two and under two, each leaning its own way.
        vec2 c=q*520.;
        float seen=quality.x>0.?smoothstep(.0014,.0005,pixel):0.;
        vec2 cell=floor(c);
        float over=step(2.,mod(cell.x+cell.y,4.));
        vec2 d=fract(c)-.5;
        base*=mix(1.,mix(.68,1.38,over)*(1.-.5*pow(abs(over>.5?d.x:d.y)*2.,4.)),seen);
        tilt=(over>.5?across*d.x:up_*d.y)*.42*seen;
        metal=.35;rough=.46+.12*(grain.r-.5);
        coat=.85;coatRough=.16+.22*smoothstep(.45,.75,wide.r);
    }else if(weapon){
        float steel=smoothstep(.10,.31,col.r);
        blade=.30+.70*steel;
        base*=.72+.40*grain.r;
        metal=.90*steel;rough=mix(.68,.36,steel)+.24*(grain.g-.5);
        tilt=(across*(grain.b-.5)+up_*(grain.a-.5))*.10;
        coat=.12;coatRough=.34;
    }else if(IS(GUNMETAL)){
        base*=.80+.45*grain.r;
        metal=.90;rough=.44+.30*(grain.g-.5)-.10*rub;
        base=mix(base,vec3(.50,.52,.53),.45*rub*smoothstep(.35,.60,grain.a));
        tilt=(across*(grain.b-.5)+up_*(grain.a-.5))*.10;
    }else if(IS(HOSE)){
        // Ribs across. Their direction comes from how the number along the hose changes.
        vec3 dx=dFdx(p),dy=dFdy(p);
        vec3 way=dx*dFdx(meshUV.y)+dy*dFdy(meshUV.y);
        way=way/max(length(way),1e-9);
        float x=meshUV.y/.0042*6.2832,seen=smoothstep(.0020,.0009,fwidth(meshUV.y));
        tilt=-way*cos(x)*.75*seen;
        base*=mix(1.,.55+.75*(.5+.5*sin(x)),seen)*(.8+.4*grain.r);
        ao*=mix(1.,.62+.38*smoothstep(-.6,.6,sin(x)),seen);
        rough=.52;coat=.30+.4*wet;coatRough=.30;
    }else if(IS(GLASS)||IS(LENS)){
        bool lens=IS(LENS);
        float dirt=smoothstep(.50,.80,wide.r)*(lens?.25:.6);
        coat=2.2*(1.-.6*dirt);coatRough=mix(.08,.30,dirt);
        vec3 rgb=surfaceLight(p,N,v,vec4(base*(lens?.25:.35),ao),.35,0.);
        float f5=pow(1.-nv,5.);
        rgb+=mirrored(reflect(-v,N),.25*dirt,1.)*mix(lens?vec3(.20,.42,.46):vec3(.30,.36,.40),vec3(1.),f5)*mix(.5,1.,ao)*.7;
        if(lens){
            // Far behind the front lies a small sensor, and it is awake. One sees it best from ahead.
            float deep=pow(nv,34.),ring=smoothstep(.74,.82,nv)*smoothstep(.93,.86,nv);
            rgb+=linearColor(col.rgb)*(.07+2.4*deep+.75*ring)*(1.-torn.z);
        }
        return rgb;
    }else{
        // Ceramic paint, thin, over metal. It goes first where hands, walls and straps rub.
        float bare=smoothstep(.56,.70,rub*.62+(grain.r-.5)*.70+(wide.g-.5)*.45);
        // Scratches: long and few, through the paint.
        if(quality.x>0.&&far<9.){
            vec2 s=vec2(q.x*.94-q.y*.34,q.x*.34+q.y*.94);
            float cut=abs(texture2D(wear,s*vec2(11.,1.3)+.37).g-.5)*2.;
            bare=max(bare,(1.-smoothstep(.0,.030,cut))*smoothstep(.60,.76,wide.a)*.40);
        }
        float pale=smoothstep(.10,.30,base.g);
        // Clouds of soot and street dirt, soft ones, and thickest where nobody wipes.
        vec4 cloud=texture2D(wear,q*.9+.4,3.);
        float soot=.8*smoothstep(.56,.40,cloud.r)+.9*(1.-light);
        base*=(.94+.12*cloud.g)*(1.-.30*min(1.,soot));
        metal=.42*pale;
        rough=mix(.50,.42,pale)+.07*(grain.g-.5)+.14*min(1.,soot);
        base=mix(base,vec3(.50,.515,.52),bare);
        metal=mix(metal,.90,bare);rough=mix(rough,.36,bare);
        tilt=(across*(grain.g-.5)+up_*(grain.a-.5))*(.03+.12*bare);
        coat=(.27-.18*pale)*(1.-bare);coatRough=.30+.20*grain.g;
    }
    if(!cloth)N=towards(normalize(N+tilt),v);
    if(wet>.02){
        base*=1.-wet*(cloth?.30:IS(FABRIC)?.22:.08);
        if(!cloth){coat=max(coat,.55*wet);coatRough=mix(coatRough,.15,wet*.7);}
        if(quality.x>0.&&far<6.){
            // Drops lie on top, so they do not care for what is below.
            vec3 water=beads(q,top?0.:1.)*wet*smoothstep(6.,2.5,far)*(cloth?.35:1.);
            if(water.z>0.){
                smoothN=normalize(flat_+(across*water.x+up_*water.y)*.5);
                N=normalize(mix(N,smoothN,.5*min(1.,water.z)));
                coat+=1.1*min(1.,water.z);coatRough=.10;
            }
        }
    }
    rough=clamp(rough,.12,.95);
    if(wound.w!=0.)bloodied(base,N,rough,metal);
    vec3 plain=linearColor(base);
    vec3 rgb=surfaceLight(p,N,v,vec4(base,ao),rough,metal);
    // Lit floors send light back up.
    rgb+=room.a*room.rgb*plain*ao*(.5-.5*N.y)*(.30+.30*smoothstep(1.5,.2,local.y))*(1.-metal);
    if(far<16.){
        float smooth_=clamp(1.15-rough*1.5,0.,1.);
        rgb+=sheen(N,v,mix(vec3(.04),plain,metal),.55,smooth_*smooth_*ao,far);
        rgb+=sheen(smoothN,v,vec3(.03),.35,min(coat,1.)*.45*ao,far);
    }
    // The sky, the signs and the far end of a room catch every edge that turns away. It is
    // what draws somebody in black against a black street.
    float slant=1.-clamp(dot(N,v),0.,1.);
    rgb+=mix(vec3(.034,.042,.060)*(.6+.4*N.y),room.rgb*.40,room.a)*slant*slant*slant*(.20+plain*1.2)*ao;
    // Steel finds a little light where nothing else does: seen from outside a drawn blade was
    // black on black in a dark street. Cold, steady and faint, most along the ground edge and
    // where the flat turns away. Not in the own hands, where the blade is near and lit well.
    rgb+=vec3(.040,.048,.058)*blade*(.45+.55*slant)*smoothstep(1.1,1.9,far)*(1.-torn.z);
    // Everything has the same bluish black in it. Under the yellow lamps of the street it stays
    // cold steel where leather and brass would light up.
    float grey=dot(rgb,vec3(.30,.55,.15));
    return mix(rgb,vec3(grey),.28)*vec3(.80,.97,1.16);
}
