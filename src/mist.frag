#version 120
// The mist at the target of a Glitch (mist.rs): small squares that rise from the mark on the
// floor in whole steps, as if somebody were being sent there and nobody could read them yet.
// Every column is a narrow upright strip, and this file decides which of its squares are lit.
varying vec3 what;    // 0 squares, 1 the pale blocks between them, 2 a filament. Which colour
                      // (0 ice, 1 acid, 2 pink). How strong.
varying vec4 how;     // Number of the column, metres per second, how far it reaches, how dense
                      // it is where it begins. For a filament x is half its thickness.
varying vec4 at;      // Metres from its left edge and from where it begins, the size of a
                      // square, how many of them lie side by side.
uniform vec4 beat;    // Clock, 1 for eyes that flashes hurt (it drifts then), 1 when no later step
                      // brightens the picture (LOW), and how much of a surge there is.
uniform vec2 dot_;    // 1 / size of the picture
uniform sampler2D behind;  // the picture without the marker, not in LOW
// SHARED_INK
float luck(vec2 q){
    vec3 t=fract(vec3(q.xyx)*.1031);
    t+=dot(t,t.yzx+33.33);
    return fract((t.x+t.y)*t.z);
}
// How bright it is around here: on white tiles it has to be stronger than on wet asphalt.
float around(){
    if(beat.z>.5)return .045;
    vec2 p=gl_FragCoord.xy*dot_,e=vec2(.012,.02);
    vec3 c=texture2D(behind,p+e).rgb+texture2D(behind,p-e).rgb+texture2D(behind,p+vec2(e.x,-e.y)).rgb+texture2D(behind,p+vec2(-e.x,e.y)).rgb;
    return min(dot(c,vec3(.3,.55,.15))*.25,1.);
}
// One dot of a sign that does not exist, three wide and five high: a stem with two branches.
// Whatever one tries to read into it, the next one is different.
float sign_(vec2 d,float k){
    if(d.y>4.5)return 0.;
    float stem=floor(luck(vec2(k,3.))*2.999);
    float on=step(abs(d.x-stem),.5)*step(luck(vec2(k,5.))*2.5-.6,d.y);
    float a=floor(luck(vec2(k,11.))*4.999),b=floor(luck(vec2(k,13.))*4.999);
    on=max(on,step(abs(d.y-a),.5)*step(d.x,stem+.5));
    return max(on,step(abs(d.y-b),.5)*step(stem-.5,d.x));
}
void main(){
    float kind=floor(what.x+.5),hue=floor(what.y+.5);
    float level=clamp(.42+4.5*around(),.55,1.);
    vec3 ink=glitchLight(hue);
    if(kind>1.5){
        // As thin as a line of the display can be, and a little of its colour beside it.
        float d=abs(at.x)/max(fwidth(at.x),1.e-6);
        float core=clamp(how.x+.5-d,0.,1.),near=exp(-d*d*.25)*.12;
        vec3 c=mix(ink,vec3(.86,1.,.97),core)*(core+near)*what.z;
        if(beat.z>.5)c=pow(c,vec3(1./2.2));
        gl_FragColor=vec4(c,core*.85*what.z);
        return;
    }
    float size=at.z,seed=floor(how.x+.5),wide=floor(at.w+.5);
    vec2 cell=at.xy/size;
    // It rises by whole squares, sixty times a second. The calm version glides.
    float up=beat.x*how.y/size;
    if(beat.y<.5)up=floor(up);
    cell.y-=up;
    vec2 id=vec2(clamp(floor(cell.x),0.,wide-1.),floor(cell.y));
    vec2 in_=cell-id;
    // Where the square is by now, from 0 where it begins to 1 where the last one is gone.
    float far=clamp((id.y+.5+up)*size/how.z,0.,1.);
    id.y=mod(id.y,4093.);
    float full=how.w*mix(1.,.58,smoothstep(.0,.55,far))*(1.-smoothstep(.84,1.,far));
    float on,light;
    if(kind>.5){
        // Nothing but a breath of colour, in large blocks.
        on=clamp((full-luck(id+seed*7.3))*3.,0.,1.);
        light=.16*(1.-.5*far);
    }else{
        // They come in trains: the first square of a train is bright, the others follow it.
        float run=wide>2.5?18.:9.+floor(luck(vec2(seed,2.))*9.),n=floor(id.y/run),place=(id.y-n*run+1.)/run;
        // What runs back has its head at the other end.
        if(how.y<0.)place=1.+1./run-place;
        float train=luck(vec2(n,seed*3.1));
        // Its tail gets thinner and darker, square by square.
        float dense=full*smoothstep(.40,.62,train)*(.28+2.5*place*place*place);
        if(wide>2.5){
            // Three columns side by side are written instead: rows of signs with a gap between.
            vec2 d=vec2(id.x,mod(id.y,6.));
            float k=floor(id.y/6.)*1.37+seed*11.;
            on=sign_(d,k)*clamp((full*1.5-luck(vec2(k,1.)))*4.,0.,1.);
        }else on=clamp((dense-luck(id+vec2(seed*5.7,seed)))*7.,0.,1.);
        light=mix(.24,1.,place*place)*mix(1.,.72,far);
        float odd=luck(id+vec2(seed,41.));
        // The first one is nearly white, and one in a while is acid green.
        if(odd>.965)ink=glitchLight(1.);
        else if(place>.99&&train>.4)ink=mix(ink,vec3(.86,1.,.97),.45);
        // A square is a little smaller than its place, so that two of them stay two.
        vec2 px=max(fwidth(at.xy)/size,vec2(1.e-4));
        vec2 edge=clamp((.41-abs(in_-.5))/px+.5,0.,1.);
        // Where a square is hardly larger than a dot of the display there is no room for a gap.
        on*=mix(edge.x*edge.y,.72,smoothstep(.45,.8,max(px.x,px.y)));
    }
    on*=what.z*(1.+.45*beat.w);
    if(on<.004)discard;
    // What is behind it can be seen through every single square.
    float veil=min(on*light*.56,.65);
    vec3 c=ink*level*min(on*light*.60,.8);
    if(beat.z>.5){
        // LOW has no later step that lifts faint light the way an eye does. The pale blocks stay
        // a breath. A square gets the brightness that step would give it and keeps its hue: as
        // a share of its veil it was half as bright as in FULL, and grey where it was faint.
        if(kind>.5)c=pow(c/max(veil,.01)*.8,vec3(1./2.2))*veil;
        else{
            float most=max(c.r,max(c.g,c.b));
            c*=pow(most,1./2.2)/max(most,1.e-4)*.9;
        }
    }
    gl_FragColor=vec4(c,veil);
}
