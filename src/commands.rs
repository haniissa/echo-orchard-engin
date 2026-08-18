use ash::vk;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SpritePushConstant {
    pub model_matrix: [[f32; 4]; 4], // 64 bytes
    pub uv_rect: [f32; 4],           // [u_min, v_min, u_max, v_max]
    pub position: [f32; 2],          // X, Y world coordinates
    pub scale: [f32; 2],             // Width, Height scaling
    pub uv_offset: [f32; 2],         // X, Y offset in texture (0.0 to 1.0)
    pub uv_scale: [f32; 2],          // Width,  Height of the sprite frame in texture
}

impl crate::commands::SpritePushConstant {
    //Creates a push constant configured to extract a specific tile from a grid layout sheet
    pub fn from_grid_world(
        world_pos: [f32; 2],
        world_size: [f32; 2], // Sprite size in world pixels, e.g., [64.0, 64.0]
        camera: &crate::camera::Camera2D,
        tile_col: u32,     // Column index(0, 1, 2...)
        tile_row: u32,     // Row index (0, 1, 2...)
        tile_width: u32,   //Pixel width of a single tile (e.g, 16)
        tile_height: u32,  // Pixel height of a single tile (e.g, 16)
        sheet_width: u32,  // Total pixel width of your image file (e.g, 256)
        sheet_height: u32, //Total pixel height of your image file (e.g., 256)
    ) -> Self {
        //Normalize pixel offsets into 0.0 .. 1.0 UV range
        let u_min = (tile_col * tile_width) as f32 / sheet_width as f32;
        let v_min = (tile_row * tile_height) as f32 / sheet_height as f32;
        let u_max = ((tile_col + 1) * tile_width) as f32 / sheet_width as f32;
        let v_max = ((tile_row + 1) * tile_height) as f32 / sheet_height as f32;

        let model = camera.get_model_matrix(world_pos, world_size);

        //1. Transform World Position to NDC screen space via Camera
        let ndc_pos = camera.world_to_ndc(world_pos);

        // 2.Scale sprite size to screen viewport proportion
        let ndc_scale = [
            (world_size[0] * camera.zoom) / (camera.viewport_size[0] / 2.0),
            (world_size[1] * camera.zoom) / (camera.viewport_size[1] / 2.0),
        ];

        //3. Compute texture atlas frame offsets
        //Calculate what fraction of the sheet on single tile occupies
        let u_scale = tile_width as f32 / sheet_width as f32;
        let v_scale = tile_height as f32 / sheet_height as f32;

        //Calculate the starting fraction offset for the requested column and row
        let u_offset = (tile_col * tile_width) as f32 / sheet_width as f32;
        let v_offset = (tile_row * tile_height) as f32 / sheet_height as f32;

        Self {
            model_matrix: model,
            uv_rect: [u_min, v_min, u_max, v_max],
            position: ndc_pos,
            scale: ndc_scale,
            uv_offset: [u_offset, v_offset],
            uv_scale: [u_scale, v_scale],
        }
    }
}
