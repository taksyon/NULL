#version 120
// Cars, trains, birds and drones as dark shapes, and in a second pass their light: lamps,
// beams in the rain, trails on the wet road, and steam (traffic.rs).
varying vec3 p,n;
varying vec4 col;
varying vec3 more;
uniform vec3 eye,weather,quality;
uniform float air;
uniform sampler2D wear;
// SHARED_HAZE
// CITY_AIR
void finish(vec3 rgb,float cover){
    // On LOW no passes at the end turn light into display colours. What is only added to a
    // dark picture has to be what it adds there, or every beam would be a bar of light.
    if(quality.x<=0.)rgb=air>.5?pow(rgb/(1.+.55*rgb)+.03,vec3(1./2.2))-.203:pow(rgb/(1.+.55*rgb),vec3(1./2.2));
    gl_FragColor=vec4(rgb,cover);
}
void main(){
    vec3 v=eye-p;
    float dist=length(v);
    v/=dist;
    float through=clearAt(dist);
    if(air<.5){
        if(col.a<.02)discard;
        vec3 N=normalize(n);
        // Paint that has not been washed for years, lit by the streets from below and by
        // whatever hangs over them.
        vec3 light=vec3(.040,.034,.040)*(.7+.3*N.y)+streets.rgb*1.6*exp(-(p.y-streets.w)/16.)*(1.-N.y);
        vec3 rgb=col.rgb*light;
        vec3 r=reflect(-v,N);
        float fres=.05+.75*pow(1.-max(dot(N,v),0.),3.);
        rgb+=nightAir(vec3(r.x,abs(r.y),r.z))*fres*1.7;
        if(more.x>.5&&more.x<1.5)rgb=rgb*.4+vec3(.030,.020,.011)*step(.45,fract(more.y*23.));      // panes, sometimes with light behind them
        if(more.x>1.5&&more.x<2.5)rgb=col.rgb;      // tail lights, signs on roofs, windows of a train
        finish(rgb*through+airAlong(eye,-v,dist),1.);
        return;
    }
    vec2 q=more.yz;
    if(more.x>4.5){                 // steam
        float r=dot(q,q);
        if(r>1.)discard;
        vec2 st=q*.16+vec2(n.x*7.,n.x*3.+n.y*.05);
        float cloud=texture2D(wear,st).r*.65+texture2D(wear,st*2.7).r*.35;
        float thick=(1.-r)*smoothstep(.28,.72,cloud+.22*(1.-r))*col.a;
        finish(col.rgb*thick*through*(.75+.5*cloud),quality.x>0.?thick*.42:0.);
        return;
    }
    if(more.x>.5&&more.x<1.5){      // a beam
        float along=q.x,edge=abs(dot(normalize(n),v));
        float rain=.72+.56*texture2D(wear,vec2(p.x*.09+p.z*.11,p.y*.05+weather.x*.55)).g;
        // Thick in the middle, nothing at the rim, and spent long before it ends.
        float glow=edge*edge*edge*pow(1.-along,3.)*smoothstep(0.,.05,along)*rain;
        finish(col.rgb*glow*through*col.a,0.);
        return;
    }
    if(more.x>1.5&&more.x<2.5){     // its trail on the road
        float x=max(1.-abs(q.x),0.),y=q.y*.5+.5;
        float ripple=.45+1.1*texture2D(wear,p.xz*.21).g;
        finish(col.rgb*x*x*smoothstep(0.,.12,y)*(1.-y)*(1.-y)*ripple*through*col.a,0.);
        return;
    }
    if(more.x>2.5&&more.x<3.5){     // a lamp in wet ground, broken up where it is only damp
        if(p.x<n.x||p.x>n.y||p.z<n.z||p.z>col.a)discard;
        float x=max(1.-dot(q,q),0.);
        float pool=smoothstep(.34,.62,texture2D(wear,p.xz*.075).r+.22*(texture2D(wear,p.xz*.62).g-.5));
        finish(col.rgb*x*x*(.18+.95*pool)*through,0.);
        return;
    }
    float r=dot(q,q);
    if(r>1.)discard;
    float glow=exp(-r*22.)+.09*(1.-r)*(1.-r)/(.12+r);
    finish(col.rgb*glow*through*col.a,0.);
}
