#version 120
// Two materials in one program so that an armoured guard is a single draw call:
//   textured  skin, hair and clothes from the avatar's atlas (col.a = 0)
//   armour    flat colours with procedural wear, matching metal.frag (col.a = 1)
varying vec3 p,n,local;
varying vec2 meshUV;
varying vec4 col;
uniform sampler2D paint;   // RGB colour, A opacity.
uniform sampler2D finish;  // R roughness, G normal Y, A normal X.
uniform sampler2D wear;    // The engine's tiling grunge map.
uniform vec3 eye;
uniform vec3 torn;         // See actor.vert.
varying float slice;
uniform vec4 lantern;      // Middle of a glowing umbrella shaft, and its strength.
uniform vec3 lanternColor;
uniform vec4 dye;          // RGB clothing tint. A is where the body map ends in U.
#define CLEAN    // people carry no scorch marks (lighting.glsl)
// SHARED_LIGHT

// Tangent-space normal without stored tangents. Screen derivatives of position
// and uv give the directions in which U and V grow, as in prop.frag.
vec3 bumped(vec3 N,vec2 slope){
    vec3 dx=dFdx(p),dy=dFdy(p);
    vec2 sx=dFdx(meshUV),sy=dFdy(meshUV);
    float det=sx.x*sy.y-sy.x*sx.y;
    vec3 t=dx*sy.y-dy*sx.y;
    if(abs(det)<1.e-12 || dot(t,t)<1.e-16) return N;
    vec3 T=normalize(t-N*dot(N,t))*sign(det);
    vec3 B=normalize(cross(N,T));
    if(dot(B,(dy*sx.x-dx*sy.x)*sign(det))>0.)B=-B;
    return normalize(T*slope.x+B*slope.y+N*sqrt(max(.05,1.-dot(slope,slope))));
}

void main(){
    vec3 N=normalize(n),v=normalize(eye-p);
    vec3 rgb;
    if(dye.r<0.){
        // Somebody seen through a wall: the outline, with scan lines running down.
        float rim=1.-abs(dot(N,v));
        float scan=.75+.25*sin(p.y*110.);
        gl_FragColor=vec4(-dye.rgb*(.05+.95*rim*rim)*scan,0.);
        return;
    }
    float gone=0.;
    if(torn.x>0.){
        // Bands of the body are missing, and glow where they come off.
        float band=fract(slice*7.+sin(p.y*160.+torn.y*31.)*.08);
        if(band<torn.x*torn.x*.8)discard;
        gone=smoothstep(torn.x*torn.x*.8+.22*torn.x,torn.x*torn.x*.8,band);
    }
    if(col.a<.5){
        vec4 base=texture2D(paint,meshUV);
        if(base.a<.42)discard; // Gaps between strands on the hair cards.
        vec4 f=texture2D(finish,meshUV);
        // Hair cards are single sheets seen from both sides.
        if(dot(N,v)<0.)N=-N;
        N=bumped(N,f.ag*2.-1.);
        if(meshUV.x<dye.a)base.rgb*=dye.rgb;
        rgb=surfaceLight(p,N,v,vec4(base.rgb,1.),f.r,0.);
        // A faint edge light separates dark clothing from dark rooms.
        float edge=1.-clamp(dot(N,v),0.,1.);
        rgb+=vec3(.020,.028,.045)*edge*edge*edge*(1.-.6*room.a);
    }else{
        float peak=max(max(col.r,col.g),col.b);
        vec3 a=abs(normalize(n));
        vec2 uv=abs(local.y)>1.6?local.xz:vec2(local.x+local.z,local.y);
        vec4 grain=texture2D(wear,uv*2.7);
        vec4 scuff=texture2D(wear,uv*vec2(5.,.78));
        float brush=scuff.b-.5;
        bool glass=col.r<.05 && col.b>.14; // The visor colour from mesh.rs.
        float metal=smoothstep(.10,.31,col.r)*.8;
        float worn=smoothstep(.58,.83,grain.r+.2*brush);
        vec3 base=col.rgb*(.95+.34*(grain.a-.5)+.24*brush);
        base=mix(base,vec3(.49,.52,.53),worn*.3);
        float rough=clamp(.66-.36*metal+.26*(grain.r-.5)+.24*brush,.2,.85);
        // Glazed porcelain: warm white, spotless apart from fine cracks.
        bool china=col.r>.7 && col.r-col.b>.06;
        if(china){base=col.rgb*(.93+.07*grain.a)*(1.-.35*smoothstep(.62,.70,scuff.g));rough=.24;metal=0.;}
        else if(glass){base=col.rgb*.6;rough=.12;metal=0.;}
        else N=normalize(N+vec3(brush,grain.a-.5,grain.g-.5)*.1);
        // Thin cloth with a lamp behind it, like the inside of an umbrella.
        float lit=clamp(1.-col.a,0.,.5)*2.;
        if(lit>.01){base=mix(base,col.rgb*.10,.8);rough=.8;metal=0.;peak=0.;}
        rgb=surfaceLight(p,N,v,vec4(base,1.),rough,metal)+linearColor(col.rgb)*lit*.55;
        float fres=pow(1.-clamp(abs(dot(N,v)),0.,1.),4.);
        vec3 r=reflect(-v,N);
        // Stand-in for the reflections that small curved metal would show.
        vec3 env=mix(vec3(.035,.055,.10),vec3(.48,.60,.74),smoothstep(-.12,.64,r.y));
        rgb+=(1.-.75*room.a)*linearColor(env)*(.016+.06*metal+(glass?.45:.18)*fres)*(1.-rough);
        // Any channel this bright marks an emissive trim, as in metal.frag.
        if(peak>.94)rgb=linearColor(col.rgb)*1.8;
    }
    if(lantern.w>0.){
        // The shaft lights its owner's face and hands, but nobody else.
        vec3 to=lantern.xyz-p;
        float d=dot(to,to);
        vec3 skin=col.a<.5?linearColor(texture2D(paint,meshUV).rgb):vec3(.05);
        rgb+=skin*lanternColor*lantern.w*max(0.,.25+.75*dot(N,to)/sqrt(d))/(1.+14.*d);
    }
    rgb+=vec3(1.,.72,.34)*gone*2.2;
    gl_FragColor=vec4(outputLight(throughAir(rgb,v,length(eye-p),room.a)),1.);
}
