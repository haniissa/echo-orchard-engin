#version 450

layout(push_constant) uniform PushConstant{
    mat4 model;
    vec4 vu_rect; // x = u_min, y = v_min, z = u_max, w = v_max
} push;

layout(location = 0) out vec2 fragUV;

//Quad corners (gl_VertexIndex 0 to 3)
vec2 positions[4] = vec2[](
    vec2(-0.5, -0.5), //Top-Left
    vec2(0.5, -0.5), // Top-Right
    vec2(-0.5, 0.5), // Bottom-Left
    vec2(0.5, 0.5), // Bottom-Right
);

//Map corners to uv_rect bounds
vec2 uvs[4] = vec2[](
  vec2(push.uv_rect.x, push.uv_rect.y),//Top-left //(u_min, v_min)
  vec2(push.uv_rect.z, push.uv_rect.y),//top-right //(u_max, v_min)
  vec2(push.uv_rect.x, push_uv_rect.w), //Bottom-left (u_min, v_max)
  vec2(push.uv_rect.z, push.uv_rect.w), //Bottom-right (u_max, v_max)
);

void main(){
    gl_Position = push.model * vec4(positions[gl_VertexIndex], 0.0, 1.0);
    fragUV = uvs[gl_VertexIndex];
}
