#version 120
// Blood where it has landed: one rectangle for each mark, see splatter.rs.
varying vec3 p;                     // place in the world
varying vec2 at;                    // the same on the mark, in half widths: along its way, across it
varying vec4 is;                    // outline, length by width, seconds since it hit, luck
varying float wide;                 // half its width in metres
varying vec3 face,along,across;     // which way the surface looks, and the two directions of `at`
uniform vec3 eye;
uniform vec4 life;                  // clock of the stain, how dry, what water has left, how far a pool has got
varying float left_;                // how much of the light gets past the people around
// The same as in lighting.glsl.
uniform vec3 quality;
uniform vec4 room;
#define LAMPS 10
#define TUBE .7
uniform vec4 lampAt[LAMPS],lampColor[LAMPS];
uniform vec3 lampLow[LAMPS],lampHigh[LAMPS];
// SHARED_SHADES
// Somebody lies next to nearly every mark. To follow their arms and legs for every pixel and
// every lamp would cost more than all the rest, so it is done at the corners.
float shaded(vec3 world,vec3 N){
    float all=dot(room.rgb,vec3(.33))+.10*(1.-room.a)+.004,kept=all*besideCrowd(world,N);
    for(int i=0;i<LAMPS;i++){
        float reach=lampAt[i].w;
        if(reach<=0.)break;
        if(any(lessThan(world,lampLow[i]))||any(greaterThan(world,lampHigh[i])))continue;
        vec3 delta=lampAt[i].xyz-world;
        float d2=max(dot(delta,delta),.0001),fade=clamp(1.-d2*d2/(reach*reach*reach*reach),0.,1.);
        float bright=fade*fade/(1.+.32*d2)*max(dot(N,delta)*inversesqrt(d2),0.)*dot(lampColor[i].rgb,vec3(.33));
        if(bright<.0002)continue;
        all+=bright;
        kept+=bright*pastCrowd(world,lampAt[i].xyz,lampColor[i].w);
    }
    return kept/all;
}
void main(){
    p=gl_Vertex.xyz;
    face=gl_Normal;
    at=gl_MultiTexCoord0.xy;
    wide=gl_MultiTexCoord0.z;
    is=vec4(gl_Color.xy,life.x-gl_Color.z,gl_Color.w);
    vec3 right=abs(face.y)>.5?vec3(1.,0.,0.):vec3(face.z,0.,-face.x);
    vec3 up=abs(face.y)>.5?vec3(0.,0.,-1.):vec3(0.,1.,0.);
    float turn=gl_MultiTexCoord0.w;
    along=cos(turn)*right+sin(turn)*up;
    across=cross(face,along);
    // A pool has room to grow, but no pixel should be asked about floor it has not reached.
    if(is.x>2.5&&is.x<3.5){
        vec2 near_=at*min(1.,1.46*max(life.w,.05)/max(length(at),.001));
        p+=(along*(near_.x-at.x)+across*(near_.y-at.y))*wide;
        at=near_;
    }
    gl_Position=gl_ModelViewProjectionMatrix*vec4(p,1.);
    // Still in the air, or far too small to be seen: nowhere.
    bool gone=is.z<0.||wide*is.y<distance(p,eye)*.0004;
    if(gone)gl_Position=vec4(2.,2.,2.,1.);
    left_=gone?1.:shaded(p,face);
}
