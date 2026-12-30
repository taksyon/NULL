#version 120
// The light a fast blade drags behind it: thin lines of what the steel reflects, brightest
// right behind the edge and near the point.
varying vec3 p,n,vn,vp;
varying vec4 col;      // colour in linear light; alpha: how strong at this moment
varying vec2 meshUV;   // x: 0 at the edge, 1 where the smear ends. y: 0 low on the blade, 1 the point
uniform vec3 quality;  // x is 0 in the mode without the last full-screen step
float line(float y){
    // Scratches and nicks catch the light differently all along the edge: a few bright
    // threads with hardly anything in between.
    float a=.5+.5*sin(y*61.+2.6*sin(y*13.)),b=.5+.5*sin(y*143.+3.1*sin(y*29.+1.));
    return .22+.52*a*a*a+.24*b*b*b*a;
}
void main(){
    float old=meshUV.x,y=meshUV.y;
    float fade=1.-old;
    // Gone quickly: it should be felt more than seen. The threads near the point last longest.
    float body=fade*fade*mix(fade*fade,1.,y*y*.7);
    // Right behind the edge is a thin bright rim, and the point draws one hard line.
    float rim=exp(-old*22.);
    float point=smoothstep(.90,.965,y)*(1.-smoothstep(.975,1.,y));
    // The older it is, the closer to the point: a sickle, not a fan with straight sides.
    float from=.80*sqrt(old);
    float tall=smoothstep(from,from+.85*(1.-from*.75),y)*(1.-smoothstep(.985,1.,y));
    float k=(body*.52*line(y)*tall+rim*.78*tall+fade*fade*.55*point)*col.a;
    vec3 rgb=col.rgb*k;
    gl_FragColor=vec4(quality.x>0.?rgb:pow(rgb/(1.+.55*rgb),vec3(1./2.2))*min(1.,k*2.)*.55,0.);
}
