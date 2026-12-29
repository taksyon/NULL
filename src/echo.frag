#version 120
// Keeps the picture for the reflections of the next frame (echo.rs): half as large,
// colour in rgb and the distance along the line of sight in alpha.
uniform sampler2D frame,depthMap;
uniform vec3 target;
void main(){
    vec2 uv=gl_FragCoord.xy/target.xy;
    vec3 rgb=min(texture2D(frame,uv).rgb,vec3(6.));
    float depth=texture2D(depthMap,uv).r;
    // The same planes as in lens.frag. The player's own hands lie in front of .12.
    // They hang in front of the camera, not in the room, so no reflection finds them.
    float t=(depth-.12)/.88;
    float z=depth<.12?900.:.05/(1.-t*(1.-.05/250.));
    if(depth<.12)rgb=vec3(0.);
    // Broken numbers would spread from frame to frame.
    if(!(rgb.r+rgb.g+rgb.b<100.))rgb=vec3(0.);
    gl_FragColor=vec4(rgb,z);
}
