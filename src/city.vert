#version 120
// The city around the platform (city.rs). Everything stands still except traffic.
varying vec3 p,n;     // world position and normal
varying vec4 col;
varying vec4 tag;     // kind of surface and three numbers for it
uniform vec3 weather;
void main(){
    p=gl_Vertex.xyz;
    n=gl_Normal;
    col=gl_Color;
    tag=gl_MultiTexCoord0;
    if(tag.x>4.5){
        // A vehicle. The position is relative to its middle, and the normal is a
        // point on its lane. The numbers are its head start, its speed, and
        // whether the lane runs along x or z. At the end it starts over.
        float s=mod(tag.y+weather.x*tag.z+230.,460.)-230.;
        p+=n+(tag.w<.5?vec3(s,0.,0.):vec3(0.,0.,s));
        n=vec3(0.,1.,0.);
    }
    gl_Position=gl_ModelViewProjectionMatrix*vec4(p,1.);
}
