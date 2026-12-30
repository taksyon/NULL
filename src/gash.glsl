// Blood on a person: where the blade went in it soaks the cloth, and from there it is
// thrown over the shoulders and the helmet. It moves with the body, so everything is
// reckoned on the body as it stands before it is posed. Set by Cast::wounded.
// SHARED_CRIMSON
uniform vec4 wound;     // where, and how much has come out already (0: nobody was hurt, less: the player's own fist)
float soaked=0.;        // how much of this pixel it covers
vec3 gore_=vec3(0.);    // and in which red
vec3 gashGrain(vec3 q){
    q=fract(q*vec3(.1031,.1030,.0973));
    q+=dot(q,q.yxz+33.33);
    return fract((q.xxy+q.yxx)*q.zyx);
}
// Drops that were flung over the body. All of them came from the wound, so each one is a
// streak that points back at it: blunt where it hit, thinner and thinner behind. `n` is the
// direction from there, `r` how far it is, and both are divided into boxes with one drop in
// each. Tells how many metres a place is inside of one, less than 0 outside.
float flung(vec3 n,float r,float many,float thick,float share,float bent){
    vec3 c=n*many,i=floor(c),lucky=gashGrain(i+many);
    if(lucky.x>share)return -1.;
    vec3 other=gashGrain(i+29.);
    vec3 mid=(i+.5+(gashGrain(i+11.)-.5)*.5)/many;
    float from=wound.w*mix(.05,.46,other.x),long_=thick*(1.5+16.*other.y*other.y);
    // No wider than its box, or it would end in a straight line.
    float w=min(thick*(.14+.86*lucky.y*lucky.y*lucky.y),.24*r/many);
    float off=length(n-normalize(mid)*length(n))*r,s=(r-from)/long_;
    if(off>w*1.2||s>1.)return -1.;
    w*=bent;
    if(s<0.)return w-length(vec2(off,from-r));
    return min(w*pow(max(1.-s,0.),.7)-off,(1.-s)*long_);
}
// On the player's own black glove, right before the eyes, it is a dark wet film without any
// outline: smeared over the knuckles, thinner towards the sleeve, and red where it is thin.
void smeared(inout vec3 base,inout vec3 N,inout float rough,float r){
    float much=-wound.w;
    if(r>much)return;
    vec4 a=texture2D(wear,vec2(local.x+.6*local.z,local.y+.3*local.z)*3.1+.13);
    vec4 b=texture2D(wear,vec2(local.z-.5*local.x,local.y-.2*local.x)*9.7+.57);
    float film=smoothstep(.40,.74,.75*a.r+.50*b.r+.13-.80*r/much);
    float cover=film*(.55+.40*b.a);
    gore_=mix(vec3(.25,.0018,.034),vec3(.070,.0006,.0100),film*(.45+.55*a.a));
    base=mix(base,gore_,cover);
    N=normalize(N+(vec3(b.r,a.r,b.a)-.5)*.30*cover);
    rough=mix(rough,.30,cover);
    coat=mix(coat,.45,cover);coatRough=mix(coatRough,.22,cover);
    soaked=cover;
}
// Changes what the pixel is made of, before any light falls on it.
void bloodied(inout vec3 base,inout vec3 N,inout float rough,inout float metal){
    vec3 d=local-wound.xyz;
    float r=length(d);
    if(wound.w<0.){smeared(base,N,rough,r);return;}
    if(r>=.62*wound.w)return;
    // Clouds in many sizes, seen from two sides, or they would be drawn out into lines
    // wherever cloth lies along the way one is looking.
    vec2 one=vec2(local.x+.6*local.z,local.y+.3*local.z)*1.2+.13,two=vec2(local.z-.5*local.x,local.y-.2*local.x)*1.2+.57;
    vec4 a=texture2D(wear,one),b=texture2D(wear,two),c=texture2D(wear,one*4.7),e=texture2D(wear,two*4.7);
    // Cloth drinks it. A plate only gets what lands on it.
    bool plate=col.a>.5;
    float wide=wound.w*(plate?.30:.42),h=wound.w*(plate?.02:.05)-wide*.18-r*(d.y<0.?.8:1.);
    h+=wide*clamp(.5+(a.r+b.r-1.)*1.15+(c.r-.5)*.25,0.,1.);
    if(h<.004){
        vec3 n=d/max(r,.001);
        float near_=1.-r/(.62*wound.w),bent=.5+c.r;
        h=max(h,flung(n,r,5.,.0130,.95*near_,bent));
        h=max(h,flung(n,r,9.,.0070,1.10*near_,bent));
        h=max(h,flung(n,r,17.,.0030,1.00*near_,bent));
    }
    float cover=smoothstep(0.,max(length(eye-p)*.0009,.0008),h);
    if(cover<=0.)return;
    // It is thin here and gathers there. On a plate the rim is thick as well, and in between
    // the metal shows through.
    float gathers=smoothstep(.36,.64,.55*e.r+.45*b.a+.10*(a.r-.5));
    float deep=smoothstep(.0,plate?.0035:.03,h)*(plate?gathers:mix(.45,1.,gathers)),wet=plate?1.:deep;
    cover*=plate?mix(.58,.95,max(gathers,smoothstep(.0030,.0008,h))):.90;
    // It gathers here and is thin there, or a plate would mirror a lamp in one piece.
    vec3 uneven=(vec3(c.r,e.r,a.a)-.5)*.55;
    N=normalize(N+uneven*cover);
    gore_=mix(vec3(.42,.0035,.080),vec3(.17,.0014,.034),deep);
    base=mix(base,gore_,cover);
    rough=mix(rough,plate?.28:mix(.75,.40,deep),cover);
    float dry=1.-cover;
    metal*=dry;skin*=dry;hair*=dry;fuzz*=dry;
    coat=mix(coat,.10+.25*wet,cover);coatRough=mix(coatRough,.26,cover);
    soaked=cover;
}
// And after that. Lights on the armour shine through it.
vec3 bled(vec3 rgb){
    if(col.a>.5&&max(max(col.r,col.g),col.b)>.94)rgb*=mix(vec3(1.),vec3(.35,.004,.05),soaked);
    return mix(rgb,crimson(rgb,gore_,1.25,.8),soaked);
}
