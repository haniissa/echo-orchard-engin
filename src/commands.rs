use ash::vk;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SpritePushConstant {
    pub position: [f32; 2],  // X, Y world coordinates
    pub scale: [f32; 2],     // Width, Height scaling
    pub uv_offset: [f32; 2], // X, Y offset in texture (0.0 to 1.0)
    pub uv_scale: [f32; 2],  // Width,  Height of the sprite frame in texture
}

impl crate::commands::SpritePushConstant {
    //Creates a push constant configured to extract a specific tile from a grid layout sheet
    pub fn from_grid(
        screen_pos: [f32; 2],
        screen_scale: [f32; 2],
        tile_x: u32,       // Column index(0, 1, 2...)
        tile_y: u32,       // Row index (0, 1, 2...)
        tile_width: u32,   //Pixel width of a single tile (e.g, 16)
        tile_height: u32,  // Pixel height of a single tile (e.g, 16)
        sheet_width: u32,  // Total pixel width of your image file (e.g, 256)
        sheet_height: u32, //Total pixel height of your image file (e.g., 256)
    ) -> Self {
        //Calculate what fraction of the sheet on single tile occupies
        let u_scale = tile_width as f32 / sheet_width as f32;
        let v_scale = tile_height as f32 / sheet_height as f32;

        //Calculate the starting fraction offset for the requested column and row
        let u_offset = (tile_x * tile_width) as f32 / sheet_width as f32;
        let v_offset = (tile_y * tile_height) as f32 / sheet_height as f32;

        Self {
            position: screen_pos,
            scale: screen_scale,
            uv_offset: [u_offset, v_offset],
            uv_scale: [u_scale, v_scale],
        }
    }
}
