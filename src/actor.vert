#version 120
// Skinned characters. Used by the main pass and, with SUN_PASS, the shadow pass.
//
// The CPU sends one matrix per bone. A bone matrix answers "where does a point
// go if it is glued to this bone?": it takes a position in the unposed mesh
// straight to its place in the world. A vertex near a joint is glued to several
// bones at once, so it takes the weighted average of their answers, which is what
// makes an elbow bend smoothly rather than break.
//
// Each matrix is three vec4 rows. 34 body bones plus the weapon make 105 rows. The
// player adds 24 bones for the coat, and one for the turret of the mask, 180 in total. Others send only what they have.
// The arms in front of the camera have no weapon and no coat, but 18 more finger joints:
// 34 to 42 on the left hand, 43 to 51 on the right one.
attribute vec3 position,normal;
attribute vec2 uv;
attribute vec4 joints,weights; // Up to four bones per vertex.
attribute vec4 tint;           // Armour colour. Alpha is 0 on textured skin.
uniform vec4 bones[180];
varying vec3 p,n;     // World position and normal.
varying vec3 local;   // Unposed position, so scratches stay put on moving armour.
varying vec2 meshUV;
varying vec4 col;
uniform vec3 torn;    // How far someone has come apart in a jump, and a changing number.
varying float slice;  // Random number of the slice of the body this is in.
uniform vec4 alive;   // Breath, how far the eyes are shut, where they look (both 0 = ahead).
#ifndef SUN_PASS
// Arms, legs, trunk and head as thick lines: both ends, and in w the thickness.
// They keep light off each other. Set by Cast::submit.
#define LIMBS 10
uniform vec4 limbs[LIMBS*2];
uniform vec3 fingers; // x: 1 if the bones after the usual ones are fingers, not a coat.
varying vec4 shade;   // xyz: towards what covers this place. w: how much of the view it takes.
varying vec2 region;  // x: on the arms, neck or head, y: on a hand.
// How much weight a vertex has on the bones from `a` to `b`.
float on(float a,float b){
    return dot(weights,step(vec4(a-.5),joints)*step(joints,vec4(b+.5)));
}
void cover(int i,float own){
    if(own>.98)return;
    vec3 a=limbs[i*2].xyz,along=limbs[i*2+1].xyz-a;
    float thick=limbs[i*2].w;
    float t=clamp(dot(p-a,along)/max(dot(along,along),1e-5),0.,1.);
    vec3 to=a+along*t-p;
    float d=max(length(to),.01);
    float seen=min(1.,thick*thick/(d*d))*clamp(dot(n,to)/d*.85+.15,0.,1.)*(1.-own);
    shade.xyz+=to/d*seen;
    shade.w=1.-(1.-shade.w)*(1.-.85*seen);
}
#endif
void main(){
    ivec4 row=ivec4(joints+.5)*3;
    vec4 x=vec4(0.),y=vec4(0.),z=vec4(0.);
    for(int i=0;i<4;i++){
        x+=bones[row[i]]*weights[i];
        y+=bones[row[i]+1]*weights[i];
        z+=bones[row[i]+2]*weights[i];
    }
    vec4 at=vec4(position,1.);
    p=vec3(dot(x,at),dot(y,at),dot(z,at));
    n=vec3(dot(x.xyz,normal),dot(y.xyz,normal),dot(z.xyz,normal));
    local=position;
    // The chest rises and falls. Plates and pockets on it go along.
    float chest=weights.x*step(1.5,joints.x)*step(joints.x,3.5)+weights.y*step(1.5,joints.y)*step(joints.y,3.5);
    if(chest>0.&&alive.x!=0.){
        vec3 out_=vec3(position.x*.8,.35,clamp(position.z*9.,-.2,1.))*alive.x*chest;
        p+=vec3(dot(x.xyz,out_),dot(y.xyz,out_),dot(z.xyz,out_));
    }
    slice=0.;
    if(torn.x>0.){
        // Thin slices of the body slip sideways, others every twentieth of a second.
        vec2 k=vec2(floor(p.y*17.),floor(torn.y*20.));
        slice=fract(sin(dot(k,vec2(12.9898,78.233)))*43758.5453);
        float push=(slice-.5)*torn.x*torn.x*.75;
        p.xz+=vec2(cos(slice*40.),sin(slice*40.))*push;
    }
    meshUV=uv;
    col=tint;
#ifdef SUN_PASS
#ifdef LAMP_PASS
    gl_Position=ownSpace(p);      // as the lamp nearby sees this body, see ownshade.rs
#else
    gl_Position=vec4(sunSpace(p),1.);
#endif
#else
    n=normalize(n);
    shade=vec4(0.);
    vec2 more=vec2(on(34.,42.),on(43.,51.))*fingers.x;
    float left=on(6.,15.)+more.x,right=on(16.,25.)+more.y,legL=on(26.,29.),legR=on(30.,33.),hip=on(0.,0.);
    region=vec2(left+right-on(6.,6.)-on(16.,16.)+on(4.,5.),on(9.,15.)+on(19.,25.)+more.x+more.y);
    cover(0,left);cover(1,left);
    cover(2,right);cover(3,right);
    cover(4,min(1.,legL+hip));cover(5,legL);
    cover(6,min(1.,legR+hip));cover(7,legR);
    cover(8,min(1.,on(0.,6.)+on(16.,16.)+legL+legR));
    cover(9,on(5.,5.));
    // The bones already include the actor's placement. Only the camera is left.
    gl_Position=gl_ModelViewProjectionMatrix*vec4(p,1.);
#endif
}
