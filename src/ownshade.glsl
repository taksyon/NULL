// The shadow somebody throws on themselves (ownshade.rs): a small picture of one body, as the
// strongest lamp there sees it. `own` takes a place to the right, up and ahead of that lamp,
// `ownRange` says where ahead the body begins and how deep it is.
uniform vec4 own[3];
uniform vec4 ownRange;
vec4 ownSpace(vec3 world){
    vec4 w=vec4(world,1.);
    float ahead=dot(own[2],w);
    // Depth in even steps, so that one distance in metres fits everywhere.
    return vec4(dot(own[0],w),dot(own[1],w),((ahead-ownRange.x)*ownRange.y*2.-1.)*ahead,ahead);
}
