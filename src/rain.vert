#version 120
// Falling rain (downpour.rs). A drop is a corner of a box of air that travels with the
// camera: whatever leaves it on one side comes back on the other. Its light is worked out
// here, at both ends of the streak.
#define LAMPS 14
uniform vec3 eye,weather;       // weather.x: clock, y: how many times closer the lens in the mask shows it
uniform float sharp;            // pixels of the picture for one metre, one metre away
uniform vec4 lampAt[LAMPS];     // place and reach
uniform vec4 lampTint[LAMPS];   // brightness. w: 1 if its shade keeps the light below it
uniform vec3 lampLow[LAMPS],lampHigh[LAMPS];
uniform vec3 right,up;          // of the camera
varying vec3 p;
varying vec2 q;
varying vec4 light;             // w: how much of it is there
varying float kind;
// The halos of the city, as in cityair.glsl.
#define GLOWS 14
uniform vec4 glowAt[GLOWS],glowTint[GLOWS];
// SHARED_HAZE

// A drop is a lens. It hardly shines to the side, but whoever has it between their eyes and a
// lamp sees that lamp in it. `plain`: the share that goes everywhere.
vec3 caught(vec3 at,vec3 to,float plain){
    vec3 sum=vec3(0.);
    for(int i=0;i<LAMPS;i++){
        float reach=lampAt[i].w;
        if(reach<=0.)break;
        if(any(lessThan(at,lampLow[i]))||any(greaterThan(at,lampHigh[i])))continue;
        vec3 w=at-lampAt[i].xyz;
        float d2=dot(w,w);
        float fade=clamp(1.-d2*d2/(reach*reach*reach*reach),0.,1.);
        float strength=fade*fade/(1.+.32*d2);
        float ahead=max(dot(w,to),0.)*inversesqrt(max(d2,1e-4));
        if(lampTint[i].w>.5)strength*=smoothstep(.02,.45,-w.y*inversesqrt(max(d2,1e-4)));
        sum+=lampTint[i].rgb*strength*(plain+(1.-plain)*pow(ahead,5.));
    }
    // The big screens and signs of the city shine from further away.
    for(int i=0;i<GLOWS;i++){
        vec3 w=at-glowAt[i].xyz;
        float ahead=max(dot(normalize(w),to),0.);
        sum+=glowTint[i].rgb*pow(ahead,14.)*.055*exp(-length(w)*.012);
    }
    return sum;
}
// Is a place out of the picture, by more than `room` metres?
bool outside(vec3 w,float room){
    vec4 c=gl_ModelViewProjectionMatrix*vec4(eye+w,1.);
    vec2 slack=vec2(room)*vec2(length(vec3(gl_ModelViewProjectionMatrix[0].x,gl_ModelViewProjectionMatrix[1].x,gl_ModelViewProjectionMatrix[2].x)),
        length(vec3(gl_ModelViewProjectionMatrix[0].y,gl_ModelViewProjectionMatrix[1].y,gl_ModelViewProjectionMatrix[2].y)));
    return c.w<-room||any(greaterThan(abs(c.xy),c.ww+slack));
}
void main(){
    vec4 tag=gl_MultiTexCoord0;
    vec3 seed=gl_Vertex.xyz;
    float t=weather.x,luck=tag.y;
    kind=tag.x;
    q=gl_Normal.xy;
    vec3 to;
    if(kind<1.5){
        bool near_=kind<.5;
        vec3 box=near_?vec3(13.,10.,13.):vec3(48.,30.,48.);
        // Gusts take hold of all of them alike.
        float gust=.5+.5*sin(t*.37)*sin(t*.23+1.);
        vec3 speed=vec3(.7+.5*luck,-8.2-2.4*fract(luck*7.),-.35-.3*fract(luck*13.));
        vec3 at=eye+mod(seed*box+speed*t-eye,box)-.5*box;
        // Three quarters of them fall where nobody looks.
        if(outside(at-eye,1.)){gl_Position=vec4(0.,0.,-9.,1.);return;}
        speed+=vec3(1.1,0.,-.5)*gust;       // only the slant: the way itself has to stay steady
        // As long as a drop falls while the shutter is open.
        vec3 along=speed*(near_?.020:.028)*(.7+.6*fract(luck*29.));
        to=eye-at;
        float far=length(to);
        to/=far;
        vec3 side=normalize(cross(along,to));
        // Thinner than a pixel it would break up into dots. So it stays a pixel wide and gets
        // that much fainter instead.
        float wide=(near_?.0010:.0026)*(.6+.8*fract(luck*17.)),least=.55*far/sharp;
        float thin=min(wide/least,1.);
        p=at+along*(q.y*.5)+side*q.x*max(wide,least);
        // Right in front of the eyes it would be a bar across the picture, and at the walls
        // of the box it must not blink in and out.
        vec3 edge=abs(at-eye)/(.5*box);
        // Through the lens in the mask a drop at arm's length would be as wide as a wall. What is
        // so close is out of focus there and is left away, up to where it looks like the nearest
        // drops do to the naked eye. That is farther than the inner box reaches at high power.
        float lens=weather.y;
        float from=near_?.35*lens*lens:4.+2.2*(lens-1.),full=near_?1.1*lens*lens:8.+2.*(lens-1.);
        float there=smoothstep(from,full,far)*smoothstep(1.,.80,max(edge.x,max(edge.y,edge.z)));
        light.w=thin*there;
        vec3 d=-to;
        light.rgb=caught(p,to,.035)+nightAir(vec3(d.x,max(d.y,0.),d.z))*1.1+stormLight()*.35;
        // Right in front of a lamp they would burn like wires.
        light.rgb/=1.+.22*max(light.r,max(light.g,light.b));
    }else{
        // Where a drop has just hit something: a small crown for the twelfth of a second.
        // seed: the place, right on the surface.
        float every=.45+.9*luck,turn=t/every+luck*7.,age=fract(turn)*every/.11;
        if(age>1.||outside(seed-eye,.3)){gl_Position=vec4(0.,0.,-9.,1.);return;}
        float far=length(eye-seed);
        float r=(.030+.030*fract(luck*31.))*step(age,1.)*step(far,14.);
        float n=floor(turn);
        vec3 at=seed+vec3(fract(sin(n*12.9+luck*78.)*4375.)-.5,0.,fract(sin(n*39.3+luck*11.)*2473.)-.5)*.10;
        to=(eye-at)/far;
        r=max(r,step(1e-5,r)*1.3*far/sharp);
        p=at+right*q.x*r+vec3(0.,1.,0.)*(q.y*.5+.5)*r*1.3+to*.01;
        q.y=q.y*.5+.5;
        light.w=smoothstep(14.,9.,far)*(1.-age*.6)*step(age,1.);
        light.rgb=caught(at+vec3(0.,.05,0.),to,.16)+nightAir(vec3(-to.x,0.,-to.z))*.8+stormLight()*.25;
        kind=2.+clamp(age,0.,.99);
    }
    gl_Position=gl_ModelViewProjectionMatrix*vec4(p,1.);
}
