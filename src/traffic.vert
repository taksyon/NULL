#version 120
// Everything that moves between the towers (traffic.rs). Nothing is remembered from one
// picture to the next: where a car, a train or a cloud of steam is follows from the clock.
#define LANES 34
#define ROUND 15.           // radius of a bend in metres
uniform vec4 from[LANES];   // where a lane begins, and how long it is
uniform vec4 way[LANES];    // its direction, and how far whoever flies there sways
uniform vec4 turn[LANES];   // the direction after its bend, and how many metres before that. 0: none
uniform vec3 eye,weather;
uniform vec3 right,up;      // of the camera, for whatever always faces it
uniform float air;          // 0: solid things, 1: light and steam
varying vec3 p,n;
varying vec4 col;
varying vec3 more;          // kind, and the place on a sprite or along a beam

void path(int i,float s,out vec3 at,out vec3 ahead,out vec3 top){
    vec3 a=way[i].xyz,b=turn[i].xyz;
    float c=turn[i].w,d=s-(c-ROUND);
    at=from[i].xyz+a*s;ahead=a;top=vec3(0.,1.,0.);
    if(c>0.&&d>0.){
        float t=min(d/ROUND,1.5708);
        at=from[i].xyz+a*(c-ROUND)+ROUND*(a*sin(t)+b*(1.-cos(t)))+b*max(d-ROUND*1.5708,0.);
        ahead=normalize(a*cos(t)+b*sin(t));
        // They lean into the bend.
        top=normalize(top+.45*sin(t*2.)*(b*cos(t)-a*sin(t)));
    }
}
void main(){
    vec4 tag=gl_MultiTexCoord0;
    vec3 v=gl_Vertex.xyz;
    float kind=floor(gl_Color.a+.001),part=gl_Color.a-kind,t=weather.x;
    col=vec4(gl_Color.rgb,1.);
    more=vec3(kind,gl_Normal.xy);
    if(air>.5&&kind>4.5){
        // Steam: puff after puff rises, spreads and thins out. tag: when it starts, how long
        // it lives, how high it gets, how far the wind takes it. normal.z: its size.
        float life=t/tag.y+tag.x,age=fract(life),luck=fract(sin(floor(life)*12.9898+tag.x*78.233)*43758.5);
        float size=abs(gl_Normal.z)*(.35+1.25*age);
        vec3 at=v+vec3(tag.w*age*age,tag.z*pow(age,.8),-.4*tag.w*age*age);
        at.xz+=(vec2(luck,fract(luck*17.))-.5)*size*.9;
        // Each one is turned its own way.
        float s=sin(luck*40.+age),c=cos(luck*40.+age);
        vec2 q=mat2(c,s,-s,c)*gl_Normal.xy;
        p=at+(right*q.x+up*q.y)*size;
        n=vec3(luck,age,0.);
        col.a=min(age*7.,1.)*(1.-age)*(1.-age);
    }else if(air>.5&&kind>2.5&&kind<3.5){
        // A lamp in wet ground. tag.x: how high the ground is, the rest and normal.z: where it
        // ends in the west, east, north and south. The mirror image hangs as far
        // below it as the lamp above, and what is rough about the ground draws it out towards
        // whoever looks.
        float over=max(eye.y-tag.x,0.),high=v.y-tag.x;
        vec3 at=mix(eye,vec3(v.x,tag.x-high,v.z),over/max(over+high,.01));
        vec3 to=vec3(eye.x-at.x,0.,eye.z-at.z);
        float flat_=length(to),far=length(eye-at);
        to/=max(flat_,.01);
        float long_=clamp(.30*high*flat_/max(over,.5),.25,5.),steep=over/max(far,.01);
        p=at+vec3(0.,.04,0.)+to*gl_Normal.y*long_+vec3(-to.z,0.,to.x)*gl_Normal.x*(.16+.10*high);
        n=tag.yzw;col.a=gl_Normal.z;
        col.rgb*=(.05+.95*pow(1.-steep,4.))*step(.3,over)*.9/(.6+.35*high);
    }else if(air>.5&&kind>3.5){
        // A lamp that does not move and breathes. tag: beats per second, start, radius.
        float beat=.5+.5*sin(6.2832*(t*tag.x+tag.y));
        col.rgb*=.05+.95*beat*beat;
        float far=length(v-eye);
        p=v+(right*gl_Normal.x+up*gl_Normal.y)*max(tag.z,far*.0025);
        n=vec3(0.);
    }else{
        int i=int(tag.x+.5);
        float luck=fract(tag.w),face=floor(tag.w)-1.;
        // Nobody keeps the same speed all the way.
        // A lane without a length holds something that waits: the pad's lamps and the car beside it.
        bool waits=from[i].w<0.;
        float s=waits?0.:mod(tag.y+tag.z*t+4.*sin(t*.17+luck*50.),from[i].w);
        vec3 at,ahead,top;
        path(i,s,at,ahead,top);
        vec3 side=normalize(cross(ahead,top));
        // Those that fly sway a little, each on a line of its own.
        float sway=way[i].w;
        float own=waits?0.:1.;
        at+=side*sway*(own*(1.6*fract(luck*7.)-.8)+.12*sin(t*.61+luck*31.));
        at.y+=sway*(own*(1.8*fract(luck*13.)-.9)+.10*sin(t*.83+luck*47.))*step(-1.5,from[i].w);
        // Where a lane begins and ends nobody shall see them come and go.
        float hide=waits?1.:smoothstep(0.,12.,s)*smoothstep(from[i].w,from[i].w-12.,s);
        if(air<.5){
            if(kind>2.5)v.y+=abs(v.x)*(.25+.75*sin(t*(8.+3.*luck)+luck*40.));      // a wing
            p=at+side*v.x+top*v.y+ahead*v.z;
            n=normalize(side*gl_Normal.x+top*gl_Normal.y+ahead*gl_Normal.z);
            more=vec3(kind,luck,v.z);
        }else if(kind>.5&&kind<1.5){
            // The beam of the headlamps: a cone of lit rain.
            p=at+side*v.x+top*v.y+ahead*v.z;
            n=side*gl_Normal.x+top*gl_Normal.y+ahead*gl_Normal.z;
            more=vec3(kind,part,luck);
            // Whoever looks along it sees the lamp, not the beam.
            float along=dot(normalize(eye-p),ahead);
            col.rgb*=1.-.85*along*along;
        }else if(kind>1.5&&kind<2.5){
            // Its trail on the wet road, drawn out towards whoever looks.
            vec3 mid=at+side*v.x+top*v.y+ahead*v.z;
            vec3 to=normalize(vec3(eye.x-mid.x,0.,eye.z-mid.z)+1e-3);
            float toward=max(dot(normalize(eye-mid),ahead)*face,0.);
            col.rgb*=.12+.88*toward;
            p=mid+to*(gl_Normal.y*3.2+2.2)+vec3(-to.z,0.,to.x)*gl_Normal.x*.55;
            n=vec3(0.);
        }else{
            // A lamp. Seen from the front it dazzles, from behind there is nothing of it.
            vec3 mid=at+side*v.x+top*v.y+ahead*v.z;
            vec3 to=eye-mid;
            float far=length(to),toward=dot(to/far,ahead)*face;
            float power=abs(face)<.5?1.:smoothstep(-.12,.35,toward)*(.30+.70*pow(max(toward,0.),10.)*2.);
            float r=abs(gl_Normal.z)*(1.+1.4*power*step(.5,face)),least=far*.0022;
            col.rgb*=power*min(r/least,1.);
            r=max(r,least);
            p=mid+(right*gl_Normal.x+up*gl_Normal.y)*r+to/far*.15;
            n=vec3(0.);
        }
        col.a*=hide;
    }
    gl_Position=gl_ModelViewProjectionMatrix*vec4(p,1.);
}
