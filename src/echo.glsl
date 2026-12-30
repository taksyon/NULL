// Reflections found in the picture of the last frame, see echo.rs.
uniform sampler2D echo;             // colour, distance
uniform vec4 echoEye;               // its camera; w: rows of the picture, 0 for none
uniform vec4 echoAhead,echoRight,echoUp;    // w: where to begin, 0..1; how many looks; unused
// Place in that picture, and distance along its line of sight.
vec3 echoSpace(vec3 world){
    vec3 d=world-echoEye.xyz;
    float z=dot(d,echoAhead.xyz);
    return vec3(vec2(dot(d,echoRight.xyz),dot(d,echoUp.xyz))/max(z,.01)+.5,z);
}
// The light around the place that a look has found `reach` metres along `r`. The tiny bumps of
// a floor tilt the mirrored line up and down much more than sideways, the more so the flatter
// one looks at it: that is why lamps on a damp floor are long streaks that point at the viewer.
// Three places along the streak stand for all of it, others in every pixel and every picture.
vec3 echoStreak(vec3 world,vec3 r,float reach,float rough,float dist,float grain){
    vec3 n=r-normalize(world-echoEye.xyz);
    n/=max(length(n),.001);
    float rise=clamp(dot(n,r),.02,.999);
    vec3 up=(n-r*rise)/sqrt(1.-rise*rise);
    float bump=2.*rough*rough;
    // Nothing is mirrored from below the surface. Beyond that every place counts the same,
    // because they lie closer together where more bumps point.
    float s=rise/(bump*sqrt(1.-rise*rise)+.0001);
    float low=max(-.93,-s/sqrt(1.+s*s));
    float rows=bump*reach/(dist+reach)*echoEye.w*.55;
    vec4 sum=vec4(0.);
    for(int i=0;i<3;i++){
        float u=mix(low,.93,.3333*(float(i)+grain));
        float far=inversesqrt(1.-u*u);
        vec3 at=echoSpace(world+(r+up*(bump*u*far))*reach);
        float wide=rows*max(rise,.07*(.93-low)*far*far*far);
        vec4 one=texture2DLod(echo,at.xy,clamp(log2(max(wide,1.6)),0.,6.));
        // Not from outside the picture, and not from the player's own hands (60000, see
        // echo.frag).
        vec2 off=abs(at.xy-.5);
        if(at.z>.05&&max(off.x,off.y)<.5&&one.a<320.)sum+=vec4(one.rgb,1.);
    }
    return sum.rgb/max(sum.a,.001);
}
// One look from `world` along `r`. `grain`, 0..1, says where in the first step it begins.
vec4 echoLook(vec3 world,vec3 r,float rough,float dist,float grain){
    float t=.06+.012*dist,last=0.;
    t*=1.+.7*grain;
    float hit=0.;
    vec3 at=vec3(0.);
    // Ten looks reach 40 metres. Fifteen shorter steps found hardly anything more and took a
    // tenth of the time of all walls.
    for(int i=0;i<10;i++){
        at=echoSpace(world+r*t);
        if(at.z<.05||at.x<0.||at.x>1.||at.y<0.||at.y>1.)break;
        float behind=at.z-texture2DLod(echo,at.xy,0.).a;
        // Behind something, but not so far that the line passes behind it.
        if(behind>.01+.002*at.z&&behind<.5+(t-last)*1.4){hit=1.;break;}
        last=t;
        t=t*1.7+.08;
        if(t>40.)break;
    }
    if(hit<.5){
        // Nothing nearby. Far away, towers and sky look the same from everywhere.
        at=echoSpace(world+r*120.);
        vec2 rim_=smoothstep(vec2(0.),vec2(.12,.16),.5-abs(at.xy-.5));
        if(at.z<.05||rim_.x*rim_.y<=0.)return vec4(0.);
        float far=texture2DLod(echo,at.xy,2.).a;
        return vec4(echoStreak(world,r,120.,rough,dist,grain),
            // The player's own hands hide what is behind them.
            rim_.x*rim_.y*smoothstep(35.,60.,far)*(1.-smoothstep(255.,320.,far))*smoothstep(12.,40.,t));
    }
    // Close in on the exact place.
    float low=last,high=t;
    for(int i=0;i<5;i++){
        t=.5*(low+high);
        at=echoSpace(world+r*t);
        if(at.z>texture2DLod(echo,at.xy,0.).a)high=t;else low=t;
    }
    at=echoSpace(world+r*high);
    float off=abs(at.z-texture2DLod(echo,at.xy,0.).a);
    // Towards the border of the picture it fades out instead of ending.
    vec2 edge=smoothstep(vec2(0.),vec2(.12,.16),.5-abs(at.xy-.5));
    float trust=edge.x*edge.y*(1.-smoothstep(.25,1.1+.06*at.z,off))*(1.-smoothstep(26.,40.,high));
    return vec4(echoStreak(world,r,high,rough,dist,grain),trust);
}
// Look from `world` along `r`. Returns the light found there, and in w how much
// to trust it. `rough` blurs it, more so the farther away it is.
vec4 echoLight(vec3 world,vec3 r,float rough,float dist){
    // The steps of a look get longer and longer. A different start for every pixel hides
    // them, and another one in the next picture, because pictures are averaged (steady.rs).
    // A single photograph has no next picture and looks four times instead.
    float grain=fract(52.9829*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))))+echoAhead.w;
    if(echoRight.w<1.5)return echoLook(world,r,rough,dist,fract(grain));
    vec4 sum=vec4(0.);
    for(int i=0;i<4;i++){
        vec4 one=echoLook(world,r,rough,dist,fract(grain+.25*float(i)));
        sum+=vec4(one.rgb*one.w,one.w);
    }
    return vec4(sum.rgb/max(sum.w,.001),.25*sum.w);
}
