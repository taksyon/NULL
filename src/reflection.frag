#version 120
// The street as its own mirror sees it: only rough colours, nobody looks closely.
varying vec3 p,n;
varying vec4 col;
uniform vec3 eye;
void main(){
    vec3 base=col.rgb;
    float dist=length(p-eye);
    bool neon=max(max(base.r,base.g),base.b)>.9;
    if(p.y<.002)discard;
    float light=neon?1.05:.24+.12*max(n.y,0.);
    gl_FragColor=vec4(mix(base*light,vec3(.07,.075,.10),1.-exp(-dist*.013)),1.);
}
