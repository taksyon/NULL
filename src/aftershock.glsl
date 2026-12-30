// What stays behind after a Glitch: for a blink something in the world is wrong, away
// from where the player aims. Part of nightmare.glsl. Rift::slip in rift.rs says when,
// nightmare.rs finds the person or the sign it happens to.
uniform vec4 riftSlip;      // x: what (0 a block, 1 sky, 2 lamps, 3 a person, 4 a sign),
                            // y: how strongly, z: a number of its own 0..1,
                            // w: letters of the wrong word
uniform vec4 riftSpot;      // middle of the sign, or the feet of the person. w: half height
uniform vec4 riftAlong;     // to the right along the sign. w: half its width
uniform vec3 riftTint;      // its colour

vec3 nmAfter(vec2 uv,vec3 shown){
    float kind=riftSlip.x,power=riftSlip.y;
    if(kind<-.5||power<=0.)return shown;
    vec2 off=(uv-.5)*NM_WIDE;
    // The middle belongs to the player.
    // A sign was chosen because it hangs far enough from it.
    power*=kind>3.5?smoothstep(.03,.06,length(off)):smoothstep(.10,.17,length(off));
    if(power<=0.||texture2D(depthMap,uv).r<.12)return shown;
    vec3 at=positionAt(uv);
    float far=length(at);
    vec3 p=eyeAt+at.x*eyeRight+at.y*eyeUp-at.z*eyeAhead;
    float rows=step(.5,fract(gl_FragCoord.y*110./lens.y));
    if(kind<.5||kind>1.5&&kind<2.5){
        if(far>90.)return shown;
        // Blocks of the world, 1.2 m wide, a little larger far away. One in fifty is wrong.
        float mesh=1.2*exp2(floor(far/14.));
        mesh=min(mesh,9.6);
        vec3 cell=floor(p/mesh+.013),in1=abs(fract(p/mesh+.013)-.5);
        float luck=fract(sin(dot(cell,vec3(12.99,78.23,37.72))+riftSlip.z*91.)*4375.5);
        if(kind<.5){
            if(luck<.965)return shown;
            // It still shows the place that was left, or what it is made of.
            vec3 late=luck>.982?texture2D(riftOld,uv).rgb*vec3(.55,1.05,1.1):nmWorld(uv,shown);
            return mix(shown,late*(.7+.3*rows)+vec3(.0,.05,.05),power);
        }
        // Lamps: their light falls apart into lines, and the colours into two. A wall right
        // below a lamp is not bright enough for that.
        float lit=nmBright(shown);
        if(luck<.45||lit<.58)return shown;
        vec3 c=vec3(shown.r*1.05,shown.g*.72,shown.b*1.05)*(.22+.95*rows);
        return mix(shown,c,power*smoothstep(.58,.70,lit));
    }
    if(kind<1.5){
        // The sky is only a picture, too, and so are the towers in front of it. A few
        // fields of it are late.
        if(far<70.)return shown;
        vec3 d=p-eyeAt;
        vec2 field=vec2(atan(d.x,d.z)*9.,d.y/far*14.),cell=floor(field);
        float luck=fract(sin(dot(cell,vec2(12.99,78.23))+riftSlip.z*57.)*4375.5);
        if(luck<.90)return shown;
        vec2 dots=fract(field*vec2(14.,14.)),k=floor(field*14.);
        float digit=nmLetter(floor(fract(sin(dot(k,vec2(39.3,11.1)))*437.5)*10.),dots*1.3-.15);
        vec3 c=luck>.95?vec3(.0,.02,.03)+vec3(.12,.55,.60)*digit*.6:shown.brg*(.5+.9*rows);
        return mix(shown,c,power);
    }
    if(kind<3.5){
        // Somebody is nothing but wire.
        vec3 d=p-riftSpot.xyz;
        if(length(d.xz)>.62||d.y<.03||d.y>riftSpot.w*2.+.15)return shown;
        vec3 c=nmWire(uv,shown*.2);
        vec2 cell=floor(vec2(dot(d,eyeRight),d.y)*26.);
        c+=vec3(.05,.55,.60)*nmLetter(floor(nmHash(cell)*10.),fract(vec2(dot(d,eyeRight),d.y)*26.)*1.3-.15)*.55;
        return mix(shown,c,power);
    }
    // A sign says something else. The wall behind the tubes goes dark first.
    vec3 d=p-riftSpot.xyz,out2=cross(riftAlong.xyz,vec3(0.,1.,0.));
    // Follow the line of sight to the plane of the sign: tubes stand in front of the wall.
    vec3 ray=normalize(p-eyeAt);
    float down=dot(ray,out2);
    if(abs(down)<.02)return shown;
    float t=dot(riftSpot.xyz-eyeAt,out2)/down;
    if(t<=0.||t>far+.6)return shown;
    d=eyeAt+ray*t-riftSpot.xyz;
    vec2 s=vec2(dot(d,riftAlong.xyz)/riftAlong.w,d.y/riftSpot.w);
    if(abs(s.x)>1.12||abs(s.y)>1.25)return shown;
    // The tubes are switched off: what was bright is only just there, the wall stays.
    float edge=smoothstep(1.12,1.,abs(s.x))*smoothstep(1.25,1.1,abs(s.y)),l=nmBright(shown);
    vec3 c=mix(shown,vec3(l),.55*smoothstep(.06,.25,l))*min(1.,.085/max(l,.001));
    // The letters are as high as the sign, or as wide as it lets them be. Few letters on
    // a long sign stand further apart.
    float high=min(riftSpot.w*1.75,riftAlong.w*2.7/riftSlip.w),wide=clamp(riftAlong.w*2./riftSlip.w,high*.62,high*1.05);
    vec2 f=vec2(s.x*riftAlong.w/wide+.5*riftSlip.w,d.y/high+.5);
    f.x+=.16*step(.8,nmHash(vec2(floor(s.y*7.),riftSlip.z*50.)));
    if(f.x>=0.&&f.x<riftSlip.w){
        // Each letter leaves the last sixth of its field free. Around the ink lies a glow.
        vec2 in1=vec2(fract(f.x)*wide/(high*.80)-.5*(wide/(high*.80)-1.),f.y);
        float i=floor(f.x),ink=nmSheet(riftSize.w,i,in1),soft=0.;
        for(int k=0;k<8;k++){
            float a=float(k)*.7853982;
            soft+=nmSheet(riftSize.w,i,in1+vec2(cos(a),sin(a))*(mod(float(k),2.)<.5?.07:.13));
        }
        c+=mix(riftTint,vec3(1.),.45*ink)*(ink*(.65+.40*rows)+soft*.050);
    }
    c+=riftTint*.05*exp(-2.*dot(s,s));
    return mix(shown,c,power*edge);
}
