// A drop kill through the player's own eyes: on the way down everything but the victim
// streaks past, and after the blow some blood hangs at the very border of the picture.
// Part of lens.frag, fed by src/gore.rs.
uniform vec4 goreRush;   // how far the picture streaks (0: nothing to do), the victim's place in it, how dark the edges get
uniform vec4 goreEyes;   // how much blood is in the eyes (0: none), how wide its border is, where drops hang, seconds since
#define GORE_LOOKS 12
float goreGrain(vec2 q){
    vec3 a=fract(vec3(q.xyx)*.1031);
    a+=dot(a,a.yzx+33.33);
    return fract((a.x+a.y)*a.z);
}
float goreNoise(vec2 q){
    vec2 i=floor(q),f=fract(q);
    f=f*f*(3.-2.*f);
    return mix(mix(goreGrain(i),goreGrain(i+vec2(1.,0.)),f.x),mix(goreGrain(i+vec2(0.,1.)),goreGrain(i+vec2(1.,1.)),f.x),f.y);
}
// The player's own arms and legs fall along, so they stay sharp: nothing else is within a
// metre of the eyes on the way down. 0 for them, 1 for the world. (These are depths, for
// 0.85 and 1.25 metres, see positionAt.)
float goreWorld(vec2 uv){return smoothstep(.948,.965,texture2D(depthMap,uv).r);}
// Whoever falls sees the world come out of the point he is falling to: nothing moves there,
// and everything moves more the further away it is. The middle therefore stays untouched.
vec3 goreStreaks(vec2 uv,vec3 rgb){
    if(goreRush.x<=0.)return rgb;
    vec2 way=uv-goreRush.yz;
    float r=length(way*vec2(lens.x/lens.y,1.));
    float much=smoothstep(.26,.92,r);
    if(much<=0.)return rgb;
    float own=1.-goreWorld(uv);
    if(own>=1.)return rgb;
    // Every pixel begins somewhere else, or the streaks would fall apart into copies.
    float begin=fract(52.9829189*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))));
    vec2 stride=way*(goreRush.x*much/float(GORE_LOOKS));
    vec3 sum=rgb,weight=vec3(1.);
    for(int i=0;i<GORE_LOOKS;i++){
        float t=float(i)+begin;
        vec2 at=uv-stride*t;
        // The end of a streak is a little warmer than its beginning, as in a real lens.
        vec3 w=(vec3(.80,1.,1.24)+vec3(.40,0.,-.48)*(t/float(GORE_LOOKS)))*goreWorld(at);
        sum+=texture2D(frame,at).rgb*w;
        weight+=w;
    }
    return mix(sum/weight*(1.-goreRush.w*much),rgb,own);
}
// One drop in the eye: it turns what is behind it upside down, lets only red through, and
// mirrors the light once. `q` is the place in it, -1..1, `size` its radius in the picture.
vec4 goreDrop(vec2 q,vec2 size,vec2 middle,float luck){
    float turn=atan(q.y,q.x);
    float d=length(q)*(1.+.10*sin(turn*2.+luck*40.)+.05*sin(turn*3.+luck*70.));
    if(d>=1.)return vec4(0.);
    vec3 behind=texture2D(frame,clamp(middle-q*(.5+.5*d*d)*size*5.,.002,.998)).rgb;
    float bright=dot(behind,vec3(.30,.55,.15));
    vec3 c=(behind*vec3(.75,.02,.05)+bright*vec3(.40,.004,.030))*(1.-.45*d*d*d*d)+vec3(.018,.0002,.0012);
    c+=(bright*.7+.012)*smoothstep(.24,.06,length(q-vec2(-.34,.42)));
    return vec4(c,smoothstep(1.,.80,d));
}
// Blood at the border. Farther in than `goreEyes.y` of the width and of the height this
// returns what it was given.
vec3 goreInEyes(vec3 rgb){
    if(goreEyes.x<=0.)return rgb;
    vec2 at=gl_FragCoord.xy/lens.xy,rim=min(at,1.-at);
    vec2 edge=1.-rim/goreEyes.y;            // 1 at the very border, 0 where it ends
    float most=max(edge.x,edge.y);
    if(most<=0.)return rgb;
    vec2 wide=vec2(lens.x/lens.y,1.),p=at*wide;
    // A film that is thickest in the corners and nowhere quite even.
    float film=clamp(most+.5*max(min(edge.x,edge.y),0.),0.,1.);
    film*=film*(.45+.75*goreNoise(p*5.+goreEyes.z*31.)*(.6+.8*goreNoise(p*23.+goreEyes.z*17.)));
    film=min(film*1.15,1.)*goreEyes.x;
    rgb=mix(rgb,rgb*vec3(.95,.10,.17)+vec3(.022,.0003,.0018),film*.92);
    // Drops along all four sides, each inside its own piece of the border.
    for(int k=0;k<2;k++){
        bool side=k==0;
        float deep=(side?rim.x*wide.x:rim.y)/1.,room_=goreEyes.y*(side?wide.x:1.);
        if(deep>=room_)continue;
        float along=side?p.y:p.x,which=side?step(.5,at.x):2.+step(.5,at.y);
        float cell=side?.070:.052,i=floor(along/cell);
        vec2 id=vec2(i+goreEyes.z*61.,which*7.+3.);
        // Where one hit there are more, and long stretches have none.
        if(goreGrain(id)>.95*smoothstep(.30,.75,goreNoise(vec2(along*4.1+goreEyes.z*47.,which*5.))))continue;
        float luck=goreGrain(id+11.),far=goreGrain(id+23.);
        // Those that have run together are larger, and blinking takes the small ones first.
        float r=min(cell*.46,room_*.42)*mix(.16,1.,luck*luck*luck)*smoothstep(0.,.30,goreEyes.x);
        float mid=(i+.5+(goreGrain(id+37.)-.5)*(1.-2.2*r/cell))*cell;
        float in_=mix(r*.35,room_-r*1.12,far*far);
        vec2 q=(side?vec2(deep-in_,along-mid):vec2(along-mid,deep-in_))/r;
        if(dot(q,q)>1.4)continue;
        // Back to directions in the picture.
        vec2 sign_=vec2(side&&at.x>.5?-1.:1.,!side&&at.y>.5?-1.:1.);
        q*=sign_;
        vec4 drop=goreDrop(q,r/wide,at-q*r/wide,luck);
        rgb=mix(rgb,drop.rgb,drop.a*min(goreEyes.x*2.,1.));
    }
    return rgb;
}
