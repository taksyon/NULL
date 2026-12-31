#version 120
// The light a fast blade drags behind it: a bright rim right behind the edge, a hair-thin line
// from the point, two faint after-images of the steel, and hardly anything in between.
varying vec3 p,n,vn,vp;
varying vec4 col;      // colour in linear light; alpha: how strong at this moment
varying vec2 meshUV;   // x: 0 at the edge, 1 where the smear ends. y: 0 low on the blade, 1 the point
uniform vec3 quality;  // x is 0 in the mode without the last full-screen step, y 1 with LIGHTNING / SOFT
float line(float y){
    // Scratches and nicks catch the light differently all along the edge: a few bright
    // threads with hardly anything in between.
    float a=.5+.5*sin(y*61.+2.6*sin(y*13.)),b=.5+.5*sin(y*143.+3.1*sin(y*29.+1.));
    return .22+.52*a*a*a+.24*b*b*b*a;
}
// Where the edge was a moment ago, still in the eye: one thin line, `at` how long ago.
float echo(float old,float at){float d=(old-at)/clamp(fwidth(old)*2.2,.002,.03);return exp(-d*d);}
void main(){
    float old=meshUV.x,y=meshUV.y;
    float fade=1.-old;
    // Hardly there: the steel shows how thin it is. The threads near the point last longest.
    float body=fade*fade*mix(fade*fade,1.,y*y*.7);
    // Right behind the edge is a hard bright rim, and the point draws one line as fine as a hair.
    float rim=exp(-old*30.);
    float w=max(fwidth(y),.004);
    float point=smoothstep(.962-w,.975,y)*(1.-smoothstep(.985,.992+w,y));
    // The older it is, the closer to the point: a sickle, not a fan with straight sides.
    float from=.80*sqrt(old);
    float tall=smoothstep(from,from+.85*(1.-from*.75),y)*(1.-smoothstep(.985,1.,y));
    // Two after-images of the edge. Not in the mode without the last step, and not for eyes
    // that cannot take flashes (quality.y).
    float images=quality.x*(1.-quality.y)*(echo(old,.24)*.62+echo(old,.48)*.34)*smoothstep(.05,.75,y)*(1.-smoothstep(.985,1.,y));
    float k=(body*.26*line(y)*tall+rim*1.05*tall+fade*.95*point*(1.-.4*quality.y)+images)*col.a;
    // What is oldest is coldest.
    vec3 rgb=col.rgb*mix(vec3(1.),vec3(.45,.95,1.25),smoothstep(.05,.6,old))*k;
    gl_FragColor=vec4(quality.x>0.?rgb:pow(rgb/(1.+.55*rgb),vec3(1./2.2))*min(1.,k*2.)*.55,0.);
}
