// Reflections found in the picture of the last frame, see echo.rs.
uniform sampler2D echo;             // colour, distance
uniform vec4 echoEye;               // its camera; w: rows of the picture, 0 for none
uniform vec4 echoAhead,echoRight,echoUp;
// Place in that picture, and distance along its line of sight.
vec3 echoSpace(vec3 world){
    vec3 d=world-echoEye.xyz;
    float z=dot(d,echoAhead.xyz);
    return vec3(vec2(dot(d,echoRight.xyz),dot(d,echoUp.xyz))/max(z,.01)+.5,z);
}
// Look from `world` along `r`. Returns the light found there, and in w how much
// to trust it. `rough` blurs it, more so the farther away it is.
vec4 echoLight(vec3 world,vec3 r,float rough,float dist){
    // The steps get longer. A different start for every pixel hides them.
    float grain=fract(52.9829*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))));
    float t=.06+.012*dist,last=0.;
    t*=1.+.25*grain;
    float hit=0.;
    vec3 at=vec3(0.);
    for(int i=0;i<15;i++){
        at=echoSpace(world+r*t);
        if(at.z<.05||at.x<0.||at.x>1.||at.y<0.||at.y>1.)break;
        float behind=at.z-texture2DLod(echo,at.xy,0.).a;
        // Behind something, but not so far that the line passes behind it.
        if(behind>.01+.002*at.z&&behind<.5+(t-last)*1.4){hit=1.;break;}
        last=t;
        t=t*1.42+.06;
        if(t>40.)break;
    }
    if(hit<.5){
        // Nothing nearby. Far away, towers and sky look the same from everywhere.
        at=echoSpace(world+r*120.);
        vec2 rim_=smoothstep(vec2(0.),vec2(.12,.16),.5-abs(at.xy-.5));
        if(at.z<.05||rim_.x*rim_.y<=0.)return vec4(0.);
        vec4 far=texture2DLod(echo,at.xy,clamp(log2(max(rough*rough*echoEye.w*.55,1.)),0.,6.));
        return vec4(far.rgb,rim_.x*rim_.y*smoothstep(35.,60.,far.a)
            // The player's own hands (900, see echo.frag) hide what is behind them.
            *(1.-smoothstep(255.,320.,far.a))*smoothstep(12.,40.,t));
    }
    // Close in on the exact place.
    float low=last,high=t;
    for(int i=0;i<4;i++){
        t=.5*(low+high);
        at=echoSpace(world+r*t);
        if(at.z>texture2DLod(echo,at.xy,0.).a)high=t;else low=t;
    }
    at=echoSpace(world+r*high);
    float off=abs(at.z-texture2DLod(echo,at.xy,0.).a);
    // Towards the border of the picture it fades out instead of ending.
    vec2 edge=smoothstep(vec2(0.),vec2(.12,.16),.5-abs(at.xy-.5));
    float trust=edge.x*edge.y*(1.-smoothstep(.25,1.1+.06*at.z,off))*(1.-smoothstep(26.,40.,high));
    float wide=rough*rough*high/(dist+high)*echoEye.w*.55;
    vec3 rgb=texture2DLod(echo,at.xy,clamp(log2(max(wide,1.6)),0.,6.)).rgb;
    return vec4(rgb,trust);
}
