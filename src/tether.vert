#version 120
varying vec4 col,place;
varying vec3 shine;
void main(){
    place=gl_MultiTexCoord0;
    shine=gl_Normal;
    col=gl_Color;
    gl_Position=gl_ModelViewProjectionMatrix*gl_Vertex;
}
