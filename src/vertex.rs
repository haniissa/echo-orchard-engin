#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub pos: [f32; 2],
    pub tex_coord: [f32; 2],
}

//define the rectangle for our first tile
pub const VERTICES: &[Vertex; 4] = &[
    Vertex {
        pos: [-0.5, -0.5],
        tex_coord: [0.0, 0.0],
    },
    Vertex {
        pos: [0.5, -0.5],
        tex_coord: [1.0, 0.0],
    },
    Vertex {
        pos: [0.5, 0.5],
        tex_coord: [1.0, 1.0],
    },
    Vertex {
        pos: [-0.5, 0.5],
        tex_coord: [0.0, 1.0],
    },
];
