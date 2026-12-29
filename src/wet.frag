#version 120
#extension GL_EXT_texture_array : require
#define BAKED
// SHARED_LIGHT
varying vec3 p,n;
varying vec4 col;
varying vec2 spot;
uniform vec3 eye,screen,weather;
uniform sampler2D wear,mirror,asphalt;
uniform sampler2D roadColor,roadSurface,wallColor,wallSurface,steelColor,steelSurface;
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
    bool ground=abs(p.y)<.001&&N.y>.99;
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
    vec2 ripple=vec2(0.);
    vec2 stone=vec2(0.);
    float water=0.;
    float metallic=0.;
    if(dist<40.){
        float bolt=line(length(edge-vec2(.061))-.012,.004);
        base*=patina*(1.-seam*.74-bolt*.67+rim*.36);
        base+=vec3(.12,.05,.014)*stain*max(0.,drip+.16);
        base*=.89+hash(floor(uv/tile))*.22;
        if(ground){
            vec4 aggregate=texture2D(asphalt,uv*.5);
            vec4 coarse=texture2D(asphalt,uv*.123+vec2(.31,.76));
            float road=abs(p.x);
            float rut=1.-smoothstep(.085,.25,abs(road-.96+.07*drip+.04*sin(p.z*.89)));
            float relief=.55*tex.r+.32*texture2D(wear,uv*.069).r+.13*coarse.b;
            // Water collects in low spots and wheel tracks. Grain breaks up
            // the shoreline, while most of the road retains its normal map.
            float basin=relief-.047*rut+.045*(aggregate.b-.5);
            water=1.-smoothstep(.401,.501,basin);
            stone=(aggregate.rg-.5)*.55+(coarse.rg-.5)*.25;
            float grit=.64*aggregate.b+.36*coarse.b;
            base=vec3(.175,.195,.224)*(.49+grit)*(.78+.46*tex.r);
            if(imported){
                vec4 albedo=texture2D(roadColor,uv/3.);
                vec4 surface=texture2D(roadSurface,uv/3.);
                base=albedo.rgb*vec3(.67,.77,.92)*mix(.45,1.,albedo.a)*(.62+.68*grit);
                stone=stone*.52+vec2(1.,-1.)*(surface.xy-.5)*.64;
                aggregate.a=surface.b;
                grit=mix(grit,albedo.a,.18);
            }
            base*=1.-.14*rut-.20*water;
            // One expanding impact per cell, fading before it reaches a boundary.
            vec2 cell=uv*1.8;
            float seed=hash(floor(cell));
            float age=fract(weather.x*1.7+seed);
            vec2 offset=fract(cell)-.5+vec2(seed-.5,fract(seed*17.)-.5)*.24;
            float radius=length(offset);
            float wave=(radius-age*.36)*68.;
            float pulse=sin(wave)*max(0.,1.-abs(wave)*.18);
            ripple=offset/max(.01,radius)*pulse*age*(1.-age)*water;
            rough=mix(.46+.44*aggregate.a,.18,water);
            float divider=line(road-3.27,.052)+line(road-3.46,.018);
            float stripe=line(road-3.9,.26)*step(.58,fract(uv.y*1.25+uv.x*1.25));
            base=mix(base,vec3(.74,.45,.14),clamp(divider+stripe,0.,1.)*smoothstep(.24,.51,grit+.33*fleck+.4*mottling));
            base*=.92;
            float gutter=line(road-4.4,.17);
            base*=1.-gutter*(.35+.45*step(.34,fract(p.z*10.)));
        }
        vec2 bump=(micro.ga-.5)*.09+(tex.ba-.5)*.095;
        if(ground)bump=mix(stone,bump*.24+stone*.12,water)+ripple*.28;
        if(flatFace)N=normalize(N+vec3(bump.x,0.,bump.y));
        else N=normalize(N+vec3(bump.x,bump.y,bump.x));
    }
    if(imported && !ground && col.a<.75){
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
    vec3 r=reflect(-v,N);
    float fres=pow(1.-clamp(abs(dot(N,v)),0.,1.),3.);
    vec3 rgb=surfaceLight(p,N,v,vec4(base,1.),rough,metallic);
    if(ground&&screen.z>.5){
        // Rough asphalt scatters reflected light. Keep distinct silhouettes
        // in puddles, strongest at grazing angles, with a softer vertical lobe.
        float grazing=pow(1.-clamp(v.y,0.,1.),4.);
        float amount=mix(.023+.085*grazing,.21+.32*grazing,water);
        vec2 at=gl_FragCoord.xy/screen.xy+N.xz*vec2(.045,.135);
        vec2 spread=vec2(.009,.032)*rough*rough;
        at+=(tex.ga-.5)*spread;
        vec3 pool=texture2D(mirror,at).rgb*.34;
        pool+=texture2D(mirror,at+spread).rgb*.165;
        pool+=texture2D(mirror,at-spread).rgb*.165;
        spread.x=-spread.x;
        pool+=texture2D(mirror,at+spread).rgb*.165;
        pool+=texture2D(mirror,at-spread).rgb*.165;
        rgb=mix(rgb,linearColor(pool),amount);
    }
    if(glow)rgb=linearColor(col.rgb)*1.35;
    gl_FragColor=vec4(outputLight(throughAir(rgb,v,dist,0.)),1.);
}
