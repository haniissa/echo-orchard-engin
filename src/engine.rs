use crate::pipeline::{self, PipelineManager};
// use crate::render_pass::{self, create_render_pass};
use crate::commands::SpritePushConstant;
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
        let texture = crate::texture::Texture::load_from_file(
            &vk_context.device,
            &vk_context.instance,
            vk_context.physical_device,
            vk_context.command_pool,
            vk_context.graphics_queue,
            std::path::Path::new(
                // "assets/Entities/Characters/Body_A/Animations/Idle_Base/Idle_Down-Sheet.png",
                "assets/Entities/Characters/Body_A/Animations/Carry_Walk/Carry_Walk-up-side-down.png",
            ),
        );

        let pipeline_manager =
            PipelineManager::create_pipeline(&vk_context.device, vk_context.render_pass, texture);

        Self {
            sdl_context,
            window,
            pipeline_manager,
            vk_context,
        }
    }
    pub fn run(&mut self) {
        // //1.create the persistent state for our player sprite
        // let mut player_sprite = SpritePushConstant {
        //     position: [0.0, 0.0],  //Start right at the screen center
        //     scale: [0.3, 0.3],     //Keep it a reasonable box size Quad size
        //     uv_offset: [0.0, 0.0], //Full sheet for now top-left of the first-frame
        //     uv_scale: [0.25, 1.0], // if the sheet has 4 horizontal framws , only display 1/4 of the width
        // };

        let mut event_pump = self.sdl_context.event_pump().unwrap();
        let mut running: bool = true;

        println!("[SYSTEM]: Simulation Link Established.");

        //Track grid indices dynamically
        let mut player_pos = [0.0, 0.0]; // This tracks your screen position
        let mut tile_column = 0; // This tracks your frame/ animation
        let mut tile_row = 0;
        // let mut w_pressed: bool = false;
        // let mut a_pressed: bool = false;
        // let mut s_pressed: bool = false;
        // let mut d_pressed: bool = false;

        //Your active character asset sheet properties:
        // "Idle_Down-Sheet.png" typically has 4 frames, each 16X16 pixels
        //Your image properties (adjust these to match your exact file's pixel dimensions!)
        let single_tile_size = 64;
        let total_sheet_width = 384; // 4 frames * 64 pixels = 256 width
        // let total_sheet_width = ; // 4 frames * 64 pixels = 256 width
        let total_sheet_height = 192; // 1 frame height = 64 height

        //Calculate maximum columns available on the sheet (256 / 64 = 64)
        let max_columns = total_sheet_width / single_tile_size;

        //✨ animation Timer setup using SDL's clock ticks
        let mut last_animation_time = std::time::Instant::now();
        let animation_speed_ms = std::time::Duration::from_millis(150); // speed change frame every 150 ms

        //✨ Delta Time Tracker Setup
        let mut last_frame_time = std::time::Instant::now();

        //Fixed configuration speed per frame
        let move_speed_per_second = 2.0_f32;

        //Track movement state so we only animate when moving
        let mut is_moving = false;

        while running {
            //Calculate elapsed time for this frame
            let now = std::time::Instant::now();
            let delta_time = now.duration_since(last_frame_time).as_secs_f32();
            last_frame_time = now;
            //Reset movement check for this frame
            is_moving = false;
            //compute dynamic frame speed
            let current_move_step = move_speed_per_second * delta_time;

            //handle input
            //1. Read SDL Keyboard State (Supports diagonal movement and hold-to-walk)
            let keyboard_state = event_pump.keyboard_state();
            // 3. Apply smooth movement otside the event loop
            if keyboard_state.is_scancode_pressed(sdl3::keyboard::Scancode::W) {
                player_pos[1] -= current_move_step;
                tile_row = 2; // Face Up row
                is_moving = true;
            }
            if keyboard_state.is_scancode_pressed(sdl3::keyboard::Scancode::S) {
                player_pos[1] += current_move_step; // Move down
                tile_row = 0; // Face Down row
                is_moving = true;
            }
            //-------there is no left in images------
            if keyboard_state.is_scancode_pressed(sdl3::keyboard::Scancode::A) {
                player_pos[0] -= current_move_step; // Move left
                tile_row = 1; // Face left row
                is_moving = true;
            }
            if keyboard_state.is_scancode_pressed(sdl3::keyboard::Scancode::D) {
                player_pos[0] += current_move_step; // Move Right
                tile_row = 1; // Face Right row
                is_moving = true;
            }

            for event in event_pump.poll_iter() {
                match event {
                    sdl3::event::Event::Quit { .. } => {
                        running = false;
                    }
                    _ => {} //SDL3 Keyboard polling handlers
                            // sdl3::event::Event::KeyDown {
                            //     keycode: Some(key), ..
                            // } => {
                            //     match key {
                            //         sdl3::keyboard::Keycode::W => w_pressed = true, //Move Up (Vulkan Y-down space)
                            //         sdl3::keyboard::Keycode::S => s_pressed = true, //Move down
                            //         sdl3::keyboard::Keycode::A => a_pressed = true, //Move left
                            //         sdl3::keyboard::Keycode::D => d_pressed = true, //Move right

                            //         //use arrow keys to change rows (e.g. changing directions)
                            //         sdl3::keyboard::Keycode::Down => {
                            //             tile_row = (tile_row + 1) % (total_sheet_height / single_tile_size);
                            //         }
                            //         sdl3::keyboard::Keycode::Up => {
                            //             if tile_row > 0 {
                            //                 tile_row -= 1;
                            //             }
                            //         }

                            //         // close the window
                            //         // sdl3::keyboard::Keycode::Y => self.window::,
                            //         _ => {}
                            //     }
                            // }
                            // sdl3::event::Event::KeyUp {
                            //     keycode: Some(key), ..
                            // } => match key {
                            //     sdl3::keyboard::Keycode::W => w_pressed = false,
                            //     sdl3::keyboard::Keycode::S => s_pressed = false,
                            //     sdl3::keyboard::Keycode::A => a_pressed = false,
                            //     sdl3::keyboard::Keycode::D => d_pressed = false,
                            //     _ => {}
                            // },
                            // _ => {}
                }
            }

            //1. handle Automatic Animation Updates
            if is_moving {
                if last_animation_time.elapsed() >= animation_speed_ms {
                    //Step to the next frame column, wrapping around when reaching the edge
                    tile_column = (tile_column + 1) % max_columns;
                    last_animation_time = std::time::Instant::now();
                }
            } else {
                //Stand still frame when not pressing keys
                tile_column = 0;
            }

            //Generate the push constant calculations for this frame dynamically!
            let current_frame_push = SpritePushConstant::from_grid(
                player_pos,
                [0.15, 0.25], // Scale it down so it looks like a proper little sprite/tile!
                tile_column,
                tile_row,
                single_tile_size,
                single_tile_size,
                total_sheet_width,
                total_sheet_height,
            );

            //render
            //Tell Vulkan to kick off the next frame execution
            self.vk_context.draw_frame(
                self.pipeline_manager.pipeline,
                self.pipeline_manager.layout,
                self.pipeline_manager.descriptor_set,
                &current_frame_push,
            );

            //Don't let the engine close while the GPU is working
            unsafe {
                self.vk_context.device.device_wait_idle().unwrap();
            }

            // Game logic and vulkan Draw calls will go here
            // let clear_values = [vk::ClearValue {
            //     color: vk::ClearColorValue {
            //         float32: [0.1, 0.1, 0.1, 1.0],
            //     }, //dark gray
            // }];
        }
        println!("[SYSTEM]: Simulation Terminated.");
    }
}
