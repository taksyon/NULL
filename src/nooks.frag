#version 120
// Where little light gets in: corners, the gap below a cupboard, folds. Drawn at half
// size, because this kind of shadow is soft anyway.
//
// From every point, look along the surface in five directions and find how high the
// surroundings rise above it. The higher the horizon, the less of the room's light
// arrives. Near steps find the dark line where things touch, far steps the soft gloom
// of a whole corner. The result is x: light left over, y: distance (for soothe.frag).
uniform sampler2D frame;    // depth of the full picture
uniform vec3 target,source; // sizes, and target.z: tangent of half the field of view
#define REACH 1.15          // metres
#define STRENGTH 1.25
vec3 positionAt(vec2 uv){
    float t=(texture2D(frame,uv).r-.12)/.88;
    float z=.05/(1.-t*(1.-.05/250.));
    return vec3((uv*2.-1.)*vec2(source.x/source.y,1.)*target.z,-1.)*z;
}
void main(){
    vec2 px=1./source.xy;
    // The middle of a real pixel of the full picture, never the seam between two.
    vec2 uv=(floor(gl_FragCoord.xy)*2.+.5)*px;
    vec3 c=positionAt(uv);
    float far=-c.z;
    gl_FragColor=vec4(1.,min(far,250.),0.,1.);
    // Closer than the near plane are the player's hands, far away nobody sees it.
    if(far<.051||far>42.)return;
    // The slope of the surface, from whichever neighbour lies on the same surface.
    vec3 r=positionAt(uv+vec2(px.x,0.))-c,l=c-positionAt(uv-vec2(px.x,0.));
    vec3 u=positionAt(uv+vec2(0.,px.y))-c,d=c-positionAt(uv-vec2(0.,px.y));
    vec3 n=normalize(cross(abs(r.z)<abs(l.z)?r:l,abs(u.z)<abs(d.z)?u:d));
    // How large the reach looks from here, in parts of the picture's height.
    float size=min(REACH/(2.*target.z*far),.22);
    vec2 scale=vec2(source.y/source.x,1.)*size;
    // Every pixel of a 4x4 block looks in slightly different directions. soothe.frag
    // averages exactly such blocks, so the pattern disappears again.
    vec2 cell=mod(floor(gl_FragCoord.xy),4.);
    float turn=mod(cell.x*5.+cell.y*7.+floor(cell.y*.5)*2.,16.)/16.;
    float push=mod(cell.x*3.+cell.y*2.+floor(cell.x*.5),4.)/4.;
    float blocked=0.;
    for(int i=0;i<5;i++){
        float a=(float(i)+turn)*1.2566371;
        vec2 dir=vec2(cos(a),sin(a))*scale;
        float high=0.;
        for(int k=0;k<3;k++){
            float s=(float(k)+.25+.75*push)/3.;
            // Steps grow with the distance: dense at the seam, wide in the room.
            vec3 v=positionAt(uv+dir*(s*s)+sign(dir)*px)-c;
            float gap=length(v);
            float fade=1.-min(1.,gap/REACH);
            // Something much nearer to the eye than its size explains is not a corner
            // but a thing in front (hands, a railing): `fade` lets it go.
            high=max(high,(dot(n,v)/max(gap,.001)-.10)*fade*(gap<.0005?0.:1.));
        }
        blocked+=high;
    }
    float open=1.-min(.62,blocked/5.*STRENGTH);
    gl_FragColor.x=mix(open,1.,smoothstep(26.,42.,far));
}
