use ash::vk;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub pos: [f32; 2],
    pub tex_coord: [f32; 2],
}
/*
// To make it full screen, set positions to:
// Top-Left:  [-1.0, -1.0]
// Bottom-Left: [-1.0,  1.0]
// Top-Right:   [ 1.0, -1.0]
// Bottom-Right: [ 1.0,  1.0]
*/
//define the rectangle for our first tile
pub const VERTICES: [Vertex; 4] = [
    Vertex {
        pos: [-1.0, -1.0],
        tex_coord: [0.0, 0.0],
    }, // Top-Left
    Vertex {
        pos: [-1.0, 1.0],
        tex_coord: [0.0, 1.0],
    }, // Bottom-Left
    Vertex {
        pos: [1.0, -1.0],
        tex_coord: [1.0, 0.0],
    }, // Top-Right
    Vertex {
        pos: [1.0, 1.0],
        tex_coord: [1.0, 1.0],
    }, // Bottom-Right
];


impl Vertex {
    //Description of how to bind a collection of vertex data
    pub fn get_binding_description() -> vk::VertexInputBindingDescription {
        vk::VertexInputBindingDescription::builder()
            .binding(0)
            .stride(std::mem::size_of::<Vertex>() as u32)
            .input_rate(vk::VertexInputRate::VERTEX)
            .build()
    }
    //Individual description of each attribute inside the Vertex struct
    pub fn get_attribute_description() -> [vk::VertexInputAttributeDescription; 2] {
        [
            //Location = 0: pos
            vk::VertexInputAttributeDescription::builder()
                .binding(0)
                .location(0)
                .format(vk::Format::R32G32_SFLOAT)
                .offset(0)
                .build(),
            //location = 1: tex_coord
            vk::VertexInputAttributeDescription::builder()
                .binding(0)
                .location(1)
                .format(vk::Format::R32G32_SFLOAT)
                .offset(8) //  2 * f32 (4 bytes each) = 8 bytes offset
                .build(),
        ]
    }
}
