#version 450

layout(location = 0) in vec2 inPosition;
layout(location = 1) in vec2 inTextCoord;

layout(location = 0) out vec2 fragTexCoord;

// ✨ Declare the push constant block matching Rust's memory alignment
layout(push_constant) uniform Push{
    mat4 model_matrix;
    vec4 uv_rect;// x = u_min, y = v_min, z = u_max, w = v_max
} sprite;
void main() {
    //Convert 2D  coordinates to Vulkan NDC (-1 to 1)
    // gl_Position = vec4(inPosition, 0.0, 1.0);
    // fragTexCoord = inTextCoord;
    //
    gl_Position = sprite.model_matrix * vec4(inPosition, 0.0, 1.0);

    //Crop and select the correct sprite frame from the texture atlas sheet
    fragTexCoord = mix(sprite.uv_rect.xy, sprite.uv_rect.zw, inTextCoord);
}
