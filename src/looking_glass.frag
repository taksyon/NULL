#version 120
// An old mirror: the picture drawn from behind the glass (looking_glass.rs), a
// little dark and green, with the silver coming off along the edges.
varying vec2 at;            // 0 to 1 across the glass
varying vec3 p;
uniform sampler2D image,wear;
uniform vec4 glass;         // half its width and height, and where it was hit
float hash(float n){return fract(sin(n*12.9898)*43758.5453);}
void main(){
    vec2 from=at,here=(at*2.-1.)*glass.xy;
    float crack=0.,glint=0.;
    if(glass.z<5.){
        // Eleven splinters around the point of impact. Each sits at a slightly
        // different angle now, so the picture jumps from one to the next.
        vec2 to=here-glass.zw;
        float r=length(to),turn=atan(to.y,to.x)/6.2831853+.5;
        // Nearly straight, with a few millimetres of wobble.
        turn+=(.0035*sin(r*19.)+.0012*sin(r*83.+1.))/(r*6.2831853+.02);
        float n=11.,shard=floor(turn*n),place=fract(turn*n);
        // Not all of them are equally wide.
        float cut=.3+.4*hash(shard);
        float piece=shard*2.+step(cut,place);
        float gap=min(min(place,1.-place),abs(place-cut))/n*6.2831853*r;
        // A ring of small pieces in the middle.
        float ring=.085+.03*hash(piece+7.);
        if(r<ring)piece+=40.;
        gap=min(gap,abs(r-ring));
        from+=(vec2(hash(piece),hash(piece+3.))-.5)*.075;
        crack=1.-smoothstep(.0006,.0020,gap);
        crack=max(crack,1.-smoothstep(.006,.014,r));
        // One edge of every crack catches the light.
        glint=(1.-smoothstep(.0005,.0016,abs(gap-.0026)))*step(.5,hash(piece+11.));
    }
    vec3 rgb=texture2D(image,clamp(from,0.,1.)).rgb;
    vec4 grime=texture2D(wear,here*vec2(.8,.8)+p.xz*.13);
    vec4 spots=texture2D(wear,here*2.8-p.zx*.21);
    vec2 edge=glass.xy-abs(here);                   // metres from the rim
    float rim=1.-smoothstep(0.,.10,min(edge.x,edge.y));
    float bare=smoothstep(.62,.86,spots.r*.5+grime.g*.3+rim*.42);
    rgb*=vec3(.80,.87,.83)*(1.-.12*smoothstep(.4,.7,grime.r));
    rgb=mix(rgb,vec3(dot(rgb,vec3(.33)))*vec3(.22,.17,.12),bare*.85);
    rgb=mix(rgb,rgb*.15+.004,crack)+(rgb*1.6+.012)*glint;
    gl_FragColor=vec4(rgb,1.);
}
