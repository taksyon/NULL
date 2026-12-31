uniform vec3 quality;
uniform sampler2DShadow shadowMap;
// The strongest lamps near whatever is being drawn, chosen by lamps.rs. Unused
// entries have reach 0 and come last.
#define LAMPS 10
uniform vec4 lampAt[LAMPS];                   // position, reach
uniform vec4 lampColor[LAMPS];                // linear, includes brightness; w: its form
#define TUBE .7                               // half the length of a tube, see lamps.rs
uniform vec3 lampLow[LAMPS],lampHigh[LAMPS];  // the room the lamp may light
// One light that is there for a moment: an explosion, a power, a shot (shock.rs).
// Position and reach, colour, and the box it can fill. Reach 0: nothing.
uniform vec4 glareAt;
uniform vec3 glareColor,glareLow,glareHigh;
uniform vec3 glareLine;     // an electric arc shines along its whole length: the way to its other end
#ifndef CLEAN
// Marks on the scenery, chosen by flames.rs: scorched places, and floors under a
// sprinkler. Middle and how far it fades out (0: no more of them), half the size of
// what lies inside, and how burnt (x), wet (y) and red-hot (z) it is.
#define MARKS 16
uniform vec4 markAt[MARKS],markBox[MARKS],markIs[MARKS];
#endif
// 1 if somebody could stand between this lamp and what is being drawn, and 1 if any of
// the lamps in the list is dark at the moment.
uniform float lampBusy[LAMPS],lampsOut;
// Light bouncing around the room, and how sheltered the place is from sky and
// sun: 0 is the open street, 1 a windowless room.
uniform vec4 room;
// Light computed at start-up by bake.rs, for scenery that never moves. Shaders
// that use it define BAKED and call lookUp() before surfaceLight().
bool baked=false;
float seen[LAMPS];          // how much of each lamp is visible from here
float corner=1.;            // less in corners and under furniture
float trace=0.;             // floors: how much is walked here, walls: touched (traces.rs)
vec4 around=vec4(0.);       // light bounced off the surroundings, share of sky
vec3 nearby=vec3(0.);       // the same as it is right now, set by lampLight()
const vec3 DIM=vec3(.019,.023,.033);
#ifdef BAKED
uniform sampler2DArray lightmap;
void lookUp(vec2 at){
    if(at.x<=0.)return;
    vec4 a=texture2DArray(lightmap,vec3(at,0.));
    vec4 b=texture2DArray(lightmap,vec3(at,1.));
    vec4 c=texture2DArray(lightmap,vec3(at,2.));
    around=texture2DArray(lightmap,vec3(at,3.));
    around.rgb*=around.rgb*1.5;
    // A texel knows which part of a lamp its area sees. The edge of the shadow is where that is
    // one half. Pulling the values apart around it makes a line out of a flight of stairs.
    a=smoothstep(.15,.85,a);b=smoothstep(.15,.85,b);c.xy=smoothstep(vec2(.15),vec2(.85),c.xy);
    seen[0]=a.x;seen[1]=a.y;seen[2]=a.z;seen[3]=a.w;
    seen[4]=b.x;seen[5]=b.y;seen[6]=b.z;seen[7]=b.w;
    seen[8]=c.x;seen[9]=c.y;
    corner=c.z;
    trace=c.w;
    baked=true;
}
#endif
const int SUN_TAPS=6;
float sunVisibility(vec3 world, vec3 N){
    if(quality.x==0. || quality.z>0.)return 1.;
    vec3 q=sunSpace(world)*.5+.5;
    if(any(lessThan(q,vec3(.002)))||any(greaterThan(q,vec3(.998))))return 1.;
    float bias=.00045+.0016*(1.-abs(N.y));
    // Rain and thin clouds make a wide, soft light out of the moon. So look at a few
    // places in a circle, turned differently for every pixel. The surface itself is
    // not flat in the shadow map: `lift` is how much higher it is at each of them.
    float slope=max(N.y+dot(N.xz,vec2(.489,.413)),.15);
    float turn=6.283*fract(52.983*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))));
    float sum=0.;
    for(int i=0;i<SUN_TAPS;i++){
        float a=turn+float(i)*2.39996;
        vec2 step_=vec2(cos(a),sin(a))*(.55*sqrt((float(i)+.5)/float(SUN_TAPS)));
        float lift=clamp(-dot(N.xz,step_)/slope,-1.5,1.5);
        sum+=shadow2D(shadowMap,vec3(q.xy+step_/68.,q.z-lift/36.-bias)).r;
    }
    // The map moves on in steps of 2 m. Soft at its border, so that nobody sees that.
    vec2 rim_=abs(q.xy*2.-1.);
    return mix(sum/float(SUN_TAPS),1.,smoothstep(.82,.98,max(rim_.x,rim_.y)));
}
// SHARED_TORCH
uniform sampler2DShadow torchMap;
// SHARED_HAZE
// Fade towards the night air with distance. Indoors there is hardly any of it.
vec3 throughAir(vec3 rgb,vec3 toEye,float dist,float shelter){
    return mix(rgb,nightAir(-toEye)*(1.-shelter),hazeAt(dist)*(1.-.8*shelter));
}
vec3 linearColor(vec3 c){return pow(max(c,vec3(0.)),vec3(2.2));}
vec3 outputLight(vec3 rgb){
    rgb=max(rgb,vec3(0.));
    return quality.x>0.?rgb:pow(rgb/(1.+.55*rgb),vec3(1./2.2));
}
// Cook-Torrance direct light in linear RGB. The roughness floor accounts
// for the finite width of the district's luminous panels.
vec3 fresnel(vec3 f0,float cosTheta){
    float f=1.-clamp(cosTheta,0.,1.);
    return f0+(1.-f0)*f*f*f*f*f;
}
#ifdef PERSON
// Skin, hair and cloth answer a light in their own way: see actor.frag.
vec3 illuminate(vec3 N,vec3 V,vec3 L,vec3 diffuse,vec3 f0,float rough);
#else
vec3 illuminate(vec3 N,vec3 V,vec3 L,vec3 diffuse,vec3 f0,float rough){
    float nl=max(dot(N,L),0.);
    if(nl<=0. || dot(N,V)<=0.) return vec3(0.);
    vec3 H=normalize(V+L);
    float nh=clamp(dot(N,H),0.,1.);
    float nv=max(dot(N,V),.001);
    float a=rough*rough, a2=a*a;
    float d=nh*nh*(a2-1.)+1.;
    float distribution=a2/(3.14159265*d*d);
    // Height-correlated Smith masking and shadowing, including 1/(4 NL NV).
    float vis=.5/max(.0001,nl*sqrt(nv*nv*(1.-a2)+a2)+nv*sqrt(nl*nl*(1.-a2)+a2));
    vec3 F=fresnel(f0,dot(H,V));
    return nl*((1.-F)*diffuse/3.14159265 + distribution*vis*F);
}
#endif
// The same for a long tube. Dull surfaces cannot tell the difference, but a
// polished floor shows a streak instead of a round spot. For the reflection the
// lamp counts as the point on the tube that the mirrored view comes closest to.
// `lamp` leads to its middle, `half_` from there to its end.
vec3 illuminateTube(vec3 N,vec3 V,vec3 lamp,vec3 half_,vec3 diffuse,vec3 f0,float rough){
    vec3 r=reflect(-V,N);
    vec3 a=lamp-half_,along=2.*half_;
    float ra=dot(r,along);
    float t=(dot(r,a)*ra-dot(a,along))/max(.0001,dot(along,along)-ra*ra);
    vec3 S=a+along*clamp(t,0.,1.);
    float far=length(S);
    // Spread over its length, every part of the tube is that much weaker.
    float size=rough*rough;
    float weaker=size/clamp(size+length(half_)/(3.*far),0.,1.);
    vec3 plain=illuminate(N,V,normalize(lamp),diffuse,vec3(0.),1.);
    return plain+illuminate(N,V,S/far,vec3(0.),f0,rough)*weaker;
}
// Share of its light that a lamp sends into a direction, see `sends` in lamps.rs: a bulb, a
// sign, a hood, a shade, a trough. `down` is 1 right below it.
float sends(float form,float down){
    return form<.25?1.:form<.5?.35+.65*smoothstep(-.6,.2,down):form<.9?1.2*smoothstep(-.03,.20,down):
        form<1.5?smoothstep(.10,.52,down):1.35*smoothstep(.08,.98,down);
}
// SHARED_SHADES
uniform sampler2DShadow ownMap;     // small shadow maps: ownshade.rs, flashshade.rs
// What a flash cannot reach (flashshade.rs). The six pictures of what it sees lie side by side
// in the upper part of the texture.
uniform vec2 glareSolid;            // how much of its shadows there is, and how soft they are
uniform vec4 glareFrom;             // the place it was looked at from, and how far
uniform float glareOpen;            // 1 for what must not be compared with them
float glareShade(vec3 world,vec3 N){
    vec3 d=world-glareFrom.xyz;
    float far=length(d);
    // The farther away, the larger is a pixel of that picture.
    d+=N*(.012+.010*far);
    vec3 a=abs(d);
    float ahead=max(a.x,max(a.y,a.z)),face;
    vec2 at;
    if(a.x>=ahead){face=d.x>0.?0.:1.;at=d.yz;}
    else if(a.y>=ahead){face=d.y>0.?2.:3.;at=d.zx;}
    else{face=d.z>0.?4.:5.;at=d.xy;}
    float deep=(ahead-.012-.004*far-.16)/(glareFrom.w-.16);
    if(deep<=0.)return 1.;
    at=at/(ahead*1.03)*.5+.5;
    float sum=0.;
    for(int i=0;i<8;i++){
        float r=sqrt((float(i)+.5)/8.)*glareSolid.y,t=float(i)*2.39996;
        vec2 q=clamp(at+vec2(cos(t),sin(t))*r,.001,.999);
        q=(vec2(mod(face,3.),floor(face/3.+.01))+q)*vec2(640./2560.,640./2304.)+vec2(0.,1024./2304.);
        sum+=shadow2D(ownMap,vec3(q,deep)).r;
    }
    return mix(1.,sum/8.,glareSolid.x);
}
#ifdef OWN_SHADE
// SHARED_OWN
uniform vec4 ownTile;       // corner and size of this body's part of the texture
uniform vec4 ownBlur;       // two directions, as wide as the edge of the shadow
uniform vec2 ownNear;       // 6 cm on the body
uniform float ownLamp;      // which lamp this is about, from 1. 0: nobody has drawn this body
uniform float ownShare;     // how much of the shadow is there
float ownKnown=0.;          // set while that lamp is added up: nothing has to be guessed
float ownNook=1.;           // less in folds, under chins and where an arm touches the chest
float ownShade(vec3 world,vec3 N,vec3 L){
    float slope=1.-clamp(dot(N,L),0.,1.);
    vec4 q=ownSpace(world+N*(.004+.010*slope)+L*.004);
    vec3 at=q.xyz/q.w*.5+.5;
    if(q.w<=0.||any(lessThan(at.xy,vec2(.012)))||any(greaterThan(at.xy,vec2(.988))))return 1.;
    at.xy=ownTile.xy+at.xy*ownTile.zw;
    float sum=0.,wide=0.;
    for(int i=0;i<12;i++){
        float r=sqrt((float(i)+.5)/12.),a=float(i)*2.39996;
        sum+=shadow2D(ownMap,vec3(at.xy+(ownBlur.xy*cos(a)+ownBlur.zw*sin(a))*r,at.z)).r;
    }
    // Lamps hang above, and so does most of what is lit by them. A place with a lot of the
    // body between itself and the lamp therefore gets less from all around, too.
    for(int i=0;i<8;i++){
        float r=sqrt((float(i)+.5)/8.),a=float(i)*2.39996+.7;
        wide+=shadow2D(ownMap,vec3(at.xy+vec2(cos(a),sin(a))*ownNear*r,at.z)).r;
    }
    // What faces away is dark anyway, or glows a little like ears do.
    float turned=ownShare*smoothstep(-.12,.10,dot(N,L));
    ownNook=mix(1.,.56+.44*wide/8.,turned);
    // A little always finds its way around, or a guard below a lamp is a black hole.
    return mix(1.,.12+.88*sum/12.,turned);
}
#endif
// Direct light from the nearby lamps. Scenery knows from the lightmap which of
// them it can see. For everything else a lamp is confined to the box of its room,
// which keeps light from leaking through walls and floors.
vec3 lampLight(vec3 world,vec3 N,vec3 v,vec3 diffuse,vec3 f0,float rough){
    vec3 sum=vec3(0.);
    float on=0.,all=.0001;
    float open=.0001,kept=.0001;    // lamp light without and with people in the way
    for(int i=0;i<LAMPS;i++){
        float reach=lampAt[i].w;
        if(reach<=0.)break;
        // Out of sight. It only counts for the bounced light, and only if a lamp is out.
        if(baked&&seen[i]<=0.&&lampsOut==0.)continue;
        if(!baked&&(any(lessThan(world,lampLow[i]))||any(greaterThan(world,lampHigh[i]))))continue;
        vec3 delta=lampAt[i].xyz-world;
        float d2=dot(delta,delta);
        // Inverse square with a soft core, eased to zero at the reach (lamps.rs).
        float fade=clamp(1.-d2*d2/(reach*reach*reach*reach),0.,1.);
        float strength=fade*fade*2.49/(.6+d2);
        // Hanging lamps keep their light off the ceiling (Lamp::towards).
        strength*=sends(lampColor[i].w,delta.y*inversesqrt(max(.0001,d2)));
        if(baked){
            // The signals of a parked car (form -1) are not part of that light.
            if(lampColor[i].w>-.5){
                all+=strength;
                on+=strength*step(.0001,lampColor[i].r+lampColor[i].g+lampColor[i].b);
            }
            strength*=seen[i];
        }
        if(strength<.0002)continue;
        float bright=strength*max(lampColor[i].r,max(lampColor[i].g,lampColor[i].b));
        // A surface that faces away gets nothing from this lamp anyway.
        float past=lampBusy[i]>0.&&strength>.003&&dot(N,delta)>0.?pastCrowd(world,lampAt[i].xyz,lampColor[i].w):1.;
        open+=bright;
        kept+=bright*past;
        strength*=past;
#ifdef OWN_SHADE
        ownKnown=0.;
        if(abs(float(i)+1.-ownLamp)<.5&&strength>.001){
            strength*=ownShade(world,N,delta*inversesqrt(max(.0001,d2)));
            ownKnown=ownShare;
        }
#endif
        float form=lampColor[i].w;
        sum+=lampColor[i].rgb*strength*(form>1.5&&rough<.6
            ?illuminateTube(N,v,delta,form>2.5?vec3(0.,0.,TUBE):vec3(TUBE,0.,0.),diffuse,f0,max(rough,.2))
            :illuminate(N,v,delta*inversesqrt(max(.0001,d2)),diffuse,f0,max(rough,.2)));
    }
#ifdef OWN_SHADE
    ownKnown=0.;
#endif
    // The bounced light was computed with every lamp on. When some are dark, it
    // fades with them.
    // Eyes that look at a lit place do not get used to the dark next to it.
    nearby=baked?around.rgb*(all>.001?on/all:1.)+DIM*(1.-.68*on/(on+.02)):room.rgb;
    // A body in front of the lamp also keeps out some of the light that bounces
    // in from around it.
    if(baked)nearby*=mix(.55,1.,kept/open);
    // Most lamps hang below the ceiling and shine down, and dark floors send little back up.
    if(baked)nearby*=1.-.38*smoothstep(.2,.95,-N.y);
    if(crowd[0].w!=0.)corner*=besideCrowd(world,N);
    return sum;
}
// Light from the flashlights in guards' hands.
vec3 torchLight(vec3 world,vec3 N,vec3 v,vec3 diffuse,vec3 f0,float rough){
    vec3 sum=vec3(0.);
    for(int i=0;i<TORCHES;i++){
        float power=torchAt[i].w;
        if(power<=0.)break;
        vec3 q=torchSpace(i,world);
        if(q.z<.15||q.z>TORCH_REACH)continue;
        vec2 s=q.xy/(q.z*TORCH_SPREAD);
        float r=length(s);
        if(r>=1.)continue;
        // A hot middle, a soft rim, and the faint ring every cheap reflector has.
        float beam=smoothstep(1.,.35,r)*(.62+.38*smoothstep(.5,.1,r))+.10*smoothstep(.10,.0,abs(r-.72));
        float ease=1.-q.z/TORCH_REACH;
        beam*=ease*power/(1.+.07*q.z*q.z);   // focused, so it carries further than a lamp
        // Right in front of it an eye would narrow its pupil. This one cannot, so whoever stands
        // next to a guard gets less, or uniforms turn into white paper.
        beam*=mix(.34,1.,smoothstep(.3,2.6,q.z));
        // Compare a little closer to the lamp, so that surfaces do not shade themselves.
        float depth=torchDepth(q.z*.988-.02);
        beam*=shadow2D(torchMap,vec3((s.x*.5+.5+float(i))/float(TORCHES),s.y*.5+.5,depth*.5+.5)).r;
        if(beam<.0005)continue;
        sum+=TORCH_COLOR*beam*illuminate(N,v,normalize(torchAt[i].xyz-world),diffuse,f0,max(rough,.2));
    }
    return sum;
}
#ifndef CLEAN
float grain3(vec3 q){
    // Uneven cells that flow into each other, in two sizes: 0..1, no pattern to be seen.
    float sum=0.;
    for(int k=0;k<2;k++){
        vec3 i=floor(q),f=q-i;
        f*=f*(3.-2.*f);
        // Eight corners of a cube, four at a time: the numbers in them are made up.
        vec4 n=i.x+i.y*57.+113.*i.z+vec4(0.,1.,57.,58.);
        vec4 low=fract(sin(mod(n,1931.))*4375.85),high=fract(sin(mod(n+113.,1931.))*4375.85);
        vec4 z=mix(low,high,f.z);
        vec2 y=mix(z.xy,z.zw,f.y);
        sum+=mix(y.x,y.y,f.x)*(k==0?.66:.34);
        q=q*2.31+vec3(7.1,3.7,5.3);
    }
    return sum;
}
// What fire and water did to a surface. Returns how much of it glows.
float marked(vec3 world,inout vec3 N,inout vec4 base,inout float rough,inout float metal){
    float glow=0.;
    for(int i=0;i<MARKS;i++){
        float fade=markAt[i].w;
        if(fade<=0.)break;
        vec3 d=max(abs(world-markAt[i].xyz)-markBox[i].xyz,vec3(0.));
        float far=dot(d,d);
        if(far>fade*fade)continue;
        float s=sqrt(far)/fade;
        vec4 what=markIs[i];
        if(what.y>0.){
            // Water stays on the floor.
            if(N.y<.7||abs(world.y-markAt[i].y)>.3)continue;
            float wet=what.y*smoothstep(1.,.78,s+.2*(grain3(world*3.)-.5));
            base.rgb*=1.-.34*wet;
            rough=mix(rough,.09,wet*.93);
            N=normalize(mix(N,vec3(0.,1.,0.),.88*wet));    // it fills every dent
        }else if(what.z>0.){
            float vein=smoothstep(.55,.74,grain3(world*9.)*(1.-s));
            glow=max(glow,vein*what.z);
        }else{
            // Small marks are just as ragged as big ones.
            float fine=max(6.,2.4/fade);
            float burnt=what.x*smoothstep(1.,.25,s+.7*(grain3(world*fine)-.45)+(fine>6.?.8*(grain3(world*fine*2.7)-.4):0.));
            float soot=dot(base.rgb,vec3(.33));
            base.rgb=mix(base.rgb,vec3(.035+.13*soot),burnt);
            rough=mix(rough,.92,burnt);
            metal*=1.-burnt;
        }
    }
    return glow;
}
#endif
vec3 surfaceLight(vec3 world,vec3 N,vec3 v,vec4 base,float rough,float metal,float shelter){
    float ember=0.;
#ifndef GLOSSY
    rough=max(rough,.26);
#endif
#ifndef CLEAN
    if(markAt[0].w>0.)ember=marked(world,N,base,rough,metal);
#endif
    vec3 r=reflect(-v,N);
    vec3 albedo=linearColor(base.rgb);
    rough=clamp(rough,.12,.98);
    vec3 diffuse=albedo*(1.-metal);
    vec3 f0=mix(vec3(.04),albedo,metal);

    // Outdoors: an overcast night. What little light there is comes from above.
    vec3 sky=mix(vec3(.010,.012,.019),vec3(.085,.110,.165),smoothstep(-.25,.9,r.y));
    vec3 ambient=mix(vec3(.026,.032,.052),vec3(.092,.118,.172),N.y*.5+.5);
    // A flash comes from its own side of the sky.
    vec3 flash=stormLight();
    sky+=flash*stormFrom(r)*1.2*smoothstep(-.15,.25,r.y);
    ambient+=flash*(.22+1.5*max(dot(N,stormSide()),0.)+.20*N.y);
    vec3 direct=lampLight(world,N,v,diffuse,f0,rough)+torchLight(world,N,v,diffuse,f0,rough);
    if(glareAt.w>0.){
        vec3 to=glareAt.xyz-world;
        float along=clamp(-dot(to,glareLine)/max(dot(glareLine,glareLine),1e-4),0.,1.);
        to+=glareLine*along;
        float d2=dot(to,to);
        float fade=max(0.,1.-d2/(glareAt.w*glareAt.w));
        // Walls keep it in. Soft at the border, where there may be a doorway.
        vec3 in_=smoothstep(vec3(-.5),vec3(.3),min(world-glareLow,glareHigh-world));
        fade*=fade*in_.x*in_.y*in_.z/(1.+.32*d2)*(1.-.72*along);
        // Blinding right where an arc goes in.
        if(glareLine!=vec3(0.))fade*=1.+.8*(1.-along)/(1.+45.*d2);
        // A long arc has no small sharp reflection, on whatever it shines.
        float dull=max(rough,glareLine!=vec3(0.)?.5:.25);
        // Some of it comes back from all around.
        float free=1.;
        // The arc shines along its whole length, and only a place near its far end has shadows.
        // Around the hand there is light from all of the rest.
        if(fade>1e-4&&glareSolid.x>0.&&glareOpen<.5)free=mix(glareShade(world,N),1.,.85*along);
        // What the walls throw back also gets behind things.
        if(fade>1e-4)direct+=glareColor*fade*(illuminate(N,v,to*inversesqrt(max(d2,.01)),diffuse,f0,dull)*free+diffuse*.07);
    }
    if(baked){
        // Light from the walls around, and from the sky as far as it is in view.
        // Rooms see little sky through a window, but a flash is so bright that this
        // is enough to fill them.
        ambient=(nearby+ambient*around.a+flash*.42*sqrt(around.a)*shelter)*corner;
        sky=mix(nearby+sky*mix(.35,1.,around.a),nearby*(.75-.35*r.y)+sky*around.a*.5,shelter);
        sky*=.4+.6*corner;
    }else{
        // Indoors the surroundings are walls lit by the room's own lamps. Floors
        // are brighter than ceilings, so light also comes from below.
        sky=mix(sky,room.rgb*(.75+.5*r.y),shelter);
        ambient=mix(ambient,room.rgb*(1.+.25*N.y),shelter);
    }
#ifdef OWN_SHADE
    ambient*=ownNook;
    sky*=ownNook;
#endif
    vec3 envF=fresnel(f0,dot(N,v));
#ifdef OWN_MIRROR
    sky*=1.-OWN_MIRROR;     // this shader has a real picture of it
#endif
    vec3 bounce=ambient*diffuse*(1.-envF)+sky*envF*(1.-.78*rough);
    vec3 rgb=bounce*base.a;
    vec3 key=normalize(vec3(.45,.92,.38));
    rgb+=direct+vec3(1.9,.42,.05)*ember;
    float open=1.-shelter;
    if(open<.01)return rgb;
    // The moon behind thin clouds: just enough to give things a shape.
    // What faces away from it does not need to know about shadows.
    // Its image in a wet floor would be a bright spot one metre from the player's feet that
    // follows every step. The clouds spread it so far that nothing of that is left.
    float wide=mix(rough,1.,.9*smoothstep(.6,.85,N.y)*smoothstep(.5,.8,v.y));
    vec3 moon=open*illuminate(N,v,key,diffuse,f0,wide)*vec3(.46,.55,.74);
    if(moon.r+moon.g+moon.b>.0006)rgb+=moon*sunVisibility(world,N);
    return rgb;
}
// Things that move from room to room take the shelter of the place they are in.
vec3 surfaceLight(vec3 world,vec3 N,vec3 v,vec4 base,float rough,float metal){
    return surfaceLight(world,N,v,base,rough,metal,room.a);
}
