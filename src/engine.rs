use crate::pipeline::{self, PipelineManager};
// use crate::render_pass::{self, create_render_pass};
use crate::camera::Camera2D;
use crate::commands::SpritePushConstant;
use crate::physics::{AABB, check_wall_collision};
use crate::tilemap::{MAP_HEIGHT, MAP_WIDTH, SAMPLE_MAP, TILE_SIZE};
use crate::vulkan_context::{self, VulkanContext};

use ash::vk;
use sdl3::Sdl;
use sdl3::libc::time;
use sdl3::pixels::Color;
use sdl3::sys::keyboard;
use sdl3::video::Window;

pub struct Engine {
    pub sdl_context: Sdl,
    pub window: Window,
    pub pipeline_manager: PipelineManager,
    pub vk_context: VulkanContext,
    //✨ Store descriptor sets for each texture
    pub player_descriptor_set: ash::vk::DescriptorSet,
    pub tileset_descriptor_set: ash::vk::DescriptorSet,
    pub tileset_texture: crate::texture::Texture, // stroe texture here
}

impl Engine {
    pub fn new(title: &str, width: u32, height: u32) -> Self {
        let sdl_context = sdl3::init().expect("Failed to init SDL3");
        let video_subsystem = sdl_context.video().expect("Failed to init Video");

        let window = video_subsystem
            .window(title, width, height)
            .vulkan() //CRITICAL : This tells SDL3 we are using Vulkan
            .build()
            .expect("Failed to create window");

        let vk_context = VulkanContext::new(&window);

        //load a texture first
        let texture_player = crate::texture::Texture::load_from_file(
            &vk_context.device,
            &vk_context.instance,
            vk_context.physical_device,
            vk_context.command_pool,
            vk_context.graphics_queue,
            std::path::Path::new(
                "assets/Entities/Characters/Body_A/Animations/Carry_Walk/Carry_Walk-up-side-down.png",
            ),
        );

        let pipeline_manager = PipelineManager::create_pipeline(
            &vk_context.device,
            vk_context.render_pass,
            texture_player,
        );
        let player_descriptor_set = pipeline_manager.descriptor_set;

        let texture_tilset = crate::texture::Texture::load_from_file(
            &vk_context.device,
            &vk_context.instance,
            vk_context.physical_device,
            vk_context.command_pool,
            vk_context.graphics_queue,
            std::path::Path::new("assets/Environment/Tilesets/Dungeon_Tiles.png"),
        );
        //allocate descriptor set for tileset using the SAME pipeline_manager
        let tileset_descriptor_set = pipeline_manager.create_extra_descriptor_set(&texture_tilset);

        Self {
            sdl_context,
            window,
            pipeline_manager,
            vk_context,
            player_descriptor_set,
            tileset_descriptor_set,
            tileset_texture: texture_tilset, // keep alive
        }
    }
    pub fn run(&mut self) {
        let mut event_pump = self.sdl_context.event_pump().unwrap();
        let mut running: bool = true;

        //1. Calculate desired movement vectors for this frame
        let mut move_dx = 0.0_f32;
        let mut mvoe_dy = 0.0_f32;

        println!("[SYSTEM]: Simulation Link Established.");

        //Track grid indices dynamically
        //✨ Initialize 2D Camera matching window size (e.g. 1280 x 720)
        let mut camera = Camera2D::new(1280.0, 720.0);
        camera.zoom = 2.0; //Zoom in 2x for a nice pixel art retro feel!

        //✨ Player world position in PIXELS (start at X: 0, Y:0)
        let mut player_pos = [-96.0_f32, -96.0f32];

        let mut tile_column = 0; // This tracks your frame/ animation
        let mut tile_row = 0;

        //Your active character asset sheet properties:
        // "Idle_Down-Sheet.png" typically has 4 frames, each 16X16 pixels
        //Your image properties (adjust these to match your exact file's pixel dimensions!)
        let single_tile_size = 64;
        let total_sheet_width = 384; // 4 frames * 64 pixels = 256 width
        let total_sheet_height = 192; // 1 frame height = 64 height

        //Calculate maximum columns available on the sheet (256 / 64 = 64)
        let max_columns = total_sheet_width / single_tile_size;

        //✨ animation Timer setup using SDL's' clock ticks
        let mut last_animation_time = std::time::Instant::now();
        let animation_speed_ms = std::time::Duration::from_millis(150); // speed change frame every 150 ms
        //✨ Delta Time Tracker Setup
        let mut last_frame_time = std::time::Instant::now();

        //Fixed configuration speed per frame
        let move_speed_per_second = 200.0_f32;

        //Track movement state so we only animate when moving
        let mut is_moving = false;
        let mut flip_x:bool = false;

        while running {
            //Calculate elapsed time for this frame
            let now = std::time::Instant::now();
            let delta_time = now.duration_since(last_frame_time).as_secs_f32();
            last_frame_time = now;
            //Reset movement check for this frame
            is_moving = false;
            //compute dynamic frame speed
            let current_move_step = move_speed_per_second * delta_time;

            //1.Calculate desired movement vectors for this frame
            let mut move_dx = 0.0_f32;
            let mut move_dy = 0.0_f32;


            for event in event_pump.poll_iter() {
                if let sdl3::event::Event::Quit { .. } = event {
                    running = false;
                }
            }
            //handle input
            //1. Read SDL Keyboard State (Supports diagonal movement and hold-to-walk)
            let keyboard_state = event_pump.keyboard_state();
            // 3. Apply smooth movement outside the event loop
            if keyboard_state.is_scancode_pressed(sdl3::keyboard::Scancode::W) {
                // move_dy -= current_move_step;
                move_dy -= 1.0;
                tile_row = 2; // Face Up row
                is_moving = true;
            }
            if keyboard_state.is_scancode_pressed(sdl3::keyboard::Scancode::S) {
                // move_dy += current_move_step; // Move down
                move_dy += 1.0; // Move down
                tile_row = 0; // Face Down row
                is_moving = true;
            }
            //-------there is no left in images------
            if keyboard_state.is_scancode_pressed(sdl3::keyboard::Scancode::A) {
                // move_dx -= current_move_step; // Move left
                move_dx -= 1.0; // Move left
                tile_row = 1; // Face left row
                is_moving = true;
                flip_x = true; // Flip UVs horizontally for left
            }
            if keyboard_state.is_scancode_pressed(sdl3::keyboard::Scancode::D) {
                // move_dx += current_move_step; // Move Right
                move_dx += 1.0; // Move Right
                tile_row = 1; // Face Right row
                is_moving = true;
                flip_x = false;
            }
            //✨ Fix 1: Normalize diagonal velociy vector
            if move_dx != 0.0 || move_dy != 0.0 {
                let len = (move_dx * move_dx + move_dy * move_dy).sqrt();
                move_dx = (move_dx / len) * current_move_step;
                move_dy = (move_dy / len) * current_move_step;
            }

            //PLayer hitbox dimensions (slightly smaller than 64x64 so movement feels responsive)
            let player_size = 48.0;
            // let offset = (64.0 - player_size) / 2.0;
            //=======================================
            // 2. Axis-Separated Collision Resolution (Wall Sliding)
            //=======================================
            //---------Test X-Axis Movement First----
            if move_dx != 0.0 {
                let next_x_box = AABB::new(
                    (player_pos[0] - player_size / 2.0) + move_dx,
                    player_pos[1] - player_size / 2.0,
                    player_size,
                    player_size,
                );
                if !check_wall_collision(next_x_box) {
                    player_pos[0] += move_dx; // X  path is clear!
                }
            }

            //-----Test Y-Axis Movement Second ---------
            if move_dy != 0.0 {
                let next_y_box = AABB::new(
                    player_pos[0] - player_size / 2.0,
                    (player_pos[1] - player_size / 2.0) + move_dy,
                    player_size,
                    player_size,
                );
                if !check_wall_collision(next_y_box) {
                    player_pos[1] += move_dy; // Y path is clear!
                }
            }

            //✨ Make camera smoothly track the player position! (0.1 = smooth inertia)
            camera.follow(player_pos, 0.1);

            //1. handle Automatic Animation Updates
            if is_moving {
                // println!("[DEBUG] Player moving to pos: {:?}", player_pos);
                if last_animation_time.elapsed() >= animation_speed_ms {
                    //Step to the next frame column, wrapping around when reaching the edge
                    tile_column = (tile_column + 1) % max_columns;
                    last_animation_time = std::time::Instant::now();
                }
            } else {
                //Stand still frame when not pressing keys
                tile_column = 0;
            }
            //=======================================
            // 1. DRAW Tilemap Background
            // ======================================
            // Create a vector to collect all draw calls for this frame
            let mut floor_sprites = Vec::new();
            let mut y_sorted_sprites: Vec<(f32, SpritePushConstant, ash::vk::DescriptorSet)> = Vec::new();



            //Y-Sorting for proper 2D depth perspective
            // y_sorted_sprites.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());

            for y in 0..MAP_HEIGHT {
                for x in 0..MAP_WIDTH {
                    let tile_type = SAMPLE_MAP[y][x];

                    //Calculate world position for this tile
                    // Centering the grid around (0,0) so player starts in the middle!
                    let tile_world_pos = [
                        (x as f32 * TILE_SIZE) - ((MAP_WIDTH as f32 * TILE_SIZE) / 2.0),
                        (y as f32 * TILE_SIZE) - ((MAP_HEIGHT as f32 * TILE_SIZE) / 2.0),
                    ];

                    if tile_type == 0 {
                        //Floor (Always drawn first)
                        let tile_push = SpritePushConstant::from_grid_world(
                            tile_world_pos,
                            [TILE_SIZE, TILE_SIZE],
                            &camera,
                            4, 1, 16, 16,
                            self.tileset_texture.width,
                            self.tileset_texture.height,
                        );
                        floor_sprites.push(tile_push);
                    }else{
                        //Wall (Add to Y-sorting list using bottom edge world Y coordinate)
                        let tile_push = SpritePushConstant::from_grid_world(
                            tile_world_pos,
                            [TILE_SIZE, TILE_SIZE],
                            &camera,
                            0, 1, 16, 16,
                            self.tileset_texture.width,
                            self.tileset_texture.height,
                        );
                        let y_depth = tile_world_pos[1] + (TILE_SIZE / 2.0);
                        y_sorted_sprites.push(
                            (y_depth, tile_push,self.tileset_descriptor_set)
                        );
                    }
                }
            }
            //===============================
            // 2. Draw Player (Character Texture)
            //===============================
            let mut player_push = SpritePushConstant::from_grid_world(
                player_pos,
                [64.0, 64.0],
                &camera,
                tile_column,
                tile_row,
                single_tile_size,
                single_tile_size,
                total_sheet_width,
                total_sheet_height,
            );

            //Flip UV bounds horizontally if moving left
            if flip_x {
                let u_min = player_push.uv_rect[0];
                let u_max = player_push.uv_rect[2];
                player_push.uv_rect[0] = u_max;
                player_push.uv_rect[2] = u_min;
            }
            let player_y_depth = player_pos[1] + 24.0; //Fett depth offset
            y_sorted_sprites.push((player_y_depth, player_push, self.player_descriptor_set));

            //Sort objects by Y position (objects higher up on screen drawn first)
            y_sorted_sprites.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());

            //Collect final batches into rendering buffers
            let sorted_pushed: Vec<SpritePushConstant> = y_sorted_sprites.iter().map(|item| item.1).collect();

            //Combine: tiles first (background), player last (on top)
            //Render Player Batch with PLAYER Descriptor Set!
            self.vk_context.draw_frame(
                self.pipeline_manager.pipeline,
                self.pipeline_manager.layout,
                self.player_descriptor_set,
                &[
                    (self.tileset_descriptor_set, &floor_sprites),
                    (self.player_descriptor_set, &sorted_pushed),
                ],
            );

            //Don't let the engine close while the GPU is working
            unsafe {
                self.vk_context.device.device_wait_idle().unwrap();
            }
        }
        println!("[SYSTEM]: Simulation Terminated.");
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        unsafe {
            let _ = self.vk_context.device.device_wait_idle();
            //clean up custom loaded textures[cite: 9]
            self.tileset_texture.destroy(&self.vk_context.device);
            println!("[SYSTEM]: Vulkan resources cleanly dropped.");
        }
    }
}
