// How glass looks, for whatever is made of it: the panes of windows (glass.frag) and what is
// left of them on the floor. It only needs to know where a point is, which way the glass
// faces there, where the eye is, and the kind of glass (glazing.rs): 0 toughened, 1 plain,
// 2 wired. The lamps come from SHARED_LIGHT, which has to stand in front of this.
//
// Clean glass has no colour of its own. It throws back a little of what is in front of it,
// eight parts in a hundred when one looks straight at it and nearly everything at a flat
// angle, and lets the rest through. So it is never painted grey or blue here.

// How much a sheet throws back, both of its faces together. `face`: cosine between the line
// of sight and the way it faces.
float glassMirror(float face){
    float f=1.-clamp(face,0.,1.),g=f*f;
    float one=.043+.957*g*g*f;
    return 2.*one/(1.+one);
}
// How much brighter than one sees them directly lamps are in glass that throws back `share`.
// In truth a lamp is hundreds of times brighter than the room, which is why it shows even in
// a sheet that mirrors next to nothing. A screen cannot be that bright, so it gets help here,
// but never outshines the lamp itself.
float glassShine(float share){return min(4.5,1./share);}
// The colour of what gets through. Iron makes thick glass green. The way inside of the glass
// gets longer at a flat angle, but never by more than a third: light bends when it enters.
vec3 glassTint(float face,float kind){
    vec3 eats=kind<.5?vec3(.100,.032,.062):kind<1.5?vec3(.040,.034,.085):vec3(.150,.105,.130);
    return exp(-eats*inversesqrt(1.-.433*(1.-face*face)));
}
// Light that gets lost inside of a sheet comes out where it ends: the green line along every
// cut and broken edge. Multiply it by the light around.
vec3 glassEdge(float kind){
    return kind<.5?vec3(.20,.62,.47):kind<1.5?vec3(.34,.56,.47):vec3(.28,.46,.39);
}
// 0 for lamps that are not to be seen in glass, 2 for those that only show in it and give
// it no light.
#ifndef GLASS_LAMP
#define GLASS_LAMP(i) 1.
#endif
// The picture of one lamp in a mirror. `d` leads from the glass to the lamp, `r` is the
// mirrored line of sight, `w` the form as in lighting.glsl, `fine` the size of a pixel over
// there. Lamps are flattened balls and rods here, so they stay sharp at any distance and
// slide over the glass as one walks by. x: how much of the pixel it covers, y: 1 on it and
// on the shade around it.
vec2 lampImage(vec3 d,vec3 r,float w,float fine){
    float size=w>1.5?.066:.135;
    // Hanging lamps shine from below their shade.
    float below=w>1.5?smoothstep(.0,.16,r.y):w>.5?smoothstep(-.10,.02,r.y):1.;
    vec3 flat_=vec3(1.,w>1.5?2.4:3.2,1.);
    if(w>.5&&w<1.5)d.y-=.05;
    d*=flat_;
    vec3 q=normalize(r*flat_);
    float ahead=dot(d,q);
    if(w>1.5){
        // The point on the tube that the line of sight comes closest to.
        vec3 along=w>2.5?vec3(0.,0.,TUBE-.05):vec3(TUBE-.05,0.,0.);
        float a=dot(along,q),b=dot(along,along);
        d+=along*clamp((a*ahead-dot(along,d))/max(b-a*a,1e-4),-1.,1.);
        ahead=dot(d,q);
    }
    vec3 off=d-q*ahead;
    float miss=length(off);
    float soft=fine*max(length(off*flat_)/max(miss,1e-4),1.);
    // Whatever is thinner than a pixel becomes paler instead of flickering.
    return ahead<=0.?vec2(0.):vec2(clamp((size-miss)/soft+.5,0.,1.)*min(1.,2.*size/soft)*below,smoothstep(size+.18+14.*soft,size+.08+5.*soft,miss));
}
// What the lamps do to a sheet of glass at `p` that faces the eye with N.
//   lamps   their pictures in it
//   front, back   light that falls on it from this side and from the other
//   veil    lamps behind it, right next to the line of sight: they make dust shine
// glassNear says whether one of these pictures is at this place or right next to it.
float glassNear;
void glassLamps(vec3 p,vec3 N,vec3 v,vec3 r,out vec3 lamps,out vec3 front,out vec3 back,out vec3 veil){
    lamps=vec3(0.);front=vec3(0.);back=vec3(0.);veil=vec3(0.);glassNear=0.;
    // How far the line of sight moves from one pixel to the next: on the glass, and more with
    // every metre behind it.
    float foot=.75*length(fwidth(p)),spread=.75*length(fwidth(r));
    for(int i=0;i<LAMPS;i++){
        float reach=lampAt[i].w;
        if(reach<=0.)break;
        vec3 power=lampColor[i].rgb,d=lampAt[i].xyz-p;
        float form=lampColor[i].w,d2=max(dot(d,d),1e-4);
        float fade=clamp(1.-d2*d2/(reach*reach*reach*reach),0.,1.);
        vec3 to=d*inversesqrt(d2);
        float strength=GLASS_LAMP(i)>1.5?0.:fade*fade/(1.+.32*d2);
        if(form>.5)strength*=smoothstep(.10,.52,to.y);
        float side=dot(to,N);
        vec3 light=power*strength;
        if(side>0.){
            front+=light*side;
            // A lamp is about a tenth as bright to look at as the light it gives next to it.
            // Most lamps are nowhere near the mirrored line of sight.
            float ahead=dot(d,r);
            if(GLASS_LAMP(i)>0.&&ahead>0.&&d2-ahead*ahead<1.3){
                vec2 one=lampImage(d,r,form,max(foot+spread*ahead,.002));
                lamps+=power*(.11*one.x);
                glassNear=max(glassNear,one.y);
            }
        }else{
            back-=light*side;
            float s=max(-dot(to,v),0.);
            s*=s;s*=s;s*=s;
            veil+=light*s*s*s;
        }
    }
}
// All of it at once: add `shine` to `through` times what is behind the glass. For the room
// in the glass a guess has to do: it is about as bright as the light that comes from there.
void glassLook(vec3 p,vec3 N,vec3 eye,float kind,out vec3 shine,out vec3 through){
    vec3 v=normalize(eye-p);
    if(dot(N,v)<0.)N=-N;
    float face=dot(N,v),share=glassMirror(face);
    vec3 r=reflect(-v,N),lamps,front,back,veil;
    glassLamps(p,N,v,r,lamps,front,back,veil);
    vec3 room_=room.rgb*(.30+.12*r.y)+front*.02+nightAir(r)*(1.-room.a);
    shine=(room_+lamps*glassShine(share))*share;
    through=glassTint(face,kind)*(1.-share);
}
