#version 120
// Everything of the Glitch marker apart from the body: plain glowing pieces, and the
// broken light on the floor.
varying vec3 p,n,vn,vp;
varying vec4 col;      // For pieces: which colour (red, 0 to 1), and the strength (alpha).
varying vec2 meshUV,spot;
uniform vec3 lip,face; // The edge of a climb. The light on the floor ends there.
uniform vec3 coarse;   // Size of the pieces. They grow with the distance.
// SHARED_MARKER
void main(){
    vec3 rgb;
    float veil=0.;
    if(n.z<-.5){
        // The glow around a body far away: bands of colour that slip sideways.
        float band=floor(meshUV.y*7.);
        float x=meshUV.x+(jump(band,21.)-.5)*.5*(1.-.6*beat.y);
        float soft=max(0.,1.-x*x-meshUV.y*meshUV.y);
        // Out at the sides nothing may be left, or the edge of the square would show.
        soft*=soft*(1.-smoothstep(.7,1.,abs(meshUV.x)));
        rgb=neon(floor(jump(band,22.)*2.999))*soft*(.6+.6*jump(band,23.))*col.a;
    }else if(n.y<.5){
        rgb=neon(floor(col.r*2.+.5))*col.a*1.5;
        veil=.35*col.a;
    }else{
        if(dot(p-lip,face)>0.)discard;
        // Rows of dashes, as if the slices of the body had been printed on the floor.
        float tall=.055*coarse.x;
        float row=floor(meshUV.y/tall);
        float x=meshUV.x+(jump(row,1.)-.5)*(.10+.35*step(.8,jump(row,2.)))*(1.-.6*beat.y)*(1.+3.*light.z);
        float wide=(luck(vec2(row,5.))<.4?.05:.15)*coarse.x;
        float cell=floor(x/wide);
        float key=row*31.+cell;
        float far=length(meshUV/vec2(.62,.50));
        float here=length(vec2((cell+.5)*wide,(row+.5)*tall)/vec2(.62,.50));
        float left=.95-.95*smoothstep(.25,1.05,here)-jump(key,3.);
        float on=beat.y>.5?smoothstep(-.02,.22,left):step(0.,left);
        // Edges as soft as one pixel, so that it doesn't shimmer from far away.
        vec2 at=vec2(fract(x/wide),fract(meshUV.y/tall));
        vec2 soft=clamp(vec2(fwidth(meshUV.x)/wide,fwidth(meshUV.y)/tall),.02,.5);
        vec2 m=smoothstep(vec2(.06,.22)-soft*.5,vec2(.06,.22)+soft*.5,at)
              *(1.-smoothstep(vec2(.94,.78)-soft*.5,vec2(.94,.78)+soft*.5,at));
        float dash=on*m.x*m.y*(.45+.8*jump(key,4.));
        rgb=neon(floor(jump(key,5.)*2.999))*dash*1.1;
        // Under the dashes a faint pool of light: cyan on one side, pink on the other.
        float pool=max(0.,1.-far*far*.62);
        rgb+=mix(neon(0.),neon(2.),smoothstep(-.35,.35,meshUV.x))*pool*pool*.10;
        rgb*=col.a;
        veil=dash*.4*col.a;
    }
    rgb*=light.x;
    if(light.y>.5)rgb=pow(rgb,vec3(.62))*.62;
    gl_FragColor=vec4(rgb,veil);
}
