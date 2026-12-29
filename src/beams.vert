#version 120
// Shadow maps of the flashlights: draws the world as one lamp sees it.
// TORCH
uniform vec3 tile;   // x: which lamp
void main(){
    vec3 q=torchSpace(int(tile.x+.5),gl_Vertex.xyz);
    // z is divided by q.z later, so scale it up here.
    float z=(q.z*(TORCH_REACH+.12)-2.*TORCH_REACH*.12)/(TORCH_REACH-.12);
    gl_Position=vec4(q.xy/TORCH_SPREAD,z,q.z);
}
