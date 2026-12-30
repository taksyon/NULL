#version 120
// Night sky over the city: low clouds, lit from below by the streets, and in front of them the
// rows of towers that are too far away to be built. They are shapes against the glow with a
// few soft lights in them.
varying vec3 p,n;
uniform vec3 eye,weather;
uniform sampler2D wear;     // tiling noise
// SHARED_HAZE
// CITY_AIR
float hash(vec2 q){vec3 t=fract(vec3(q.xyx)*.1031);t+=dot(t,t.yzx+33.33);return fract((t.x+t.y)*t.z);}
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
// One row of towers `far` metres away, `count` lots all the way around the horizon, the tallest
// `high` metres. x: does it hide the sky here? yzw: the light of its windows.
vec4 row(vec3 d,float turn,float far,float count,float high,float seed){
    float y=eye.y+far*d.y/max(length(d.xz),.05);
    if(y>high*1.25)return vec4(0.);
    float wide=6.2832*far/count,soft=far*.0011;
    vec4 sum=vec4(0.);
    for(int k=0;k<2;k++){
        float u=turn*count+seed+float(k)*.5;
        float id=mod(floor(u),count)+seed*37.+float(k)*411.;
        float a=hash(vec2(id,3.1)),b=hash(vec2(id,7.7)),c=hash(vec2(id,13.3));
        float x=(fract(u)-.5)*wide+(a-.5)*wide*.2;
        float half_=wide*(.15+.21*b);
        float top=high*(.30+.70*c*c);
        // Every other one narrows on the way up, some more than once.
        float in_=half_*(1.-.28*step(.45,a)*step(top*.72,y)-.30*step(.62,b)*step(top*.88,y));
        float body=smoothstep(in_+soft,in_-soft,abs(x))*smoothstep(top+soft,top-soft,y);
        // A mast on the tallest.
        body=max(body,step(.5,c)*smoothstep(soft+.7,.4,abs(x-half_*.2*(a-.5)))*step(y,top+high*.13)*.8);
        if(body<=0.)continue;
        vec2 g=vec2(x/3.3+id*.37,y/3.7),cell=floor(g),f=g-cell-.5;
        float luck=hash(cell+id*3.7);
        // Nothing hangs in a row, and no two are as wide.
        f=(f+vec2(fract(luck*37.)-.5,fract(luck*59.)-.5)*.45)*vec2(.7+.9*fract(luck*83.),1.);
        // Whole floors of offices, and single rooms.
        float floor_=step(.94,hash(vec2(cell.y*1.3,id)))*step(.35,luck);
        float lit=max(step(.925,luck),floor_*.7);
        float glow=lit*exp(-dot(f,f)*26.)*(.12+1.1*fract(luck*91.)*fract(luck*91.));
        vec3 tint=fract(luck*53.)>.42?vec3(1.,.63,.33):fract(luck*17.)>.3?vec3(.62,.84,1.):vec3(1.,.36,.42);
        sum=vec4(max(sum.x,body),mix(sum.yzw,tint*glow,body));
        // A red light on the mast breathes, each in its own time.
        float beat=.5+.5*sin(weather.x*(.9+.6*b)+a*40.);
        vec2 tip=vec2(x-half_*.2*(a-.5),y-top-high*.13);
        sum.yzw+=vec3(1.6,.10,.05)*step(.5,c)*beat*beat*exp(-dot(tip,tip)/(soft*soft*9.));
    }
    return sum;
}
void main(){
    vec3 d=normalize(p-eye);
    vec4 sky=airLayer(6.)*threads(d,400.);  // the clouds, and how thick the rain falls before them
    vec3 rgb=sky.rgb;
    float open=1.;
    // From the farthest row to the nearest. The haze in front of each makes it lighter than
    // the one before it.
    if(d.y<.62){
        float turn=atan(d.x,-d.z)*.1591549+.5;
        // Whoever walks sideways sees them shift, the near rows more.
        vec2 ahead=d.xz*inversesqrt(dot(d.xz,d.xz)+1e-6);
        float side=dot(eye.xz-vec2(0.,-24.),vec2(-ahead.y,ahead.x))*.1591549;
        vec3 haze=nightAir(vec3(d.x,max(d.y,-.08),d.z));
        for(int i=0;i<4;i++){
            float k=float(3-i),far=k<.5?262.:k<1.5?345.:k<2.5?470.:680.;
            vec4 r=row(d,turn+side/far,far,k<.5?41.:k<1.5?47.:k<2.5?53.:61.,k<.5?120.:k<1.5?165.:k<2.5?215.:290.,.37+k*2.61);
            float through=clearAt(far);
            // Their tops are lost in the clouds.
            float y=eye.y+far*d.y/max(length(d.xz),.05);
            float lost=smoothstep(CEILING-22.,CEILING+46.,y);
            rgb=mix(rgb,(haze*(1.-through)+vec3(.0022,.0024,.0032)*through)*sky.a,r.x*(1.-lost));
            rgb+=r.yzw*(through+.012)*(1.-lost)*(.85-.17*k)*sky.a;
            // The nearer a row, the more of the glow lies behind it.
            open=min(open,1.-r.x*(1.-lost)*(.62-.13*k));
        }
    }
    rgb+=airLayer(7.).rgb*open;
    rgb+=bolt(d);
    // On LOW no passes at the end turn light into display colours, so it happens here,
    // with the curve of outputLight in lighting.glsl.
    if(weather.y>.5)rgb=pow(max(rgb,vec3(0.))/(1.+.55*rgb),vec3(1./2.2));
    gl_FragColor=vec4(rgb,1.);
}
