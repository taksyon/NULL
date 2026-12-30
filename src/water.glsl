// Still water below a roof: what it mirrors, the rings where something drips into it, and the
// edge of a puddle on a floor.
//
// hall.frag draws the water. In the street a mirrored sky is enough. A cellar has no sky: its
// black water shows lit walls, pipes and people upside down, and without them it looks like a
// brown floor.

// How much the rings tilt the surface at this place. In every field of three metres there is
// one spot where a drop falls from the ceiling, each with a rhythm of its own.
vec2 ringsAt(vec2 at,float t){
    vec2 field=floor(at/2.9);
    float h=hash(field+3.);
    vec2 d=at-(field+.5)*2.9-.22*(vec2(h,hash(field+9.))-.5);
    float r=length(d);
    float pause=2.6+3.1*h;
    float age=fract(t/pause+h*7.)*pause;        // seconds since the last drop
    float front=r-.36*age;
    float wave=cos(front*74.)*exp(-front*front*150.)*exp(-1.25*age)*smoothstep(1.3,.6,r);
    return d/max(r,.001)*wave*.30;
}
// The wall or ceiling that the line from `at` along `r` ends on, in the light of the lamps that
// are on. A lamp knows the box of the room it may shine into, and the largest one is the hall.
vec3 roomAround(vec3 at,vec3 r){
    vec3 low=vec3(0.),high=vec3(0.);
    float most=0.;
    for(int i=0;i<LAMPS;i++){
        if(lampAt[i].w<=0.)break;
        if(any(lessThan(at,lampLow[i]))||any(greaterThan(at,lampHigh[i])))continue;
        vec3 size=lampHigh[i]-lampLow[i];
        if(size.x*size.z>most){most=size.x*size.z;low=lampLow[i];high=lampHigh[i];}
    }
    if(most==0.)return room.rgb*.3;
    r+=vec3(.0007);                             // never exactly along a wall
    vec3 to=(mix(low,high,step(vec3(0.),r))-at)/r;
    float far=min(to.x,min(to.y,to.z));
    vec3 q=at+r*far;
    vec3 face=far==to.y?vec3(0.,-1.,0.):far==to.x?vec3(-sign(r.x),0.,0.):vec3(0.,0.,-sign(r.z));
    vec3 light=room.rgb*.6;
    for(int i=0;i<LAMPS;i++){
        float reach=lampAt[i].w;
        if(reach<=0.)break;
        if(any(lessThan(q,lampLow[i]-.4))||any(greaterThan(q,lampHigh[i]+.4)))continue;
        vec3 d=lampAt[i].xyz-q;
        float d2=max(dot(d,d),.05),near=inversesqrt(d2);
        float fade=clamp(1.-d2*d2/(reach*reach*reach*reach),0.,1.);
        float strength=fade*fade/(1.+.32*d2);
        if(lampColor[i].w>.5)strength*=smoothstep(.10,.52,d.y*near);
        light+=lampColor[i].rgb*strength*max(0.,dot(face,d)*near);
    }
    // Old concrete, with streaks that run down.
    float old=face.y<0.?.5:texture2D(wear,vec2((q.x+q.z)*.23,q.y*.04)).r;
    return light*vec3(.062,.054,.046)*(.25+1.5*old);
}
// Everything the water shows at `at`: what the last picture knows, and the bare room elsewhere.
vec3 mirroredBelow(vec3 at,vec3 N,vec3 v,float dist){
    vec3 r=reflect(-v,N);
    r=normalize(vec3(r.x,max(r.y,.03),r.z));
    vec3 image=roomAround(at,r);
    if(echoEye.w>0.&&dist<30.){
        vec4 seen_=echoLight(at+vec3(0.,.02,0.),r,.10,dist);
        image=mix(image,seen_.rgb,seen_.w);
    }
    return image;
}
// Water or oil on a floor (`spill` in ironwork.rs). `wet` is 0 at the rim of its sheet, where
// it has to look like the floor around it, and 1 in the middle. No floor is level, so the edge
// follows the stains of the floor: first the white line of what dried there before, then damp
// stone, then the film that mirrors the room. Returns how much of that film there is.
float flooded(float wet,vec2 q,Soil s,inout Mat o){
    // Stone drinks along its pores: what is damp has a ragged edge. Water holds itself together.
    vec4 hollow=smeared(0.,q,vec2(.6,.8),2.7,.13);
    float level_=wet+.55*(hollow.a-.5)+.30*(hollow.r-.5);
    float edge=(level_+.26*(s.m.r-.5)+.08*(s.m.g-.5))*smoothstep(0.,.12,wet);
    float soft=.006+1.5*pixel;
    float damp=smoothstep(.10,.46,edge),film=smoothstep(.62-soft,.62+soft,level_);
    float salt=smoothstep(.04,.13,edge)*(1.-smoothstep(.14,.28,edge))*smoothstep(.35,.7,s.m.a);
    o.base*=(1.+.20*salt)*(1.-.36*max(damp,film))*(1.-.42*film);
    o.rough=mix(o.rough,mix(.38,.05,film),max(damp,film));
    o.slope*=(1.-.4*damp)*(1.-.97*film);
    o.gap*=1.-.85*film;
    o.lift=mix(o.lift,.0006,film);
    if(film>0.)o.slope+=.5*ringsAt(q,weather.x)*film;
    return film;
}
