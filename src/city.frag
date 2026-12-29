#version 120
#extension GL_EXT_texture_array : require
// The towers around the platform, the bridges to them, billboards and traffic.
// None of this is close enough to need the full lighting of lighting.glsl.
varying vec3 p,n;
varying vec4 col;
varying vec4 tag;
uniform vec3 eye,weather,quality;
uniform sampler2D wear;             // tiling grunge
uniform sampler2DArray paints;      // the materials of the interiors
uniform vec4 looks[12];             // see hall.frag
uniform sampler2DArray fronts;      // photographed fronts: colour, roughness
uniform sampler2DArray windows;     // light coming out of their windows
uniform vec4 pattern[8];            // metres per repeat, columns, storeys, brightness
// SHARED_HAZE
vec3 linearColor(vec3 c){return pow(max(c,vec3(0.)),vec3(2.2));}
float hash(vec2 q){vec3 t=fract(vec3(q.xyx)*.1031);t+=dot(t,t.yzx+33.33);return fract((t.x+t.y)*t.z);}
float line(float d,float w){return 1.-smoothstep(w,w+max(.0015,fwidth(d)),abs(d));}

// Light on a dull surface out there: a little sky, the moon behind clouds, the
// neon of the platform, and the lamps of the streets far below.
vec3 lightAt(vec3 N){
    vec3 sum=vec3(.034,.042,.066)*(.62+.38*N.y);
    sum+=vec3(.060,.075,.11)*max(dot(N,normalize(vec3(.45,.92,.38))),0.);
    vec2 off=max(abs(p.xz-vec2(.5,-24.))-vec2(30.5,48.),0.);
    float near=exp(-length(off)*.045)*exp(-abs(p.y-4.)*.055);
    sum+=near*mix(vec3(.23,.040,.085),vec3(.030,.12,.17),smoothstep(-34.,34.,p.x));
    sum+=stormLight()*(.16+1.9*max(dot(N,stormSide()),0.)+.14*N.y);
    sum+=vec3(.16,.070,.032)*smoothstep(-8.,-80.,p.y)*(.7-.3*N.y);
    return sum;
}

// An eye that watches the street, drawn in light points.
vec3 watching(vec2 uv,vec3 tint){
    vec2 q=(uv-.5)*vec2(1.,1.5)-vec2(0.,.16);
    float t=weather.x;
    // It blinks now and then, and its gaze wanders.
    float blink=smoothstep(.0,.09,abs(fract(t*.13)-.5)*2./.9);
    float lid=.21*(1.-q.x*q.x/.16)*blink;
    float open=smoothstep(lid+.008,lid-.008,abs(q.y))*step(abs(q.x),.4);
    vec2 gaze=vec2(sin(t*.31)+sin(t*.83)*.4,sin(t*.23)*.35)*.055;
    float r=length(q-gaze),turn=atan(q.y-gaze.y,q.x-gaze.x);
    float iris=smoothstep(.165,.155,r)*smoothstep(.055,.065,r);
    float rays=.55+.45*texture2D(wear,vec2(turn*.16,r*.6+t*.01)).g;
    vec3 rgb=tint*iris*rays*1.5+tint*line(r-.16,.004)*.8;
    rgb+=vec3(.9)*smoothstep(.022,.012,length(q-gaze-vec2(.05,.055)));
    rgb=rgb*open+tint*.10*open;
    rgb+=tint*line(abs(q.y)-lid,.006)*step(abs(q.x),.4)*1.2;
    // Rings around it, like a target.
    float outer=length(q);
    rgb+=tint*.35*(line(outer-.45,.003)+line(outer-.47,.006)*step(.3,fract(turn*3.8+t*.06)));
    return rgb;
}
// Somebody's memories played back: a pulse of traces.
vec3 traces(vec2 uv,vec3 tint){
    float t=weather.x*.35,sum=0.;
    for(int i=0;i<5;i++){
        float k=float(i);
        float y=.30+.13*k+.05*sin(uv.x*(9.+k*3.)+t*(3.+k))*sin(uv.x*3.1+t+k)*(1.4-abs(uv.x-.5)*2.4);
        sum+=line(uv.y-y,.0035)*(.5+.5*sin(uv.x*6.-t*5.+k));
    }
    return tint*sum*1.6+tint*.05*(1.-abs(uv.y-.5)*2.);
}
// Slow colour bands with a figure walking through them.
vec3 bands(vec2 uv,vec3 tint){
    float t=weather.x;
    float w=texture2D(wear,vec2(uv.x*.12+t*.004,uv.y*.35-t*.012)).r;
    vec3 rgb=mix(tint,tint.brg,smoothstep(.35,.65,w))*smoothstep(.25,.75,w)*.8;
    return rgb*(.55+.45*sin(uv.y*38.+t*2.));
}

void main(){
    vec3 v=eye-p;
    float dist=length(v);
    v/=dist;
    vec3 N=normalize(n);
    vec3 rgb;
    vec3 T=abs(N.y)>.7?vec3(1.,0.,0.):normalize(vec3(N.z,0.,-N.x));
    vec3 B=cross(N,T);
    if(tag.x<.5){                   // photographed front
        vec4 look=pattern[int(tag.y+.5)];
        vec2 st=vec2(dot(p,T)+tag.z,p.y+tag.w)/look.x;
        vec3 at=vec3(st.x,-st.y,tag.y);
        vec4 paint=texture2DArray(fronts,at);
        vec3 lit=linearColor(texture2DArray(windows,at).rgb);
        // Every tower repeats the same photograph. Switch windows off, dim them
        // or give them another colour room by room.
        vec2 room=floor(st*look.yz);
        float h=hash(room+tag.zw),k=hash(room*1.7+tag.w);
        lit*=step(.30,h)*mix(.25,1.25,k*k);
        lit*=k>.93?vec3(.35,.8,1.):h>.93?vec3(1.,.35,.55):mix(vec3(1.,.72,.42),vec3(.72,.92,1.),fract(h*7.));
        // Behind the pane is a room, not a sheet of light: a brighter ceiling, a wall
        // with furniture that shifts as one passes, half-drawn blinds, somebody standing there.
        vec2 f=fract(st*look.yz);
        float fine=1.-smoothstep(.10,.45,fwidth(st.x*look.y));
        if(fine>0.){
            vec2 look2=vec2(dot(v,T),v.y)/max(.18,dot(v,N));
            vec2 q=f-clamp(look2,-2.,2.)*vec2(.16,.12);     // the same point on the back wall
            float inside=mix(.55,1.35,smoothstep(.25,.95,q.y));
            inside*=.70+.45*hash(floor(vec2(q.x*4.+h*9.,q.y*3.))+room);
            float blind=step(1.-.75*fract(h*31.),f.y)*step(.55,fract(k*17.));
            inside=mix(inside,.42+.16*sin(f.y*70.)*(1.-smoothstep(.02,.05,fwidth(f.y))),blind);
            // One window in nine: head and shoulders against the light, shifting its weight.
            float who=step(.89,fract(h*113.+k*7.));
            vec2 body=f-vec2(.35+.3*fract(k*29.)+.015*sin(weather.x*.4+h*40.),.0)-look2*vec2(.05,.03);
            float shape=max(smoothstep(.090,.070,length((body-vec2(0.,.60))*vec2(1.,.8))),
                smoothstep(.17,.145,abs(body.x)+.45*max(0.,body.y-.36))*step(body.y,.52));
            inside*=1.-.9*who*shape;
            lit*=mix(1.,inside,fine);
        }
        // A few televisions.
        if(fract(h*53.)>.965)lit*=.55+.45*sin(weather.x*11.+h*90.)*sin(weather.x*4.7+k*40.);
        // Soot below every ledge, and streaks where the rain runs.
        vec2 m=vec2(dot(p,T),p.y);
        float soot=texture2D(wear,m*.021).r;
        float run=texture2D(wear,vec2(m.x*.17,m.y*.012)).r+.3*(texture2D(wear,vec2(m.x*.9,m.y*.04)).r-.5);
        float dirt=clamp(.35*smoothstep(.40,.70,soot)+.65*smoothstep(.46,.66,run),0.,.85);
        vec3 wall=linearColor(paint.rgb*col.rgb)*(1.-.72*dirt);
        rgb=wall*lightAt(N)*3.2;
        // Panes mirror the sky.
        float glass=1.-smoothstep(.15,.45,paint.a);
        float fres=.04+.9*pow(1.-max(dot(N,v),0.),4.);
        rgb+=nightAir(reflect(-v,N))*fres*glass*1.4;
        rgb+=lit*look.w;
    }else if(tag.x<1.5){            // concrete, sheet metal, brick
        vec4 look=looks[int(tag.y+.5)];
        vec2 st=vec2(dot(p,T),-dot(p,B));
        vec4 paint=texture2DArray(paints,vec3(st/look.x,tag.y));
        vec3 base=col.rgb*mix(vec3(dot(paint.rgb,vec3(.30,.59,.11))),paint.rgb,look.y)*look.z;
        base*=mix(.45,1.,paint.a);
        float run=texture2D(wear,abs(N.y)>.7?st*.05:vec2(st.x*.19,st.y*.02)).r;
        float soot=texture2D(wear,st*.083).r;
        base=mix(base,base*vec3(.26,.22,.18),clamp(smoothstep(.42,.68,run)+.5*smoothstep(.45,.7,soot),0.,.9));
        rgb=linearColor(base)*lightAt(N)*3.2;
        float wet=.25*pow(1.-max(dot(N,v),0.),4.);
        rgb+=nightAir(reflect(-v,N))*wet;
    }else if(tag.x<2.5||tag.x>5.5){ // light
        float power=tag.x>5.5?1.:tag.y;
        // A last number above 0 makes it blink that many times a second.
        if(tag.x<2.5&&tag.z>0.)power*=smoothstep(.35,.45,abs(fract(weather.x*tag.z+tag.w)-.5));
        // A fault: the tube stutters.
        if(tag.x<2.5&&tag.z<0.)power*=clamp((sin(weather.x*2.1+tag.w)+sin(weather.x*41.)*.6+1.3)*1.4,.1,1.);
        rgb=linearColor(col.rgb)*2.2*power;
        if(tag.x<2.5&&tag.w>500.){
            // The door of a balcony: a curtain in folds, not quite closed, lit from
            // the ceiling behind it, with the shadow of a table at the bottom.
            float u=dot(p,T),y=p.y-tag.w+1000.,h=hash(floor(vec2(p.y*.29,(p.x+p.z)*.1)));
            float folds=.74+.26*sin(u*31.+2.2*sin(u*6.3+h*9.));
            float shut=smoothstep(.12,.18,abs(fract(u*.47+h)-.5));
            float room=mix(.30,1.3,smoothstep(.1,2.,y))*(1.-.6*step(y,.72)*step(.4,fract(u*.9+h*3.)));
            rgb*=mix(1.5*room,folds*mix(.45,1.05,smoothstep(0.,1.9,y)),shut);
        }
    }else if(tag.x<3.5){            // billboard
        // Light points: colour is sampled once per point.
        vec2 grid=vec2(110.,165.);
        vec2 cell=(floor(tag.zw*grid)+.5)/grid;
        vec3 tint=linearColor(col.rgb);
        vec3 image=tag.y<.5?watching(cell,tint):tag.y<1.5?traces(cell,tint):bands(cell,tint);
        vec2 dot_=abs(fract(tag.zw*grid)-.5);
        float mask=smoothstep(.48,.30,max(dot_.x,dot_.y));
        mask=mix(mask,.55,smoothstep(.3,1.2,fwidth(tag.z*grid.x)));
        // One module out of forty is broken.
        vec2 tile=floor(tag.zw*vec2(8.,12.));
        float bad=step(.975,hash(tile+3.));
        image*=1.-bad*(.6+.4*step(.5,fract(weather.x*3.+hash(tile))));
        rgb=image*mask*1.5+vec3(.0025,.003,.004);
    }else{                          // vehicle body
        rgb=linearColor(col.rgb)*vec3(.05,.06,.09);
    }
    rgb=mix(rgb,nightAir(-v),hazeAt(dist));
    gl_FragColor=vec4(quality.x>0.?rgb:pow(rgb/(1.+.55*rgb),vec3(1./2.2)),1.);
}
