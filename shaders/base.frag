#version 450

layout(location = 0) in vec2 fragTexCoord;
layout(location = 0) out vec4 outColor;


//We will bind our tileset texture here later
// layout(binding = 1) uniform sampler2D texSampler; 
layout(binding = 1) uniform sampler2D texSampler; 

void main(){
    //Standard color output
    vec4 color = texture(texSampler, fragTexCoord);

   //Discard completely transparent pixedls (e.g character background padding)
   if(color.a < 0.1){
        discard;
   }
   outColor = color;
}
