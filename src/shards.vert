// Broken glass (splinters.rs). One small shape is drawn many times, and every copy of it
// has a few numbers of its own. Three shapes: BIT is a crumb or a splinter, LEAF a flat
// piece with up to eight corners, PATCH a square of littered floor.
uniform vec3 eye;
varying vec3 ray;           // from the eye to this place
float hash(float n){return fract(sin(n*12.9898)*43758.5453);}
vec3 spin(vec4 q,vec3 p){
    vec3 t=2.*cross(q.xyz,p);
    return p+q.w*t+cross(q.xyz,t);
}

#ifdef BIT
attribute vec4 place;       // where it is, and how large
attribute vec4 turn;
attribute vec4 nature;      // luck, sort (0 crumb, 1 splinter, 2 chip), red, how much of it is left
attribute vec4 way;         // its speed, and the thickness of the pane it comes from
uniform vec3 lens;          // size of a pixel one metre away, seconds the eye is open, least pixels
varying vec4 kind;
varying float facet;
void main(){
    float l=nature.x;
    // Every one gets corners of its own. gl_Vertex: which corner, which end, 1 in the
    // middle of that end, and the number of the facet.
    float i=gl_Vertex.x,side=gl_Vertex.y;
    float a=(i+.44*(hash(i*3.1+l*91.)*2.-1.))*1.2566;
    float r=.37+.20*hash(i*5.7+l*57.);
    vec3 q=vec3(cos(a)*r,sin(a)*r,side*.5);
    if(gl_Vertex.z>.5)q.xy=vec2(0.);
    q.xy=q.xy*(1.+side*.22*(hash(l*33.)-.5))+side*.16*(vec2(hash(l*11.),hash(l*17.))-.5);
    float thick=way.w/place.w;
    vec3 form=nature.y<.5?vec3(1.,.72+.42*hash(l*71.),clamp(thick*.8,.45,1.1))
        :nature.y<1.5?vec3(1.7,.20+.26*hash(l*71.),clamp(thick*.5,.08,.30))
        :vec3(1.25,.85,clamp(thick*.7,.16,.5));
    vec3 off=spin(turn,q*form*place.w);
    vec3 to=place.xyz-eye;
    float dist=length(to);
    kind=nature;
    // Smaller than a pixel it would come and go. So it stays that large and gets paler.
    float grow=max(1.,lens.z*lens.x*dist/place.w);
    off*=grow;
    kind.w/=grow*grow;
    // An eye is not that quick: what flies past is drawn out a little.
    vec3 trail=way.xyz*lens.y;
    float drawn=length(trail),wide=place.w*grow;
    off+=trail*.5*clamp(dot(off,trail)/(drawn*wide*.35+1e-7),-1.,1.);
    kind.w/=1.+.8*drawn/wide;
    // And right in front of it nothing is sharp.
    kind.w*=smoothstep(.10,.38,dist);
    ray=to+off;
    facet=gl_Vertex.w;
    gl_Position=gl_ModelViewProjectionMatrix*vec4(place.xyz+off,1.);
}
#endif

#ifdef LEAF
attribute vec4 cornersA,cornersB,cornersC,cornersD;     // from its middle, in metres
attribute vec4 place;       // its middle, and how thick it is
attribute vec4 turn;
attribute vec4 mid;         // its middle on the pane; how many corners + 16 * which edges are none; kind
attribute vec4 nature;      // luck, how fast it bulges, red, how much of it is to be seen
uniform vec4 blow;          // where on the pane it was hit, seconds since then, side it came out on
uniform float ragged;       // how far crumbs or wires reach over the edge
varying vec3 out_,right_;   // the way it faces, and its right
varying vec2 sheet;         // place on the pane
varying vec3 cut;           // how far it is to the edge, and in which direction
varying vec3 cutA,cutB;     // the same for the edges before and after that one
varying vec4 kind;
varying float loose;        // how far the crumbs of a clump have come apart, 0..1
float none(float flags,int i){return mod(floor(flags/exp2(float(i))),2.);}
// Two edges moved outwards by `m` and `n` meet here, seen from where they met before.
vec2 meet(vec2 a,float m,vec2 b,float n){
    float det=a.x*b.y-a.y*b.x;
    if(abs(det)<.05)return b*n;
    vec2 p=vec2(m*b.y-n*a.y,n*a.x-m*b.x)/det;
    float far=length(p),most=2.5*max(m,n);
    return far>most?p*(most/far):p;
}
void main(){
    vec2 c[8];
    c[0]=cornersA.xy;c[1]=cornersA.zw;c[2]=cornersB.xy;c[3]=cornersB.zw;
    c[4]=cornersC.xy;c[5]=cornersC.zw;c[6]=cornersD.xy;c[7]=cornersD.zw;
    int count=int(mod(mid.z,16.)+.5);
    float flags=floor(mid.z/16.);
    // A fan of triangles: from the middle to the two ends of edge i.
    int i=int(gl_Vertex.x+.5);
    if(i>=count)i=0;
    int j=i+1;if(j>=count)j=0;
    int k=j+1;if(k>=count)k=0;
    int h=i-1;if(h<0)h=count-1;
    vec2 d=normalize(c[j]-c[i]),n=vec2(d.y,-d.x);
    vec2 e=normalize(c[i]-c[h]),before=vec2(e.y,-e.x);
    vec2 f=normalize(c[k]-c[j]),after=vec2(f.y,-f.x);
    float m=ragged*(1.-none(flags,i));
    vec2 p=vec2(0.);
    if(gl_Vertex.y>1.5)p=c[j]+meet(n,m,after,ragged*(1.-none(flags,j)));
    else if(gl_Vertex.y>.5)p=c[i]+meet(before,ragged*(1.-none(flags,h)),n,m);
    if(gl_Vertex.x>float(count)-.5)p=vec2(0.);
    cut=vec3(none(flags,i)>.5?9.:dot(c[i]-p,n),n);
    cutA=vec3(none(flags,h)>.5?9.:dot(c[h]-p,before),before);
    cutB=vec3(none(flags,j)>.5?9.:dot(c[j]-p,after),after);
    sheet=mid.xy+p;
    out_=spin(turn,vec3(0.,0.,1.));
    right_=spin(turn,vec3(1.,0.,0.));
    // A clump that comes loose takes up more and more room.
    loose=max(0.,-nature.y);
    vec3 world=place.xyz+spin(turn,vec3(p*(1.+.45*max(0.,loose-.12)),0.))+out_*(max(0.,nature.y)*blow.z*blow.w);
    ray=world-eye;
    kind=vec4(nature.x,mid.w,nature.z,nature.w*smoothstep(.12,.40,length(ray)));
    gl_Position=gl_ModelViewProjectionMatrix*vec4(world,1.);
}
#endif

#ifdef PATCH
attribute vec4 place;       // its corner and the height of the floor; when it got there
attribute vec4 much;        // how much lies at its four corners
attribute vec4 part;        // how much of the square has floor below it: from, to
uniform float cell;
varying vec2 lie;           // how much, and when
void main(){
    vec2 c=mix(part.xy,part.zw,gl_Vertex.xy);
    vec3 world=place.xyz+vec3(c.x*cell,.0015,c.y*cell);
    ray=world-eye;
    lie=vec2(mix(mix(much.x,much.y,c.x),mix(much.z,much.w,c.x),c.y),place.w);
    gl_Position=gl_ModelViewProjectionMatrix*vec4(world,1.);
}
#endif
