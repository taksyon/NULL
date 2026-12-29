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
// player adds 24 bones for the coat, 177 in total. Others send only what they have.
attribute vec3 position,normal;
attribute vec2 uv;
attribute vec4 joints,weights; // Up to four bones per vertex.
attribute vec4 tint;           // Armour colour. Alpha is 0 on textured skin.
uniform vec4 bones[177];
varying vec3 p,n;     // World position and normal.
varying vec3 local;   // Unposed position, so scratches stay put on moving armour.
varying vec2 meshUV;
varying vec4 col;
uniform vec3 torn;    // How far someone has come apart in a jump, and a changing number.
varying float slice;  // Random number of the slice of the body this is in.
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
    gl_Position=vec4(sunSpace(p),1.);
#else
    // The bones already include the actor's placement. Only the camera is left.
    gl_Position=gl_ModelViewProjectionMatrix*vec4(p,1.);
#endif
}
