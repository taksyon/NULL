// Parallel projection along the key light. Depth decreases with elevation.
// `sunFocus` is the middle of the 68 m square covered by the shadow map. It
// follows the camera in whole texels, so shadow edges do not crawl.
uniform vec3 sunFocus;
vec3 sunSpace(vec3 world){
    return vec3((world.xz-world.y*vec2(.45,.38)/.92-sunFocus.xz)/34.,(19.-world.y)/36.);
}
