#version 120
// The light a fast blade drags behind it: thin lines of what the steel reflects, brightest
// right behind the edge and near the point.
varying vec3 p,n,vn,vp;
varying vec4 col;      // colour in linear light; alpha: how strong at this moment
varying vec2 meshUV;   // x: 0 at the edge, 1 where the smear ends. y: 0 low on the blade, 1 the point
uniform vec3 quality;  // x is 0 in the mode without the last full-screen step
float line(float y){
    // Scratches and nicks catch the light differently all along the edge.
    return .62+.15*sin(y*53.+2.6*sin(y*11.))+.16*sin(y*17.+1.3);
}
void main(){
    float old=meshUV.x,y=meshUV.y;
    float fade=1.-old;
    // Gone quickly: it should be felt more than seen.
    fade*=fade*fade;
    // Right behind the edge is a thin bright rim.
    float rim=exp(-old*18.);
    float tall=smoothstep(0.,.55,y)*(1.-smoothstep(.965,1.,y));
    float k=(fade*.30*line(y)+rim*.62)*tall*col.a;
    vec3 rgb=col.rgb*k;
    gl_FragColor=vec4(quality.x>0.?rgb:pow(rgb/(1.+.55*rgb),vec3(1./2.2))*min(1.,k*2.)*.55,0.);
}
