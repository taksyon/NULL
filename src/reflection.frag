#version 120
// The street as its own mirror sees it: rough colours in linear light, without any lamps.
// mirror.frag replaces most of it with what the last picture knows.
varying vec3 p,n;
varying vec4 col;
varying vec2 meshUV;    // kind of surface (fittings.rs), and how sheltered it is
uniform vec3 eye;
void main(){
    if(p.y<.002)discard;
    float kind=meshUV.x;
    vec3 rgb=pow(col.rgb,vec3(2.2));
    if(kind<18.5)rgb*=vec3(.052,.062,.088)*(1.-.5*meshUV.y);
    else if(kind<19.5)rgb*=.30;     // the room behind a window
    else if(kind<20.5)rgb*=1.7;     // a lamp
    else if(kind<22.5)rgb*=.25;     // screens
    else rgb*=.10;
    float dist=length(p-eye);
    gl_FragColor=vec4(mix(rgb,vec3(.016,.013,.020),1.-exp(-dist*.0085)),1.);
}
