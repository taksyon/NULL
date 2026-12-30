// Broken glass, drawn by splinters.rs. See shards.vert for BIT, LEAF and PATCH.
//
// A pane is nearly invisible, but its pieces are not: every edge is a small mirror, and
// light that gets in is thrown back and forth until it comes out somewhere else. So a piece
// has two sets of mirrors here: its outside, which is weak, and a strong one inside that
// looks in a direction of its own. When a lamp meets that one the piece lights up, and with
// the next turn it is dark again. Nothing in here glows by itself.
uniform vec3 eye;
uniform vec3 tint;          // the light that gets through one centimetre of this glass
uniform vec3 mood;          // 1 for eyes that cannot take flashes, 1 if blood may be seen, a pixel at 1 m
varying vec3 ray;
#define CLEAN
#define GLOSSY
// SHARED_LIGHT
// SHARED_ECHO
float hash(float n){return fract(sin(n*12.9898)*43758.5453);}
// Out, in whatever way the quality asks for. `cover` is how much of the background goes.
void show(vec3 rgb,float cover,vec3 v,float dist){
    cover=clamp(cover,0.,1.);
    // The haze between here and there covers it like everything else.
    rgb=mix(rgb,nightAir(-v)*(1.-room.a)*cover,hazeAt(dist)*(1.-.8*room.a));
    gl_FragColor=quality.x>0.?vec4(max(rgb,vec3(0.)),cover):vec4(outputLight(rgb/max(cover,.002))*cover,cover);
}
// A mirror image of a lamp, as large as roughness makes it.
float lobe(vec3 N,vec3 v,vec3 L,float size){
    float nl=dot(N,L);
    if(nl<=0.)return 0.;
    float nh=max(dot(N,normalize(L+v)),0.);
    float d=nh*nh*(size-1.)+1.;
    return size/(3.14159*d*d)*.25/max(dot(N,v),.3)*min(1.,nl*4.);
}
// How rough the mirrors are: a face of glass is as good as smooth.
float polish=.0022;
// Every light there is, on a facet along N with a hollow behind it along `deep`. `frost`
// scatters light to all sides, `glow` is how well the hollow throws it back, and `front`
// how well the facet itself does.
vec3 lights(vec3 world,vec3 N,vec3 deep,vec3 v,vec3 frost,vec3 glow,float front){
    // Softer mirrors are larger, weaker and calmer.
    float size=mood.x>.5?max(.045,polish):polish;
    vec3 sum=vec3(0.);
    for(int i=0;i<LAMPS;i++){
        float reach=lampAt[i].w;
        if(reach<=0.)break;
        if(any(lessThan(world,lampLow[i]))||any(greaterThan(world,lampHigh[i])))continue;
        vec3 delta=lampAt[i].xyz-world;
        float d2=dot(delta,delta);
        float fade=clamp(1.-d2*d2/(reach*reach*reach*reach),0.,1.);
        float strength=fade*fade/(1.+.32*d2);
        vec3 L=delta*inversesqrt(max(.0001,d2));
        if(lampColor[i].w>.5)strength*=smoothstep(.10,.52,L.y);
        if(strength<.002)continue;
#ifdef PATCH
        // Whoever stands on the litter shades it. In the air nobody would notice.
        if(lampBusy[i]>0.&&strength>.003)strength*=pastCrowd(world,lampAt[i].xyz,lampColor[i].w);
#endif
        // Light from behind comes through.
        float nl=dot(N,L);
        sum+=lampColor[i].rgb*strength*(frost*(max(nl,0.)+.55*max(-nl,0.))/3.14159
            +glow*lobe(deep,v,L,size)+front*lobe(N,v,L,size));
    }
    sum+=torchLight(world,deep,v,frost,glow,mood.x>.5?.5:.24);
    if(glareAt.w>0.){
        vec3 to=glareAt.xyz-world;
        float along=clamp(-dot(to,glareLine)/max(dot(glareLine,glareLine),1e-4),0.,1.);
        to+=glareLine*along;
        float d2=dot(to,to);
        float fade=max(0.,1.-d2/(glareAt.w*glareAt.w));
        vec3 in_=smoothstep(vec3(-.5),vec3(.3),min(world-glareLow,glareHigh-world));
        fade*=fade*in_.x*in_.y*in_.z/(1.+.32*d2);
        vec3 L=to*inversesqrt(max(d2,.01));
        if(fade>1e-4)sum+=glareColor*fade*(frost*(.3+abs(dot(N,L)))/3.14159+glow*lobe(deep,v,L,.02));
    }
    // What comes from everywhere: walls indoors, clouds and lightning outdoors.
    float open=1.-room.a;
    vec3 sky=mix(vec3(.026,.032,.052),vec3(.092,.118,.172),N.y*.5+.5)+stormLight()*(.22+.8*max(dot(N,stormSide()),0.));
    sum+=frost*mix(sky,room.rgb*(1.+.25*N.y),room.a);
    if(open>.01)sum+=open*(vec3(.46,.55,.74)*glow*lobe(deep,v,normalize(vec3(.45,.92,.38)),.02)+stormLight()*glow*.35*max(dot(deep,stormSide()),0.));
    return sum;
}
// What there is to see in some direction, as far as it was in the last picture.
vec3 beyond(vec3 world,vec3 d,float blur){
    vec3 other=mix(nightAir(d)*1.3,room.rgb*(.75+.45*d.y),room.a);
    if(echoEye.w<=0.)return other;
    vec3 at=echoSpace(world+d*1.4);
    vec2 rim_=smoothstep(vec2(0.),vec2(.05),.5-abs(at.xy-.5));
    return mix(other,texture2D(echo,at.xy,blur).rgb,step(.1,at.z)*rim_.x*rim_.y);
}
float mirror(vec3 N,vec3 v){float f=1.-clamp(dot(N,v),0.,1.);return .04+.96*f*f*f*f*f;}
const vec3 BLOOD=vec3(.16,.006,.006);

#ifdef BIT
varying vec4 kind;          // luck, sort, red, how much of it is there
varying float facet;
void main(){
    vec3 world=eye+ray;
    float dist=length(ray);
    vec3 v=-ray/dist;
    vec3 N=normalize(cross(dFdx(ray),dFdy(ray))+v*1e-9);
    if(dot(N,v)<0.)N=-N;
    float k=kind.x*57.3+facet*7.1;
    vec3 deep=normalize(N*.6+vec3(hash(k),hash(k+1.3),hash(k+2.9))*2.-1.);
    // It has to be a side that can be seen.
    deep=normalize(deep+v*max(0.,.25-dot(deep,v)));
    // The ends are the smooth outside of the pane, all other sides are broken.
    float broken=facet<4.5?1.:.35;
    vec3 body=mix(tint,vec3(1.),.35);
    vec3 frost=body*(.10+.20*broken*hash(k+5.));
    vec3 rgb=lights(world,N,deep,v,frost,body*(.16+.40*broken),.04);
    float F=mirror(N,v);
    rgb+=beyond(world,reflect(-v,N),2.)*F;
    // Whatever is behind it is bent out of place.
    float solid=echoEye.w>0.?.80:.34;
    rgb+=beyond(world,normalize(-v-deep*.42),1.5)*body*body*solid*(1.-F);
    float cover=solid+(1.-solid)*F;
    if(kind.z*mood.y>.5){
        rgb=mix(rgb,rgb*vec3(.55,.05,.04)+BLOOD*(room.rgb+.05),.8);
        cover=mix(cover,1.,.5);
    }
    show(rgb*kind.w,cover*kind.w,v,dist);
}
#endif

#if defined(LEAF)||defined(PATCH)
// LEAF: crumbs side by side, one tile of them (splinters.rs): the way to the middle of the
// crumb in rg, how far it is to its border in b, and a number of its own in a. PATCH gets the
// same, or loose splinters of plain glass.
uniform sampler2D grain;
const float TILE=.5;                                // metres
const mat2 ASLANT=mat2(.9211,.3894,-.3894,.9211);   // so that no row of them is upright
// xy: from here to the middle of the crumb, in metres. zw as above.
vec4 crumb(vec2 q,float scale){
    vec4 c=texture2D(grain,ASLANT*q/(TILE*scale));
    return vec4(((c.rg-.5)*TILE*.0625*scale)*ASLANT,c.ba);
}
#endif
#ifdef LEAF
// The same where the card cannot find out by itself how small it is in the picture.
vec4 crumbAt(vec2 q,float scale,float lod){
    vec4 c=texture2DLod(grain,ASLANT*q/(TILE*scale),lod);
    return vec4(((c.rg-.5)*TILE*.0625*scale)*ASLANT,c.ba);
}
// The same as sharp as anybody wants it. A tile has 512 points to a side, and from close up
// every border would be a flight of steps. But each point knows the middle of its crumb, and
// a border runs halfway between two middles. So a few points around here are enough.
vec3 rim;           // the way over the nearest border, and how many metres it is to there
vec3 other;         // from here to the middle of the crumb beyond it, and the number of that
vec4 crumbNear(vec2 q,float scale){
    vec2 s=ASLANT*q*(512./(TILE*scale));
    float unit=TILE*scale/512.;
    vec3 all[5],one=vec3(99.);
    for(int i=0;i<5;i++){
        vec2 to=i==0?vec2(0.):vec2(i<3?2.5:-2.5,i==1||i==3?2.5:-2.5);
        vec2 at=floor(s+to)+.5;
        vec4 c=texture2DLod(grain,at/512.,0.);
        all[i]=vec3(at+(c.rg-.5)*32.-s,c.a);
        if(dot(all[i].xy,all[i].xy)<dot(one.xy,one.xy))one=all[i];
    }
    float z=texture2DLod(grain,s/512.,0.).b,first=length(one.xy);
    rim=vec3(0.,0.,99.);
    other=vec3(99.);
    for(int i=0;i<5;i++){
        vec2 d=all[i].xy-one.xy;
        float apart=length(d);
        // The same one again?
        if(apart<1.2)continue;
        z=min(z,(length(all[i].xy)-first)*.0984);
        float far=dot(all[i].xy+one.xy,d)*.5/apart;
        if(far<rim.z){rim=vec3(d/apart,far);other=all[i];}
    }
    if(rim.z>90.)rim.z=z*5.5;
    rim=vec3(rim.xy*ASLANT,rim.z*unit);
    other.xy=other.xy*ASLANT*unit;
    return vec4(one.xy*ASLANT*unit,z,one.z);
}
#endif

#ifdef LEAF
uniform vec4 blow;          // where on the pane it was hit, seconds since then, side it came out on
uniform vec3 whole;         // half the size of the pane, and the glass between frame and wall
uniform vec4 free;          // 9 where nothing holds it: right, left, above, below
varying vec3 out_,right_;
varying vec2 sheet;
varying vec3 cut,cutA,cutB;
varying vec4 kind;          // luck, kind, red, how much of it is to be seen
varying float loose;        // how far the crumbs of a clump have come apart, 0..1
uniform float thick;
uniform vec3 mesh;          // where the middle of the pane lies in the pattern of its wire, 1 for diamonds
// Kinds of pieces.
bool is(float k){return abs(kind.y-k)<.5;}
#define TOUGH 0.
#define PLAIN 1.
#define WIRED 2.
#define FRINGE 3.
float noise1(float x){float i=floor(x),f=x-i;f*=f*(3.-2.*f);return mix(hash(i),hash(i+1.),f);}
// Lettering and stickers break with the glass that they are on. As in glass.frag: where the
// words are on the pane, where in the picture of neon.rs, and their colour and ink.
uniform sampler2D signs;
uniform vec4 wordAt[2],wordArea[2],wordInk[2];
vec4 written(vec2 q){
    vec4 sum=vec4(0.);
    for(int i=0;i<2;i++){
        if(wordAt[i].z<=0.)continue;
        vec2 d=(q-wordAt[i].xy)/wordAt[i].zw;
        vec2 uv=mix(wordArea[i].xw,wordArea[i].zy,clamp(d*.5+.5,0.,1.));
        float texel=length(vec2(dFdx(uv.x),dFdy(uv.x)))*2048.,soft=clamp(texel*.035,.02,.5);
        vec4 s=texture2D(signs,uv);
        if(max(abs(d.x),abs(d.y))>1.)continue;
        float ink=wordInk[i].a;
        vec4 one=vec4(wordInk[i].rgb,mix(smoothstep(.5-soft,.5+soft,s.r),s.a,smoothstep(1.5,3.,texel)));
        // From behind, a sticker is only paper. The ink is on the glass.
        if(ink>1.5)one=vec4(ink>3.5?vec3(.30,.29,.26):mix(one.rgb,ink<2.5?vec3(.62):vec3(.02),one.a),1.);
        sum=mix(sum,vec4(one.rgb,1.),one.a);
    }
    return sum;
}
// How far from the frame a crumb at c may still cling to it. It ends in tongues.
float clings(vec2 c,float luck_){
    vec2 far=min(whole.xy-c+free.xz,whole.xy+c+free.yw);
    if(min(far.x,far.y)>.17)return -1.;
    float along=far.x<far.y?c.y+9.*step(0.,c.x):c.x+31.+9.*step(0.,c.y);
    float low=c.y<0.&&far.y<far.x?1.5:1.;
    float tongue=noise1(along*7.+blow.x*13.)*noise1(along*23.);
    float deep=whole.z+low*(.006+.060*tongue)*(.55+.9*luck_);
    return deep-min(far.x,far.y);
}
// Does the crumb c at this place of the sheet belong to this piece? In a clump that comes
// loose there is a gap around every crumb, and here and there one is missing.
bool mine(vec2 at,vec4 c){
    float held=clings(at+c.xy,c.w);
    vec2 d=at-sheet+c.xy;
    float inside=min(cut.x-dot(d,cut.yz),min(cutA.x-dot(d,cutA.yz),cutB.x-dot(d,cutB.yz)));
    return (is(FRINGE)?held>0.:inside>0.&&held<=0.)&&c.z>=.40*loose&&c.w>=.55*loose;
}
// How far it is from a place on the sheet to the edge of torn mesh. Nothing tears along a
// ruler: what one side of the tear keeps, the other one lacks.
float left_(vec3 k,vec2 d,float rough){
    return k.x>8.?9.:k.x-dot(d,k.yz)+rough*(k.y+k.z*1.3>0.?1.:-1.);
}
float torn(vec2 at){
    float rough=(noise1(at.x*9.+blow.x*5.)+noise1(at.y*8.+blow.y*7.)+.8*noise1((at.x-at.y)*31.)-1.4)*.038;
    vec2 d=at-sheet;
    return min(left_(cut,d,rough),min(left_(cutA,d,rough),left_(cutB,d,rough)));
}
// Where a place of the stretched sheet is on the real one.
const float WEB=.75;
vec2 unweb(vec2 p){
    float far=max(length(p),1e-4);
    return blow.xy+p*(pow(far/WEB,1./.58)/far);
}
// Is the bit of wired glass with its middle at `at` still in the mesh of this piece? 1 or 0.
float stays(vec2 at,float luck_,float open){
    float border=torn(at),r=length(at-blow.xy);
    // Close to a torn edge and around the blow more of it has fallen out.
    float lost=.05+.62*smoothstep(.09,.0,border)+.6*exp(-r*r/.03);
    return border>0.&&(open<.5||luck_>=lost)?1.:0.;
}
void main(){
    vec3 world=eye+ray;
    float dist=length(ray);
    vec3 v=-ray/dist;
    vec3 N=normalize(out_),T=normalize(right_),B=cross(N,T);
    if(dot(N,v)<0.)N=-N;
    float nv=max(dot(N,v),.10);
    // This is the middle of the sheet. The line of sight enters it a little to one side
    // and leaves it on the other.
    vec2 slide=vec2(dot(v,T),dot(v,B))*(thick*.5/nv);
    float pixel=mood.z*dist/nv;
    float r=length(sheet-blow.xy);
    vec3 body=mix(tint,vec3(1.),.25);
    vec3 wall=T*cut.y+B*cut.z;
    vec3 deep=N,face=N;
    vec3 frost=vec3(0.),glow=vec3(0.);
    float solid=0.,blur=1.,front=.04;
    vec3 within=body;           // the colour of what is seen through it
    float ends=1.;              // its outline
    if(is(TOUGH)||is(FRINGE)){
        // It is cracked within two pictures, from the blow outwards.
        float speed=mood.x>.5?18.:75.;
        float crack=smoothstep(0.,mood.x>.5?1.2:.45,blow.z*speed-r);
        // Far away a crumb is smaller than a pixel. A few larger ones look the same there,
        // and they do not melt into a smooth sheet of paper.
        float scale=exp2(ceil(log2(max(1.,2.3*pixel/(.009*(1.+.7*loose))))));
        // What flies does not need the finest look at its picture. But right before the eyes
        // the picture is too coarse.
        float lod=log2(max(.01,mood.z*dist*512./(TILE*scale)));
        bool close_=lod<-.3;
        lod=max(lod,0.);
        vec4 c=close_?crumbNear(sheet+slide,scale):loose>0.?crumbAt(sheet+slide,scale,lod):crumb(sheet+slide,scale);
        bool there=mine(sheet+slide,c);
        float edge=0.;
        vec2 side_=cut.yz;
        // A crumb is as thick as it is wide. Where the line of sight misses the front of all
        // of them, it goes on through the sheet and meets the side of one behind. As long as
        // they stand shoulder to shoulder there is no such place.
        if(!there&&(loose>.12||is(FRINGE)&&blow.z>.3)){
            // Seen from the front there is hardly any side, so fewer steps will do.
            float steps=min(4.,floor(length(slide)*2./.0035+.6)),before=0.;
            for(int i=1;i<5;i++){
                if(float(i)>steps)break;
                float deep_=float(i)/steps;
                vec2 at=sheet+slide*(1.-2.*deep_);
                c=crumbAt(at,scale,lod);
                // The looser they are, the more of them have turned and show less of their
                // side. Or all of them would lie like brush strokes.
                if(mine(at,c)&&deep_<=1.-.8*loose*hash(c.w*91.)){
                    there=true;
                    side_=-c.xy/max(length(c.xy),1e-5);
                    if(close_){
                        // Somewhere since the last step it went in. Look for the place, or
                        // every step would be seen as one more copy of the same crumb.
                        for(int j=0;j<4;j++){
                            float half_=(before+deep_)*.5;
                            at=sheet+slide*(1.-2.*half_);
                            vec4 d=crumbNear(at,scale);
                            if(mine(at,d)){deep_=half_;c=d;side_=rim.xy;}else before=half_;
                        }
                    }
                    edge=.4+.6*deep_;
                    break;
                }
                before=deep_;
            }
        }
        if(!there)discard;
        float k=c.w*177.;
        vec2 lean=vec2(hash(k),hash(k+3.1))*2.-1.;
        float line=1.-smoothstep(.10,.42,c.z-.40*loose);
        // Right at the blow it is ground to powder.
        float powder=exp(-r*r/.0016);
        wall=T*side_.x+B*side_.y;
        face=normalize((edge>0.?wall+N*.3:N)+(T*lean.x+B*lean.y)*(.20+1.1*loose)*crack);
        deep=normalize(N+(T*lean.y-B*lean.x)*1.1+wall*edge*1.1);
        // The cracks ran outwards from the blow, and one can still see it in the white.
        float streak=1.;
        if(loose<.4)streak=.72+.56*noise1(atan(sheet.y-blow.y,sheet.x-blow.x)*11.+3.*noise1(r*3.))*smoothstep(2.6,.15,r);
        // So many small mirrors one behind the other are white, whatever the glass is.
        vec3 white=mix(body,vec3(dot(body,vec3(.3,.5,.2))),.55*crack);
        frost=white*(crack*(.05+.26*line+.16*hash(k+7.))*streak+.6*powder*crack+.10*edge);
        glow=white*crack*(.10+.22*line+.3*edge);
        // Alone each of them is clear again. Few are turned so that they shine.
        float luck_=hash(k+11.);
        frost*=mix(1.,(edge>0.?.55:1.)*(.25+1.7*luck_*luck_*luck_),loose);
        solid=crack*(.42+.42*line)+.4*powder;
        blur=mix(1.,3.,crack);
        front*=crack;
    }else if(is(PLAIN)){
        float inside=cut.x-dot(slide,cut.yz);
        float under=cut.x-dot(-slide,cut.yz);
        // The cracks race outwards, and an edge is only there where they have passed.
        float open=smoothstep(0.,.25,blow.z*(mood.x>.5?16.:42.)-r);
        // Its outline, the thickness included, with an edge as soft as one pixel.
        vec2 wall_=vec2(cut.x+abs(dot(slide,cut.yz)),min(cutA.x+abs(dot(slide,cutA.yz)),cutB.x+abs(dot(slide,cutB.yz))));
        float rest=min(wall_.x,wall_.y),soft=max(length(vec2(dFdx(rest),dFdy(rest))),1e-5);
        ends=clamp(rest/soft+.5,0.,1.);
        if(ends<=0.)discard;
        // The line of sight goes through the broken edge itself: from outside, where it is a
        // smooth and slightly curved mirror, or from inside through the glass. There it is
        // dark green, because the light has come a long way.
        float outer=inside<0.?open:0.,inner=under<0.?open:0.;
        float along=dot(sheet,vec2(-cut.z,cut.y)),own=kind.x*31.+cut.y*5.+cut.z*3.;
        // Where it meets the face there is a line as sharp as a knife, brighter here and
        // darker there, and gone where the crack ran smoothly.
        float knife=1.-smoothstep(0.,max(.0009,pixel*1.1),min(abs(inside),abs(under)));
        knife*=open*(.22+.78*smoothstep(.25,.75,noise1(along*11.+own)))*min(1.,.0032/pixel);
        // Here and there a shell has come off. Two or three to a blade, and no two alike.
        float place_=along*24.+own*7.,nth_=floor(place_),luck_=hash(nth_*1.7+own);
        float shell=1.-smoothstep(.0,.028+.09*hash(nth_+own),abs(place_-nth_-.2-.6*hash(nth_*3.1+own)));
        shell*=step(.80,luck_)*open*(1.-smoothstep(.001,.0045,min(abs(inside),abs(under))))*min(1.,.004/pixel);
        float near=max(max(outer,inner)*.55,knife);
        deep=normalize(N*(.55+.9*shell)+wall*(outer>0.?.9:-.7)+cross(wall,N)*(noise1(along*31.+own)-.5)*.6);
        // Old glass is never quite flat, and never quite clean.
        vec2 wave=vec2(noise1(sheet.x*5.+kind.x*9.),noise1(sheet.y*4.+3.))-.5;
        face=normalize(N+(T*wave.x+B*wave.y)*.035);
        float dirt=.010+.018*noise1(sheet.x*31.+sheet.y*17.)*noise1(sheet.y*43.-sheet.x*11.);
        // Low quality has nothing to mirror in it. Dirt has to show there that this is a
        // sheet and not just a few bright lines.
        float poor=echoEye.w>0.?1.:3.;
        dirt*=poor;
        float crushed=exp(-r*r/.0009)*open;
        frost=body*(dirt+.10*outer+.02*inner+.26*knife+.55*shell+.5*crushed);
        glow=body*(.55*outer+.30*inner+.45*knife+.5*shell+.2*crushed);
        solid=.05*poor+.45*outer+.68*inner+.35*knife+.4*crushed;
        within=mix(body,tint*tint*tint,inner);
        blur=mix(0.,2.,near);
        // So large a mirror shows a tube as a tube (lighting.glsl), like a pane that is whole.
        front=0.;
    }else{
        // Wired glass: a web of cracks in it, and where a bit is missing there is only mesh.
        float open=smoothstep(0.,.3,blow.z*(mood.x>.5?14.:36.)-r);
        // Close to the blow the bits are small, and all of them are longer the way the cracks
        // ran. So they are looked up on a sheet that is stretched in the middle.
        const float BITS=4.6;
        vec2 at=sheet+slide,way=at-blow.xy;
        float gap=max(length(way),.004);
        vec2 ahead=way/gap;
        float wide=WEB*pow(gap,-.42),far_=.58*wide;     // how much, across and along
        vec4 c;
        if(pixel<.0055){
            c=crumbNear(way*wide,BITS);
            // Back to the real sheet: the way over the border and how far that is.
            vec2 over=ahead*(dot(rim.xy,ahead)*far_)+vec2(-ahead.y,ahead.x)*(dot(rim.xy,vec2(-ahead.y,ahead.x))*wide);
            float steep=max(length(over),1e-4);
            rim=vec3(over/steep,rim.z/steep);
        }else{
            c=crumb(way*wide,BITS);
            rim=vec3(0.,0.,c.z*.025/wide);
            other=vec3(c.xy,c.w);
        }
        vec2 mid_=unweb(way*wide+c.xy),next_=unweb(way*wide+other.xy);
        // Whole bits are there or missing, never a part of one.
        float here=stays(mid_,c.w,open),there=stays(next_,other.z,open);
        // The line of sight goes on through the sheet. Does it cross the border on its way?
        // Then it meets the wall of a crack, or the side of the bit beyond a hole.
        float across_=clamp((dot(-2.*slide,rim.xy)-rim.z)/pixel+.5,0.,1.);
        float ramp=clamp(rim.z/pixel+.5,0.,1.);
        float front_=mix(1.-ramp,ramp,here)*abs(here-there)+here*there;
        float side_=(1.-here)*there*across_;
        // Every crack is a mirror of its own in the glass. Most of them show as a hair, some
        // as a band, and few are turned so that they shine.
        float pair=hash((c.w+other.z)*57.),clear_=smoothstep(.25,.6,pair);
        float hair=(1.-smoothstep(max(.0003,pixel*.35),max(.0009,pixel*1.1),rim.z))*min(1.,.0030/pixel);
        float line=max(hair*(.10+.90*pair*clear_),across_*(.03+.60*pair*pair*clear_))*here*there;
        // Around a hole the side of the bit catches the light.
        float brink=here*(1.-there)*(1.-smoothstep(max(.0006,pixel*.6),max(.0016,pixel*1.6),rim.z));
        // The web: rays from the blow, rings across them that jump at every ray.
        float turn_=atan(sheet.y-blow.y,sheet.x-blow.x)*2.55;
        turn_+=.30*noise1(r*3.+3.)+.16*noise1(r*9.+floor(turn_)*5.)+.03*noise1(r*41.);
        float ray_=abs(fract(turn_)-.5)*max(r,.02)/2.55;
        float ring_=log2(max(r,.01))*2.1+.8*hash(floor(turn_+.5)+blow.x*3.);
        ring_=abs(fract(ring_)-.5)*r/2.1*.69;
        float fine=max(.0007,pixel*.7);
        float web=max(1.-smoothstep(fine*.4,fine*1.6,ray_),(1.-smoothstep(fine*.3,fine*1.3,ring_))*smoothstep(1.1,.2,r));
        web*=(.25+.75*noise1(r*17.+floor(turn_)*7.))*min(1.,.0040/pixel);
        line=max(line,web*here)*open;
        // The mesh has to stay where it is when the glass cracks, so it is the one that
        // whole panes have (glass.frag): squares, and diamonds in the station. `one` and
        // `two` are the ways across its two sets of threads.
        const float PITCH=.034;
        vec2 one=mesh.z>.5?vec2(.7071,.7071):vec2(1.,0.),two=mesh.z>.5?vec2(.7071,-.7071):vec2(0.,1.);
        vec2 m=vec2(dot(sheet+mesh.xy,one),dot(sheet+mesh.xy,two))/PITCH,nth=floor(m),g=abs(fract(m)-.5)*PITCH;
        // From afar it is drawn a little too thick, or nobody would see it.
        float thin=clamp(pixel*.28,.0009,.0021);
        vec2 wires=clamp((thin-g)/pixel+.5,0.,1.)*min(1.,2.*thin/pixel);
        float knot=clamp((.0028-length(g))/pixel+.5,0.,1.)*smoothstep(.3,.1,pixel/PITCH);
        // Past the edge there are only the ends of those that crossed it.
        float border=torn(sheet);
        if(border<0.){
            vec2 end_=vec2(hash(nth.x*1.7+kind.x*31.),hash(nth.y*2.3+kind.x*17.))*.030;
            wires*=step(-end_,vec2(border))*step(abs(vec2(dot(cut.yz,one),dot(cut.yz,two))),vec2(.8));
            knot=0.;
        }
        float wire=max(max(wires.x,wires.y),knot);
        // Each bit of wire between two others is bent in its own way.
        bool first=wires.x>wires.y;
        float bent=first?hash(nth.x*3.1+floor(m.y+.5)*7.7):hash(nth.y*5.3+floor(m.x+.5)*2.9);
        vec2 way_=first?one:two;
        float glass=max(front_,side_);
        if(glass+wire<.02)discard;
        // Every bit leans a little, held by nothing but the wire.
        float k=c.w*177.;
        vec2 lean=vec2(hash(k),hash(k+3.1))*2.-1.;
        face=normalize(N+(T*lean.x+B*lean.y)*.12*open);
        vec3 crack=T*rim.x+B*rim.y;
        float cut_=max(side_,max(brink,line));
        // And none is quite flat, so that a lamp in it is a spot and not a sheet of light.
        vec2 bulge=(at-mid_)*7.;
        deep=normalize(N+(T*(lean.y-bulge.x)-B*(lean.x+bulge.y))*.9);
        polish=mix(.004,.03,min(1.,cut_*2.));
        deep=normalize(mix(deep,N*(pair-.2)+crack*(side_>.5?1.2:-1.)+(T*lean.y-B*lean.x)*.3,min(1.,cut_*1.5)));
        frost=body*(.014+.020*c.w*open+.30*line+.30*brink+.10*side_);
        glow=body*(.030*open+.55*line+.45*brink+.45*side_);
        solid=min(1.,.10+.40*line+.35*brink+.55*side_);
        within=mix(body,tint*tint,max(side_,across_*here*there*clear_)*open);
        // In the glass the wire is dull, and where that is gone it is bare.
        float bare=wire*(1.-glass);
        frost=mix(frost*glass,vec3(.13,.125,.12),wire*(1.-.35*bare));
        glow=mix(glow*glass,vec3(.04+.16*bare),wire);
        if(wire>.3){
            deep=normalize(N*.8+(T*way_.x+B*way_.y)*(bent*2.-1.)*mix(.25,1.3,bare));
            polish=.03;
        }
        solid=max(solid*glass,wire*(.72+.28*bare));
        blur=glass>.5?1.5:-1.;
    }
    float F=mirror(face,v);
    // Paint lies on top of all this. Crumbs that have come apart carry little of it.
    vec4 paint=is(WIRED)&&blur<0.?vec4(0.):written(sheet);
    paint.a*=1.-.5*loose;
    frost=mix(frost,paint.rgb*.9,paint.a);
    glow=mix(glow,paint.rgb*.12,paint.a);
    solid=mix(solid,1.,paint.a);
    F*=1.-paint.a;
    vec3 rgb=lights(world,face,deep,v,frost,glow,front);
    if(is(PLAIN)){
        // A sheet has two faces, and both of them mirror.
        rgb+=.9*lampLight(world,face,v,vec3(0.),vec3(.04),.2);
        F*=2./(1.+F);
    }
    if(blur>=0.){
        if(F>.06||!is(TOUGH))rgb+=beyond(world,reflect(-v,face),blur*.7)*F*(1.-.5*solid);
        // Without a picture of what is behind it, it has to be seen through it. Cracked
        // white there is not much to see, and the clumps must not show where they overlap.
        float full_=echoEye.w>0.?1.:is(TOUGH)||is(FRINGE)?.90:.55;
        solid*=full_;
        if(solid>.02)rgb+=beyond(world,normalize(-v-(deep-N)*.22),blur)*within*solid*(1.-F);
        solid+=(1.-solid)*F;
    }
    // Clear glass takes some of the colour behind it, too.
    solid=max(solid,.06*(1.-body.r)*4.);
    if(kind.z*mood.y>.5){
        // Drops around the place where somebody went through, large ones and a spray of
        // small ones, and none of them quite round.
        vec2 q=sheet+(vec2(noise1(sheet.y*70.),noise1(sheet.x*63.+5.))-.5)*.009;
        vec4 big=crumb(q,3.4),tiny=crumb(q+.137,1.1);
        float much=exp(-r*r/.10);
        float wet=(1.-smoothstep(0.,.0016+pixel,length(big.xy)-(.003+.012*fract(big.w*7.7))))*step(fract(big.w*3.3),.50*much+.02);
        wet=max(wet,(1.-smoothstep(0.,.0008+pixel,length(tiny.xy)-(.0008+.0030*fract(tiny.w*9.1))))*step(fract(tiny.w*5.7),.45*much+.03));
        rgb=mix(rgb,rgb*vec3(.32,.022,.016)+BLOOD*(room.rgb*.6+.02),wet*.9);
        solid=mix(solid,max(solid,.75),wet);
    }
    show(rgb*kind.w*ends,solid*kind.w*ends,v,dist);
}
#endif

#ifdef PATCH
uniform vec3 since;         // seconds since the blow, 1 for splinters and 0 for crumbs
varying vec2 lie;           // how much lies here, and when it came
// Has the piece with this number arrived? They come one by one.
float arrived(float luck_){return step(lie.y+(hash(luck_*177.+2.)-.6)*.45,since.x);}
// Splinters as they fell on the floor, `scale` times as large as in the picture. x: how much
// of the place they cover, y: how much of it is an edge, z: which one it is. `over` is the
// way out over that edge.
vec2 over;
vec3 shreds(vec2 q,mat2 turn_,float scale,float share){
    vec4 c=texture2D(grain,turn_*q/(TILE*scale));
    float far=(c.r-.5)*.008*scale,soft=max(length(vec2(dFdx(far),dFdy(far))),1e-5);
    over=normalize(c.ba*2.-1.+1e-4)*turn_;
    float cover=clamp(far/soft+.5,0.,1.)*step(c.g,share)*arrived(c.g);
    return vec3(cover,cover*(1.-smoothstep(soft*.4,max(.0010,soft*1.4),far)),c.g);
}
void main(){
    if(lie.x<.004)discard;
    vec3 world=eye+ray;
    float dist=length(ray);
    vec3 v=-ray/dist;
    float pixel=mood.z*dist/max(v.y,.1);
    float share=1.-exp(-lie.x*.85);
    vec3 body=mix(tint,vec3(1.),.35);
    vec3 N,deep,frost,glow;
    float cover,F;
    if(since.y>.5){
        // Plain glass: clear splinters from the size of a grain to that of a finger, across
        // and on top of each other, with bare floor in between. One sees their edges, and
        // now and then a face that mirrors something.
        float some=1.-exp(-lie.x*2.6);
        float fine=clamp((.0055/pixel-1.)*.8,0.,1.);
        vec3 c=shreds(world.xz,mat2(.7431,.6691,-.6691,.7431),1.,some*.9);
        vec2 way=over;
        vec3 low=shreds(world.xz+.21,mat2(-.4226,.9063,-.9063,-.4226),1.37,some*.7);
        if(low.x>c.x){c=vec3(low.x,max(low.y,c.y),low.z+3.);way=over;}else c.y=max(c.y,low.y*(1.-.6*c.x));
        // The smallest ones are only there for whoever bends down to them.
        vec3 dust=shreds(world.xz,mat2(.1219,.9925,-.9925,.1219),.30,min(1.,some*1.5))*clamp((.0021/pixel-1.)*1.5,0.,1.);
        if(c.x<.05){c=vec3(dust.x,dust.y,dust.z+7.);way=over;}
        c.xy*=fine;
        float k=c.z*177.;
        vec2 lean=(vec2(hash(k),hash(k+3.1))*2.-1.);
        N=normalize(vec3(lean.x*.13,1.,lean.y*.13));
        deep=normalize(vec3(way.x*.9+lean.y*.4,.55,way.y*.9-lean.x*.4));
        // A rim is bright towards the light and dark on the other side.
        if(c.y>.4)N=normalize(vec3(way.x,.30,way.y));
        float veil=some*(.10+.25*(1.-fine)),shine=hash(k+5.);
        shine=.30+1.5*shine*shine*shine;
        frost=body*(.010*c.x+.26*shine*c.y+.055*veil);
        glow=body*(.06*c.x+.55*c.y+.05*veil);
        F=mirror(N,v);
        F*=2./(1.+F)*max(c.x,.3*veil);
        cover=.05*c.x+.36*c.y+.05*veil;
        if(cover+F<.004)discard;
    }else{
        vec4 c=crumb(world.xz,1.);
        float k=c.w*177.,there=arrived(c.w);
        float fine=clamp((.009/pixel-1.)*.7,0.,1.);
        float piece=mix(share*.8,step(c.w,share)*smoothstep(.10,.26,c.z),fine)*there;
        // Between them lies dust, and that is all that is to be seen from far away.
        float dust=share*(.35+.65*crumb(world.xz+.17,.31).w)*there;
        if(piece+dust<.03)discard;
        vec2 lean=vec2(hash(k),hash(k+3.1))*2.-1.;
        N=normalize(vec3(lean.x*.45*fine,1.,lean.y*.45*fine));
        deep=normalize(vec3(lean.y,.75,-lean.x));
        frost=body*(.17*piece+.10*dust);
        glow=body*.30*piece;
        F=mirror(N,v)*piece;
        cover=.30*piece+.10*dust;
    }
    // It has to be a side that can be seen.
    deep=normalize(deep+v*max(0.,.25-dot(deep,v)));
    vec3 rgb=lights(world,N,deep,v,frost,glow,.04);
    rgb+=beyond(world,reflect(-v,N),2.)*F;
    show(rgb,cover,v,dist);
}
#endif
