// Flashlights of the guards (torch.rs, beams.rs). Each shines a round beam from
// a point. Its shadow map is one tile of a wide texture: what the lamp itself
// would see. `torchAt.w` is the brightness, and unused entries are 0 and last.
#define TORCHES 3
uniform vec4 torchAt[TORCHES];
uniform vec3 torchDir[TORCHES];
const float TORCH_REACH=15.;     // like REACH in torch.rs
const float TORCH_SPREAD=.38;    // tangent of the angle at the beam's edge
const vec3 TORCH_COLOR=vec3(.86,.95,1.);
// The point as the lamp sees it: to the right, up and ahead, in metres.
vec3 torchSpace(int i,vec3 world){
    vec3 f=torchDir[i],r=normalize(vec3(-f.z,0.,f.x)),u=cross(r,f);
    vec3 d=world-torchAt[i].xyz;
    return vec3(dot(d,r),dot(d,u),dot(d,f));
}
// Depth in the shadow map for a distance ahead, between 12 cm and the reach.
float torchDepth(float z){
    return (TORCH_REACH+.12-2.*TORCH_REACH*.12/z)/(TORCH_REACH-.12);
}
