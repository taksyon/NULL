// Walls put together from pieces: bricks in mortar, tiles in grout, corrugated sheet. The end of
// surfaces.glsl.

// --- bricks ---------------------------------------------------------------
// One photograph of a wall is recognised by the third time it repeats. So the packed picture is
// no wall but a box of seventy bricks, in five columns and fourteen rows, each with half of its
// joint around it (tools/pack_surfaces.py). The wall is laid from them one by one. The last
// channel is height, so the eye and the light can follow the joints into the wall.
const vec2 BRICK=vec2(.2160,.0771);
// Which brick lies at `q`, and the place of `q` in the picture. `turn` is -1 for a brick that
// is laid the other way round, and how much shorter than in the picture it is.
vec3 laid(vec2 q,out vec2 id,out vec2 turn,out vec2 at){
    q.y+=.0024*sin(q.x*1.3)+.0013*sin(q.x*3.7+1.);          // nobody lays a row quite straight
    at=q/BRICK;
    id.y=floor(at.y);
    // Every sixth row shows the short ends. They hold the wall together.
    float ends=step(mod(id.y,6.),.5);
    at.x=at.x*(1.+ends)+.5*mod(id.y,2.)+.14*hash(vec2(id.y,3.7));
    id.x=floor(at.x);
    at-=id;
    float h=hash(id+vec2(.7,5.3)),k=floor(h*69.99);
    turn=vec2(fract(h*313.)<.5?1.:-1.,1.+ends);
    vec2 in_=vec2(turn.x>0.?at.x:1.-at.x,1.-at.y);
    return vec3((mod(k,5.)+in_.x)/5.,(floor((k+.5)/5.)+in_.y)/14.,float(BRICKS));
}
// Without the photographs a brick is a block with rounded corners.
float block(vec2 at,vec2 turn){
    vec2 e=min(at,1.-at)*BRICK/vec2(turn.y,1.);
    return smoothstep(.0035,.0085,.010-length(max(vec2(0.),.010-e)));
}
float brickHigh(vec2 q,float lod){
    vec2 id,turn,at;
    vec3 st=laid(q,id,turn,at);
    return coats[BRICKS].x>0.?texture2DArrayLod(skins,st,lod).a:block(at,turn);
}
// The lamp that matters most here, or -1. Joints lie in its shadow, and brushed steel stretches its
// image. What moves has no lightmap. For that a lamp is there if it hangs in the same room.
int nearest(vec3 N){
    float best=0.;
    int lamp=-1;
    for(int k=0;k<LAMPS;k++){
        if(lampAt[k].w<=0.)break;
        vec3 to=lampAt[k].xyz-p;
        float far=dot(to,to);
        if(far>=lampAt[k].w*lampAt[k].w)continue;
        float open_=baked?seen[k]:float(all(greaterThan(p,lampLow[k]))&&all(lessThan(p,lampHigh[k])));
        float power_=open_*dot(lampColor[k].rgb,vec3(1.))*max(dot(to,N),0.)/(far*sqrt(far)+.1);
        if(power_>best){best=power_;lamp=k;}
    }
    return lamp;
}
// How a surface would have to lean to mirror the lamps into the eye: the mean of all of them, the
// strong ones first. If it were the strongest alone, there would be a hard line across every
// pot where that is another one.
vec3 mirrored(vec3 N,vec3 v){
    vec3 sum=vec3(0.);
    for(int k=0;k<LAMPS;k++){
        if(lampAt[k].w<=0.)break;
        vec3 to=lampAt[k].xyz-p;
        float far=dot(to,to),d=sqrt(far);
        if(d>=lampAt[k].w)continue;
        float open_=baked?seen[k]:float(all(greaterThan(p,lampLow[k]))&&all(lessThan(p,lampHigh[k])));
        float power_=open_*dot(lampColor[k].rgb,vec3(1.))*max(dot(to,N),0.)/(far*d+.1);
        sum+=power_*power_*normalize(v+to/d);
    }
    return dot(sum,sum)>1e-12?normalize(sum):N;
}
// `l` is the direction of the eye: along the wall, up, and out of it.
void brickWall(vec2 q,vec3 l,vec3 T,vec3 B,vec3 N,float up,float dist,float tired,bool relief,Soil s,inout Mat o){
    float depth=.0100*smoothstep(13.,7.,dist),high=1.;
    if(relief&&depth>.0004){
        // The same as `sink` in hall.frag, brick by brick.
        float lod=max(0.,log2(2048./1.08*pixel)-.5);
        vec2 down=-l.xy/max(l.z,.16)*depth;
        float steps=clamp(length(down)/.0045,4.,13.),at=1.,last=0.;
        for(int i=0;i<13;i++){
            high=brickHigh(q,lod);
            if(high>=at)break;
            last=at-high;
            at-=1./steps;
            q+=down/steps;
        }
        float over_=max(high-at,0.),back=at<1.?over_/max(over_+last,1e-4):0.;
        q-=down/steps*back;
        high=at+back/steps;
        int lamp=high<.96?nearest(N):-1;
        if(lamp>=0){
            vec3 to=normalize(lampAt[lamp].xyz-p);
            vec2 stride=vec2(dot(to,T),dot(to,B))/max(dot(to,N),.12)*depth*(1.-high)/6.;
            float dark=0.;
            for(int i=1;i<6;i++){
                float k=float(i)/6.;
                dark=max(dark,(brickHigh(q+stride*float(i),lod)-mix(high,1.,k))*(1.-.5*k));
            }
            seen[lamp]*=1.-smoothstep(.02,.30,dark)*smoothstep(12.,6.,dist);
        }
        // Little of the light in the room finds its way down there either.
        corner*=mix(1.,.50+.50*high,smoothstep(13.,7.,dist));
    }
    vec2 id,turn,at;
    vec3 st=laid(q,id,turn,at);
    vec4 c=vec4(vec3(.5),block(at,turn));
    vec2 slope=vec2(0.);
    vec3 tone=vec3(1.);
    if(coats[BRICKS].x>0.){
        vec2 dx=vec2(qx.x*turn.x*turn.y,-qx.y)/(BRICK*vec2(5.,14.)),dy=vec2(qy.x*turn.x*turn.y,-qy.y)/(BRICK*vec2(5.,14.));
        c=texture2DArrayGrad(skins,st,dx,dy);
        slope=(texture2DArrayGrad(bumps,st,dx,dy).rg*2.-1.)*vec2(turn.x,1.);
        vec3 y=c.rgb*2.-1.;
        tone=max(vec3(.04),1.+y/(1.03-abs(y))*coats[BRICKS].y);
    }
    // Far away a pixel holds a brick and its joint. Then this is the share of the brick.
    float face=mix(smoothstep(.30,.60,c.a),clamp(c.a*1.25-.12,0.,1.),smoothstep(.003,.012,pixel));
    float apart=1.-smoothstep(.022,.060,pixel);
    float h=hash(id*1.3+2.1),k=hash(id.yx+9.4),light_=dot(o.base,GRAY);
    // No two bricks came out of the kiln alike. Some lay too close to the fire.
    vec3 own=mix(vec3(1.07,.97,.90),vec3(.94,1.01,1.08),k)*(.78+.38*h);
    own=mix(own,vec3(.52,.54,.61),step(.94,k)*(.5+.5*h));
    own=mix(own,vec3(1.42,1.30,1.12),step(.95,h)*step(k,.8));
    vec3 clay=o.base*mix(vec3(dot(tone,GRAY)),tone,.75)*mix(vec3(.96),own,apart);
    // Frost has split the face off some of them. The clay behind it was never burnt hard.
    float burst=step(.93,fract(h*57.3))*step(.52,s.wide.r+.2*(k-.5))*smoothstep(.40,.47,s.m.g*.45+.35*s.m.b+.2*s.m.a)*apart*tired;
    clay=mix(clay,o.base*vec3(1.16,1.,.86)*(.78+.30*s.m.r),.8*burst);
    slope=mix(slope,(s.m.ar-.5)*.7,.7*burst);
    o.lift-=.0050*burst*face;
    // Mortar is as dirty as the air it stands in: black where soot and water sit in it, pale
    // where somebody renewed it.
    float soot=clamp(.38+1.1*(s.wide.b*.55+s.m.a*.45-.45)+.40*exp(-max(up,0.)/.5),0.,1.);
    float again=smoothstep(.60,.63,s.wide.g*.72+.28*s.m.b);
    vec3 lime=mix(vec3(1.32,1.25,1.12),vec3(.48,.45,.41),soot)*mix(1.,1.45,again)*light_;
    lime*=.62+.38*dot(tone,GRAY);
    o.base=mix(lime,clay,face);
    // Salt that the damp carries out dries as a white bloom.
    float bloom=smoothstep(.56,.86,s.wide.a*.45+s.m.a*.35+.34*exp(-max(up,0.)/.8))*smoothstep(.25,.75,s.m.r);
    o.base=mix(o.base,vec3(1.9,1.86,1.76)*light_+.012,.42*bloom);
    o.rough=clamp(o.rough*(.90+.20*s.m.a),0.,1.);
    o.slope=slope*(1.-.5*again*(1.-face))+(vec2(h,k)-.5)*.055*face*apart;
    // Sand in the clay, right in front of the eye.
    closer(SCREED,q,1.3,o);
}

// --- tiles ----------------------------------------------------------------
// Glazed tiles on a wall. `make` says which, see TILES in fittings.rs:
//     0 ten centimetres square   1 a metro station   2 long and narrow
//     3 fifteen centimetres      4 large plates      5 mosaic
void wallTiles(float make,vec2 w,float up,float number,float tired,bool big,Soil s,inout Mat o){
    // Their size, how far every row is moved against the one below, half the width of a joint,
    // and how carelessly they were laid.
    vec2 S=vec2(.0985);
    float moved=0.,wide=.0014,tilt=.045;
    bool metro=make==1.;
    if(metro){S=vec2(.2015,.1015);moved=.5;wide=.0016;tilt=.034;}
    else if(make==2.){S=vec2(.3020,.0765);moved=1./3.;tilt=.030;}
    else if(make==3.){S=vec2(.1525);}
    else if(make==4.){S=vec2(.6015,.3015);wide=.0010;tilt=.012;}
    else if(make==5.){S=vec2(.0502);wide=.0018;tilt=.070;}
    // The first row stands on the floor.
    vec2 r=vec2(w.x,up)/S;
    float row=floor(r.y);
    r.x+=moved*row;
    vec2 cell=vec2(floor(r.x),row),at=(r-cell)*S,e=min(at,S-at),mid=vec2(w.x,up)+S*.5-at;
    float h=hash(cell+vec2(number*3.1,1.7)),k=hash(cell.yx*1.7+vec2(5.2,number));
    Cut c=photo(PLAIN,at,vec2(1.,0.),vec2(h,k),.30);
    vec4 weak=big&&tired>.25?loose(mid,number,5.3):vec4(0.);
    // Every box had its own white, and what was bought for the repairs is cleaner than the rest.
    float renewed=step(.950,weak.b+.08*(h-.5));
    o.base*=(.95+.09*h)*mix(vec3(1.018,1.,.970),vec3(.985,1.,1.012),k)*clamp(.80+.20*dot(c.tone,GRAY),.75,1.12);
    o.base*=mix(vec3(1.),vec3(1.13,1.12,1.06),renewed);
    // Old stations have a dark foot and a dark band at the height of the shoulders.
    if(metro&&big&&(row<1.||abs(row-13.5)<1.))o.base*=vec3(.27,.38,.36);
    // Steam, soap and frying fat: a film that is wiped off at the height of an arm.
    float film=smoothstep(.30,.95,s.wide.a*.50+s.m.a*.25+s.dirt.r*.25)*tired*mix(1.,.45,smoothstep(.8,1.2,up)*smoothstep(1.9,1.5,up))*(1.-.7*renewed);
    o.base*=mix(vec3(1.),vec3(.84,.77,.64),.70*film);
    o.rough=.13+.08*k+.36*film+.05*c.gloss;
    // None sits quite level, each is a little rounder than a plane, and the glaze runs down at
    // the edge. So a lamp is mirrored once in every tile, and nowhere in one piece.
    float fine=1.-smoothstep(.10,.45,pixel/S.y);
    o.slope=c.slope*.08+((vec2(h,k)-.5)*tilt+(at/S-.5)*.030)*fine;
    if(metro){
        // Its four sides are cut at an angle.
        vec2 side=e.x<e.y?vec2(sign(at.x-S.x*.5),0.):vec2(0.,sign(at.y-S.y*.5));
        o.slope+=side*.30*(1.-smoothstep(.0085,.0100+pixel,min(e.x,e.y)))*(1.-smoothstep(.004,.012,pixel));
    }else o.slope+=bevel(at,e,S,.0034)*.55;
    // Hair-fine cracks in the glaze, brown from what got into them.
    float net=close_>0.&&k>.45?smoothstep(.45,.95,stains(2.,at+vec2(h,k)*7.,vec2(.8,.6),.21).g)*close_:0.;
    o.base*=1.-.30*net;
    float gone=step(.968,weak.a+.07*(k-.5))*step(row,40.)*step(make,3.5)*step(.5,row);
    // A blow, or the wall has settled: a crack from edge to edge, and at times one half is gone.
    // Below the glaze the clay is pale.
    float crack=0.;
    if(gone<.5&&fract(h*91.7)<.010+.16*step(.88,weak.a)){
        float a=k*6.283,far=dot(at-S*.5,vec2(cos(a),sin(a)))-(fract(k*13.)-.5)*.5*S.y+.016*(s.m.r-.5)+.005*(s.m.g-.5);
        crack=seam(abs(far),.0005,pixel);
        if(fract(h*331.)<.4){
            gone=rise(far,pixel);
            o.base=mix(o.base,vec3(.46,.38,.29),smoothstep(-.0030,-.0012,far)*(1.-fuzzy));
            crack=0.;
        }
    }
    if(gone>0.){
        // Mortar with the ridges of the trowel. At the upper rim it lies in the shadow of the next
        // tile, if that one is still there.
        float bed=dot(photo(SCREED,w,vec2(1.,0.),vec2(.3,.8),.35).tone,GRAY),lean=2.*hash(vec2(number,2.2));
        float ridge=sin(dot(w,vec2(cos(lean),sin(lean)))*760.+5.*s.m.r)*smoothstep(.0045,.0018,pixel);
        vec3 lime=mix(vec3(.42,.395,.350),vec3(.235,.213,.180),clamp(s.m.r*.7+.5*tired-.2,0.,1.))*(.45+.55*dot(col.rgb,GRAY)*2.);
        o.base=mix(o.base,lime*bed*(1.+.13*ridge),gone);
        o.rough=mix(o.rough,.94,gone);
        o.slope=mix(o.slope,vec2(cos(lean),sin(lean))*.35*ridge,gone);
        o.lift-=.0055*gone;
        float ka=hash((cell+vec2(0.,1.)).yx*1.7+vec2(5.2,number));
        float still=1.-step(.968,loose(mid+vec2(0.,S.y),number,5.3).a+.07*(ka-.5));
        o.gap=max(o.gap,.75*gone*still*exp(-(S.y-at.y)/.0045)*(1.-fuzzy));
    }
    // Where the house has settled, a crack climbs from tile to tile. It is straight in each of
    // them and turns at the joints.
    float where_=floor(w.x/5.3),luck=hash(vec2(where_,number+2.7));
    if(big&&fuzzy<1.&&luck<.62*tired){
        float x=w.x-(where_+.25+.5*fract(luck*17.))*5.3;
        if(abs(x)<.8){
            vec2 rows=vec2(row,row+1.);
            vec2 path=.40*sin(rows*S.y*1.7+luck*40.)+.30*S.x*(vec2(hash(vec2(row,luck*91.)),hash(vec2(row+1.,luck*91.)))-.5);
            float leans=(path.y-path.x)/S.y,far=abs(x-mix(path.x,path.y,at.y/S.y))/sqrt(1.+leans*leans);
            crack=max(crack,seam(far,.0006,pixel)*(1.-fuzzy)*(1.-gone)*step(up,.9+2.6*fract(luck*53.)));
        }
    }
    // The grout was white on the day it was wiped off. Then came soap, fat and mould: worst
    // near the floor, and not the same on two walls.
    float joint=seams(e,wide)*(1.-gone),low=exp(-max(up,0.)/.35),own=hash(vec2(number,8.3));
    float mould=clamp((.10+.55*own+1.0*smoothstep(.40,.90,s.wide.b*.55+s.m.r*.45))*tired-.22+.50*low,0.,1.)*(1.-.6*renewed);
    vec3 grout=mix(vec3(.50,.485,.450),vec3(.135,.122,.100),mould)*(.50+dot(col.rgb,GRAY));
    o.base=mix(o.base,grout,joint*.94);
    o.rough=mix(o.rough,.92,joint);
    // It creeps out onto the tiles.
    float creep=exp(-min(e.x,e.y)/.006)*(1.-fuzzy)*mould*(.25+.75*s.m.a)*(1.-joint)*(1.-gone);
    o.base*=1.-.32*creep*(.35+.65*low);
    o.rough+=.20*creep;
    o.gap=max(o.gap,max(.20*joint,.70*crack));
}

// --- corrugated sheet -----------------------------------------------------
// Rolled steel, painted once. Every sheet covers the last wave of its neighbour and the upper
// end of the one below, and screws hold it every ninety centimetres. The rust begins there.
const float WAVE=.076;
float wave(float x){return .5+.5*cos(x*6.28319/WAVE);}
// `l` as for bricks.
void ribbedSheet(vec2 q,vec3 l,vec3 T,vec3 N,float number,float dist,float gloss,float tired,bool wet,bool big,bool relief,Soil s,inout Mat o){
    const float D=.018;
    float fine=1.-smoothstep(.20,.55,px.x/WAVE),deep_=D*smoothstep(16.,9.,dist);
    if(relief&&deep_>.0006){
        vec2 down=-l.xy/max(l.z,.16)*deep_;
        float steps=clamp(abs(down.x)/.0060,4.,12.),at=1.,last=0.,high=1.;
        for(int i=0;i<12;i++){
            high=wave(q.x);
            if(high>=at)break;
            last=at-high;
            at-=1./steps;
            q+=down/steps;
        }
        float over_=max(high-at,0.),back=at<1.?over_/max(over_+last,1e-4):0.;
        q-=down/steps*back;
        at+=back/steps;
        int lamp=nearest(N);
        if(lamp>=0){
            // One wave keeps the light of the lamp from the next.
            vec3 to=normalize(lampAt[lamp].xyz-p);
            float stride=dot(to,T)/max(dot(to,N),.10)*deep_*(1.-at)/5.,dark=0.;
            for(int i=1;i<5;i++)dark=max(dark,wave(q.x+stride*float(i))-mix(at,1.,float(i)*.2));
            seen[lamp]*=1.-smoothstep(.0,.35,dark)*smoothstep(14.,8.,dist);
        }
    }
    float n=floor(q.x/WAVE+.5),sheet=floor(n*.1),h=hash(vec2(sheet,number+2.1)),row=0.,v=1.;
    if(big){
        const float L=2.35;
        float up=q.y/L+h;
        row=floor(up);
        v=(up-row)*L;
        h=hash(vec2(sheet+row*17.,number+5.3));
    }
    float k=fract(h*53.7);
    metalSheet(q+vec2(h,k)*3.,max(gloss,.80),tired,wet,false,false,trace,s,o);
    // Some were replaced, and nobody painted those.
    float bare=step(.88,k);
    o.base=mix(o.base,vec3(dot(o.base,GRAY))*vec3(1.02,1.03,1.)+.05,.75*bare)*(.86+.26*h);
    float high=wave(q.x);
    // Dirt settles where the rain runs, and the backs of the waves fade in the light.
    o.base*=mix(1.,.72+.46*high,fine);
    o.slope=o.slope*.6+vec2(D*3.14159/WAVE*sin(q.x*6.28319/WAVE)*fine,0.);
    o.slope+=(smeared(0.,q,vec2(.8,.6),1.7,.15).ra-.5)*.10;
    // The free edge of a sheet, and the shadow below it.
    float side=q.x-(sheet*10.+.22)*WAVE,edge=seam(abs(side),.0011,px.x);
    float end_=big?seam(abs(v-.0015),.0016,px.y):0.,under=big?smoothstep(.030,.0,2.35-v)*(1.-fuzzy):0.;
    o.base*=1.-.45*under;
    o.gap=max(o.gap,.85*max(edge,end_));
    // Screws through every third wave, with a washer of rubber that has long gone hard.
    float P=.90,at_=q.y+.31+.05*h,line_=floor(at_/P+.5);
    vec2 to=vec2(q.x-n*WAVE,at_-line_*P);
    float third=step(abs(mod(n+line_,3.)-1.),.1),r=length(to);
    float head=smoothstep(pixel,-pixel,r-.0052),ring=smoothstep(pixel,-pixel,r-.0100);
    o.base=mix(o.base,mix(vec3(.045),vec3(.34,.30,.26),head),third*ring);
    o.gap=max(o.gap,third*.6*seam(abs(r-.0062),.0009,pixel));
    // What the rain washes down from them.
    float long_=.05+.40*fract(hash(vec2(n,line_+number))*7.);
    float run=third*smoothstep(.011,.003,abs(to.x)+.004*(s.m.g-.5))*step(to.y,0.)*smoothstep(-long_,0.,to.y)*(.4+.8*s.dirt.r);
    float rust=clamp(run+smoothstep(.09,.0,v)*s.m.r*.9+.6*smoothstep(.012,.0,abs(side))*s.m.b,0.,1.)*tired*(1.-.6*fuzzy);
    o.base=mix(o.base,mix(RUST,vec3(.13,.062,.032),s.m.a),.62*rust);
    o.rough=mix(o.rough,.92,.8*rust);
}
