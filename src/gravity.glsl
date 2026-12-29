// How Impulse bends space, and how other shock waves shake the picture.
// Part of lens.frag, fed by src/gravity.rs.
uniform vec2 ripple;    // an explosion's pressure runs over the picture: how far, how strong
uniform vec4 wellAt;    // the ball of bent space: place in the picture, metres away, size of its ring
uniform vec4 wellForce; // how much of it is black, light of the ring, suction, darkness at the edges
uniform vec4 wellWake;  // how far the lines on the ground are, their light, late copies, radius in metres
uniform vec4 wellTime;  // seconds since the cast (below 0: nothing to do), 0 without flicker
uniform vec3 wellFrom,wellHere; // where it began, and where the ball is now
// Remembered between the two steps: where red and blue look, how far this pixel is
// from the ball (1 = on the ring), its angle, and whether it is behind the ball.
vec2 wellRed,wellBlue,wellRay;
float wellFar=9.,wellBehind=0.;
// The player's own arms are drawn into the nearest part of the depth. They stay as
// they are: the hand is the one thing that holds still. 0 there, 1 everywhere else.
float wellFree(vec2 uv){return step(.124,texture2D(depthMap,uv).r);}
float wellWorld=1.;
float wellNoise(float n){return fract(sin(n*12.9898)*43758.547);}
// Beyond its edge the picture goes on as in a mirror.
vec2 wellFold(vec2 uv){return 1.-abs(1.-abs(uv));}
// Where a pixel looks in the picture.
vec2 gravityBend(vec2 uv){
    if(ripple.y>0.){
        // The front of a pressure wave: towards the middle before it, away behind.
        vec2 q=(uv-.5)*vec2(lens.x/lens.y,1.);
        float off=(length(q)-ripple.x)/.16;
        float bend=off*exp(-off*off)*ripple.y;
        fringe+=bend*.006;
        uv+=normalize(q+1e-5)*vec2(lens.y/lens.x,1.)*bend*.05;
    }
    wellRed=wellBlue=uv;
    if(wellTime.x<0.)return uv;
    wellWorld=wellFree(uv);
    if(wellWorld<.5)return uv;
    vec2 wide=vec2(lens.x/lens.y,1.);
    vec2 v=(uv-.5-wellAt.xy)*wide;
    float r=max(length(v),1.e-4);
    vec2 dir=v/r;
    wellRay=dir;
    float beat=floor(wellTime.x*26.)*wellTime.y;
    // The whole picture is drawn in, or pushed out.
    float pull=wellForce.z*exp(-r*r*2.6);
    vec3 far=vec3(r)*(1.+pull*vec3(.90,1.,.96));
    float E=wellAt.w;
    if(E>.001){
        wellFar=r/E;
        // Only what is behind the ball is bent.
        wellBehind=smoothstep(wellAt.z-.45,wellAt.z+.25,-positionAt(uv).z);
        // Light passing a heavy thing is bent by one over its distance. Inside the
        // ring this turns the picture upside down. Each colour by its own amount.
        vec3 bend=E*E*vec3(.84,1.,.94)/max(r,E*.16)*exp(-wellFar*wellFar*.045);
        far-=bend*wellBehind;
        // Close to the ring the picture tears into slices.
        float row=floor(uv.y*84.),h=wellNoise(row+beat*7.);
        float tear=step(.76,h)*(h-.88)*1.3*E*exp(-pow((wellFar-1.25)/.7,2.))*wellBehind;
        v=vec2(tear,0.);
    }else v=vec2(0.);
    vec2 mid=wellAt.xy+.5;
    wellRed=wellFold(mid+(dir*far.r+v*1.8)/wide);
    wellBlue=wellFold(mid+(dir*far.b-v)/wide);
    vec2 green=wellFold(mid+(dir*far.g+v)/wide);
    // No second pair of arms in the bent light: look past them, further along.
    vec2 off=green-uv;
    if(wellFree(wellRed)*wellFree(wellBlue)*wellFree(green)<.5){
        // The first place along the way that is not covered, a little further each time.
        float hid=1.,seen=0.;
        for(int i=0;i<6;i++){
            float t=1.15+float(i)*.4;
            if(wellFree(wellFold(uv+off*t))>.5){seen=t;break;}
            hid=t;
        }
        if(seen>0.){
            // Now exactly where the covered part ends, or its edge would show as steps.
            for(int i=0;i<5;i++){
                float t=(hid+seen)*.5;
                if(wellFree(wellFold(uv+off*t))>.5)seen=t;else hid=t;
            }
            // Go on behind that edge as in a mirror, so that nothing smears.
            green=wellFold(uv+off*(2.*seen-1.));
            if(wellFree(green)<.5)green=wellFold(uv+off*seen);
        }else green=uv;
        wellRed=wellBlue=green;
    }
    return green;
}
// The grid that space is made of, on every surface: thin lines half a metre apart,
// which lean towards the ball.
vec3 wellGrid(vec2 uv){
    vec3 at=positionAt(uv);
    vec3 p=eyeAt+at.x*eyeRight+at.y*eyeUp-at.z*eyeAhead;
    vec3 dx=dFdx(p),dy=dFdy(p);
    vec3 n=abs(cross(dx,dy));
    n/=max(1.e-9,length(n));
    // Only on what is flat and straight: floors and walls. On people the lines would
    // look like seams.
    float level=smoothstep(.90,.98,max(n.x,max(n.y,n.z)));
    float pixel=clamp(length(dx)+length(dy),.002,.09);
    if(-at.z<.3||-at.z>28.)return vec3(0.);
    float gone=length(p-wellFrom);
    // Two pulses run outwards, one behind the other.
    float a=(gone-wellWake.x)/.9,b=(gone-wellWake.x*.52)/.6;
    float lit=exp(-a*a)+.55*exp(-b*b);
    vec3 to=p-wellHere;
    float l=length(to);
    lit+=.5*exp(-l*l/(.3+2.4*wellWake.w*wellWake.w));
    p+=to/(l+.05)*wellWake.w*wellWake.w*.8/(l+.5);
    vec3 off=abs(fract(p*2.-.5)-.5)*.5;
    float thick=max(.0035,pixel*.7);
    vec3 line=exp(-off*off/(thick*thick))*(1.-smoothstep(.55,.85,n));
    float all=max(line.x,max(line.y,line.z));
    // A line thinner than a pixel is a weaker line.
    all*=min(1.,.0055/pixel+.12)*lit*level;
    vec3 tint=mix(vec3(.10,.95,.80),vec3(.95,.12,.62),smoothstep(-.6,1.1,a));
    return tint*all;
}
// Changes to the light of the scene.
vec3 gravityLight(vec2 uv,vec3 rgb){
    if(wellTime.x<0.)return rgb;
    vec3 here=texture2D(frame,uv).rgb;
    rgb.r=max(0.,rgb.r+texture2D(frame,wellRed).r-here.r);
    rgb.b=max(0.,rgb.b+texture2D(frame,wellBlue).b-here.b);
    vec2 mid=wellAt.xy+.5;
    if(wellWake.z>.01){
        // Late copies of the picture, each in its own colour. Whoever stands close by
        // keeps his shape.
        float near=smoothstep(2.2,5.5,-positionAt(uv).z);
        vec3 sum=vec3(0.),own=rgb;
        for(int i=1;i<4;i++){
            float t=float(i);
            vec2 at=mix(uv,mid,.015*t*(t+2.5));
            vec3 tint=i==1?vec3(.25,1.6,1.15):i==2?vec3(.45,1.5,.45):vec3(1.9,.35,1.35);
            sum+=mix(own,texture2D(frame,at).rgb,wellFree(at))*tint;
        }
        float d=length((gl_FragCoord.xy/lens.xy-mid)*vec2(lens.x/lens.y,1.));
        rgb=mix(rgb,(rgb+sum)*.27,wellWake.z*.75*wellWorld*near*smoothstep(.03,.35,d));
    }
    if(wellWake.y>.01)rgb+=wellGrid(uv)*wellWake.y*wellWorld*.16;
    // The light at the edges is drawn away and turns red.
    float edge=length(gl_FragCoord.xy/lens.xy-.5);
    rgb*=mix(vec3(1.),vec3(.62,.30,.26),wellForce.w*smoothstep(.12,.72,edge));
    if(wellAt.w>.001){
        // Nothing comes back out of the black middle. Light that just escapes it
        // runs around its edge.
        float x=wellFar,core=wellForce.x,soft=.0013/wellAt.w+.010;
        rgb*=mix(1.,smoothstep(core-soft,core+soft,x)*(.55+.45*smoothstep(core,1.5,x)),wellBehind);
        float turn=wellTime.x*19.*wellTime.y+.8;
        float spin=.62+.38*dot(wellRay,vec2(cos(turn),sin(turn)));
        vec3 e=(x-core-soft*vec3(1.2,1.9,2.2))/(soft*.9);
        vec3 ring=exp(-e*e)*vec3(1.,.93,1.1);
        vec3 o=(x-vec3(.975,1.,1.012))/(soft*.8);
        ring+=exp(-o*o)*vec3(.55,.8,.95)*.55*(1.-core);
        // A soft shine around it, cold outside and pink inside.
        ring+=vec3(.03,.20,.19)*.13*exp(-abs(x-1.)*4.);
        rgb+=ring*spin*spin*wellForce.y*wellBehind;
    }
    return rgb;
}
