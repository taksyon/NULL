#version 120
// The player's body at the target of a Glitch, before the player is there. Bones work
// as in actor.vert. After that the body is cut into slices that jump sideways, each at
// its own pace. It is drawn three times, once per colour, a little apart.
attribute vec3 position,normal;
attribute vec4 joints,weights;
uniform vec4 bones[177];
uniform vec3 feet;   // Where the body stands. This never moves.
uniform vec3 side;   // To the right as the camera sees it.
uniform vec3 copy;   // Which colour, size of the pieces, distance between the colours.
varying vec3 p,n;
varying float shift; // How far this point was moved to the side.
varying vec2 place;  // Across the body and up from the feet, for things cut out of it.
// SHARED_MARKER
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
    place=vec2(dot(p-feet,side),p.y-feet.y);
    float slice=floor(cut(place.y/copy.y));
    // Most slices hardly move. A few are thrown far out for one step.
    float push=jump(slice,1.)-.5;
    float wild=step(.76,jump(slice,2.));
    // The head keeps closer to its place: it is what makes this a person from afar.
    wild*=1.-.6*smoothstep(1.3,1.45,place.y);
    float away=push*(.035+.40*wild)*(1.-.65*beat.y);
    // The colours come apart, and again by a different amount in every slice.
    float apart=(copy.x-1.)*copy.z*(.6+1.5*jump(slice,3.)+2.*wild);
    // On aiming it comes together from pieces that are still far apart.
    shift=(away+apart)*(1.+2.5*light.z);
    p+=side*shift;
    gl_Position=gl_ModelViewProjectionMatrix*vec4(p,1.);
}
