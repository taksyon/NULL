#version 120
// The door of the vault, and everything the game draws freshly in each picture out of plain
// boxes and lights. The ground of the streets has road.frag.
#extension GL_EXT_texture_array : require
#define BAKED
// SHARED_LIGHT
varying vec3 p,n;
varying vec4 col;
varying vec2 spot;
uniform vec3 eye,weather;
uniform sampler2D wear;
uniform sampler2D wallColor,wallSurface,steelColor,steelSurface;
uniform bool imported;
float hash(vec2 q){vec3 t=fract(vec3(q.xyx)*.1031);t+=dot(t,t.yzx+33.33);return fract((t.x+t.y)*t.z);}
float line(float d,float width){return 1.-smoothstep(width,width+max(.001,fwidth(d)),abs(d));}
void main(){
    lookUp(spot);
    vec3 v=eye-p;
    float dist=length(v);
    v=normalize(v);
    vec3 N=normalize(n);
    bool flatFace=abs(N.y)>.94;
    vec2 uv=flatFace?p.xz:vec2(abs(N.x)>.6?p.z:p.x,p.y);
    vec4 tex=texture2D(wear,uv*.21);
    vec4 micro=texture2D(wear,uv*.69);
    vec3 base=col.rgb;
    bool glow=max(max(base.r,base.g),base.b)>.9;
    vec2 tile=flatFace?vec2(1.5,3.):vec2(1.,2.6);
    vec2 panel=abs(fract(uv/tile)-.5)*tile;
    vec2 edge=tile*.5-panel;
    float gap=min(edge.x,edge.y);
    float seam=line(gap,.009);
    float rim=line(gap-.021,.005);
    float fleck=tex.g-.5;
    float mottling=tex.r-.5;
    float drip=flatFace?0.:tex.b-.5;
    float stain=smoothstep(.32,.71,tex.r+.23*drip);
    float rough=clamp(.44+1.2*mottling+fleck*.2,.1,.95);
    float patina=.92+.29*fleck+.71*mottling+.36*drip;
    float metallic=0.;
    if(dist<40.){
        float bolt=line(length(edge-vec2(.061))-.012,.004);
        base*=patina*(1.-seam*.74-bolt*.67+rim*.36);
        base+=vec3(.12,.05,.014)*stain*max(0.,drip+.16);
        base*=.89+hash(floor(uv/tile))*.22;
        vec2 bump=(micro.ga-.5)*.09+(tex.ba-.5)*.095;
        if(flatFace)N=normalize(N+vec3(bump.x,0.,bump.y));
        else N=normalize(N+vec3(bump.x,bump.y,bump.x));
    }
    if(imported && col.a<.75){
        // Top-down image rows. T and B follow the OpenGL normal map's +X and +Y.
        vec3 T=flatFace?vec3(1.,0.,0.):vec3(n.z,0.,-n.x);
        vec3 B=cross(n,T);
        vec2 st=vec2(dot(p,T),-dot(p,B));
        bool slab=col.a<.375 && n.y<.9;
        vec4 paint,finish;
        if(slab){
            paint=texture2D(wallColor,st/8.);
            finish=texture2D(wallSurface,st/8.);
            base=paint.rgb*vec3(.47,.61,.82)*(.88+.36*mottling+.24*drip);
            base*=.65+.35*smoothstep(0.,.62,p.y);
        }else{
            paint=texture2D(steelColor,st/2.5);
            finish=texture2D(steelSurface,st/2.5);
            base=mix(base,paint.rgb*vec3(1.38,1.23,1.24),.79);
            base*=1.-seam*.54+rim*.26;
        }
        base*=mix(.32,1.,paint.a);
        metallic=finish.a;
        rough=clamp(finish.b*(flatFace?.65:.94),.12,.94);
        vec2 xy=finish.rg*2.-1.;
        N=normalize(T*xy.x+B*xy.y+n*sqrt(max(.01,1.-dot(xy,xy))));
    }
    vec3 rgb=surfaceLight(p,N,v,vec4(base,1.),rough,metallic);
    if(glow)rgb=linearColor(col.rgb)*1.35;
    gl_FragColor=vec4(outputLight(throughAir(rgb,v,dist,0.)),1.);
}
