#version 450

layout(location = 0) in vec2 fragTexCoord;
layout(location = 0) out vec4 outColor;


//We will bind our tileset texture here later
layout(binding = 1) uniform sampler2D texSampler;

void main(){
    //Standard color output
    outColor = texture(texSampler, fragTexCoord);

    //NARRATIVE HINT: later, we can add:
    // outColor.rgb += vec3(sin(gl_FragCoord.y * 0.1) * 0.05); //Suble scanline effect
}
