#version 120
// Night sky over the city: low clouds, lit from below by the streets.
varying vec3 p,n;
uniform vec3 eye,weather;
uniform sampler2D wear;     // tiling noise
// SHARED_HAZE
// The bolt itself, a crooked line from the clouds down behind the towers.
vec3 bolt(vec3 d){
    float power=gl_LightSource[7].specular.w,seed=gl_LightSource[7].diffuse.a;
    vec3 side=stormSide();
    vec2 to=normalize(side.xz);
    float ahead=dot(d.xz,to);
    if(power<=0.||ahead<.2)return vec3(0.);
    float x=dot(d.xz,vec2(-to.y,to.x))/ahead,e=d.y/ahead;
    // Its wander: wide bends with small kinks in them.
    #define WANDER(e,s) ((texture2D(wear,vec2((e)*.41+(s),(s)*3.7),1.).r-.5)*.34 \
        +(texture2D(wear,vec2((e)*1.9+(s)*2.3,(s)*5.1),1.).g-.5)*.10)
    float top=1.05+.4*seed;
    float line=x-WANDER(e,seed)+WANDER(top,seed);
    float far=abs(line);
    float shape=smoothstep(.0045,.0010,far)*2.2+.0009/(far+.0035);
    // A branch leaves it on the way down and dies out.
    float fork=.20+.22*fract(seed*7.3);
    float lower=fork-e;
    float twig=abs(line-lower*(fract(seed*3.1)>.5?.55:-.55)-WANDER(e,seed+.31)+WANDER(fork,seed+.31));
    shape+=step(0.,lower)*smoothstep(.22,.0,lower)*(smoothstep(.0030,.0006,twig)*1.1+.0004/(twig+.0035));
    shape*=smoothstep(top,top-.12,e)*smoothstep(-.35,-.15,e);
    return vec3(.72,.80,1.)*shape*power;
}
void main(){
    vec3 d=normalize(p-eye);
    float up=max(d.y,0.);
    // The last number of each lookup asks for a blurry copy: clouds have no grit.
    // Clouds are a flat layer, so they crowd together towards the horizon.
    vec2 st=d.xz/(up+.16);
    float t=weather.x*.004;
    float c=texture2D(wear,st*.035+vec2(t,t*.4),3.).r*.55
        +texture2D(wear,st*.09+vec2(-t*.7,t),3.5+1.2/(up+.3)).g*.3
        +texture2D(wear,st*.23+vec2(t,-t),4.+2./(up+.3)).b*.15;
    c=smoothstep(.32,.78,c);
    vec3 rgb=nightAir(d);
    // Their undersides catch the glow of the district they hang over.
    rgb+=rgb*c*1.3*(1.-.6*up);
    // Lightning lights the clouds from inside, most of all around the bolt.
    float from=stormFrom(d);
    rgb+=stormLight()*from*from*(.10+.90*c*c)*1.7*smoothstep(-.1,.15,d.y);
    rgb+=bolt(d);
    // On LOW no passes at the end turn light into display colours, so it happens here,
    // with the curve of outputLight in lighting.glsl.
    if(weather.y>.5)rgb=pow(max(rgb,vec3(0.))/(1.+.55*rgb),vec3(1./2.2));
    gl_FragColor=vec4(rgb,1.);
}
