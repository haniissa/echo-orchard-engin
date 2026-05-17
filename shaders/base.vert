#version 450

layout(location = 0) in vec2 inPosition;
layout(location = 1) in vec2 inTextCoord;

layout(location = 0) out vec2 fragTexCoord;

void main(){
    //Convert 2D  coordinates to Vulkan NDC (-1 to 1)
    gl_Position = vec4(inPosition, 0.0, 1.0);
    fragTexCoord = inTextCoord;
}
