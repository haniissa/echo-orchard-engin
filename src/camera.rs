#[derive(Debug, Clone, Copy)]
pub struct Camera2D {
    pub position: [f32; 2],      // World position the camera is looking at
    pub viewport_size: [f32; 2], // Screen resolution e.g., [1280.0, 720.0]
    pub zoom: f32,               // zoom factor (1.0 = normal, 2.0 = zoomed in)
}

impl Camera2D {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            position: [0.0, 0.0],
            viewport_size: [width, height],
            zoom: 1.0,
        }
    }

    ///Converts a 2D World Position (in pixels) to Vulkan NDC Coordinates (-1.0 to 1.0)
    pub fn world_to_ndc(&self, world_pos: [f32; 2]) -> [f32; 2] {
        //Distance from camera center
        let rel_x = world_pos[0] - self.position[0];
        let rel_y = world_pos[1] - self.position[1];

        //Scale by viewport dimensions and zoom
        let ndc_x = (rel_x * self.zoom) / (self.viewport_size[0] / 2.0);
        let ndc_y = (rel_y * self.zoom) / (self.viewport_size[1] / 2.0);

        [ndc_x, ndc_y]
    }
    ///Smoothly follow a target (e.g., player position) with linear interpolation (lerp)
    pub fn follow(&mut self, target_po: [f32; 2], smoothness: f32) {
        self.position[0] += (target_po[0] - self.position[0]) * smoothness;
        self.position[1] += (target_po[1] - self.position[1]) * smoothness;
    }
    ///Calculates a column-major MVP matrix mapping world sprite bounds to Vulkan NDC (-1.0 to 1.0)
    pub fn get_model_matrix(&self, sprite_pos: [f32; 2], sprite_size: [f32; 2]) -> [[f32; 4]; 4] {
        let half_w = self.viewport_size[0] * 0.5;
        let half_h = self.viewport_size[1] * 0.5;

        //Relative offset from camera center scaled by zoom
        let rel_x = (sprite_pos[0] - self.position[0]) * self.zoom;
        let rel_y = (sprite_pos[1] - self.position[1]) * self.zoom;

        //Normalize scale and position to [-1.0, 1.0] screen space
        let norm_w = (sprite_size[0] * self.zoom) / half_w;
        let norm_h = (sprite_size[1] * self.zoom) / half_h;

        let norm_x = rel_x / half_w;
        let norm_y = rel_y / half_h;

        //Column-major 4*4 matrix for Vulkan GLSL push constants
        [
            [norm_w, 0.0, 0.0, 0.0],
            [0.0, norm_h, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [norm_x, norm_y, 0.0, 1.0],
        ]
    }
}
