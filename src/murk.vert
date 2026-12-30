#version 120
// The part of the picture in which one lamp's haze can be seen. See murk.rs.
#define MOST 40
uniform vec4 lampAt[MOST];      // position, how far its haze reaches
uniform vec4 lampIs[MOST];      // light scattered by a metre of air, form of the lamp
uniform vec4 lampLow[MOST];     // the room it is in, and the size of the lamp
uniform vec4 lampHigh[MOST];    // the room, and the number of its map
uniform vec3 eyeAhead,eyeRight,eyeUp;
varying vec4 at,shine,low,high;
varying vec4 way;               // line of sight, one metre deep. w: places to look at on it
void main(){
    int k=int(gl_Vertex.z+.5);
    at=lampAt[k];
    shine=lampIs[k];
    low=lampLow[k];
    high=lampHigh[k];
    // The strongest come first, and get a closer look.
    way=vec4(eyeAhead+gl_Vertex.x*eyeRight+gl_Vertex.y*eyeUp,k<4?3.:2.);
    gl_Position=vec4(gl_Vertex.xy,0.,1.);
}
