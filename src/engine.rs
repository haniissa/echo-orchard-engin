use crate::pipeline::{self, PipelineManager};
// use crate::render_pass::{self, create_render_pass};
use crate::commands::SpritePushConstant;
use crate::vulkan_context::{self, VulkanContext};

use ash::vk;
use sdl3::Sdl;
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
                "assets/Entities/Characters/Body_A/Animations/Idle_Base/Idle_Down-Sheet.png",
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

        //Fixed configuration speed per frame
        let move_speed = 0.02_f32;

        //Track grid indices dynamically
        let mut player_pos = [0.0, 0.0]; // This tracks your screen position
        let mut tile_column = 0; // This tracks your frame/ animation
        let mut tile_row = 0;

        //Your active character asset sheet properties:
        // "Idle_Down-Sheet.png" typically has 4 frames, each 16X16 pixels
        //Your image properties (adjust these to match your exact file's pixel dimensions!)
        let single_tile_size = 16;
        let total_sheet_width = 64; // 4 frames * 16 pixels = 64 width
        let total_sheet_height = 64; // 1 frame height = 16 height

        while running {
            for event in event_pump.poll_iter() {
                match event {
                    sdl3::event::Event::Quit { .. } => {
                        running = false;
                    }
                    //SDL3 Keyboard polling handlers
                    sdl3::event::Event::KeyDown {
                        keycode: Some(key), ..
                    } => {
                        match key {
                            sdl3::keyboard::Keycode::W => player_pos[1] -= move_speed, //Move Up (Vulkan Y-down space)
                            sdl3::keyboard::Keycode::S => player_pos[1] += move_speed, //Move down
                            sdl3::keyboard::Keycode::A => player_pos[0] -= move_speed, //Move left
                            sdl3::keyboard::Keycode::D => player_pos[0] += move_speed, //Move right

                            //✨ Use Left/Right Arrow keys to switch which tile image frame you see!
                            sdl3::keyboard::Keycode::Right => tile_column = (tile_column + 1) % 4, // loop between frames 0-3
                            sdl3::keyboard::Keycode::Left => {
                                if tile_column > 0 {
                                    tile_column -= 1;
                                } else {
                                    tile_column = 3;
                                }
                            }
                            sdl3::keyboard::Keycode::Down => tile_row += 1,
                            sdl3::keyboard::Keycode::Up => {
                                if tile_row > 0 {
                                    tile_row -= 1;
                                }
                            }

                            // close the window
                            // sdl3::keyboard::Keycode::Y => self.window::,
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }

            //Generate the push constant calculations for this frame dynamically!
            let current_frame_push = SpritePushConstant::from_grid(
                player_pos,
                [0.2, 0.2], // Scale it down so it looks like a proper little sprite/tile!
                tile_column,
                tile_row,
                single_tile_size,
                single_tile_size,
                total_sheet_width,
                total_sheet_height,
            );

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
            let clear_values = [vk::ClearValue {
                color: vk::ClearColorValue {
                    float32: [0.1, 0.1, 0.1, 1.0],
                }, //dark gray
            }];

            // let render_pass_begin_info = vk::RenderPassBeginInfo::builder()
            //     .render_pass(self.vk_context.render_pass)
            //     .framebuffer(self.vk_context.framebuffers[0]) // Get first framebuffer
            //     .render_area(vk::Rect2D {
            //         offset: vk::Offset2D { x: 0, y: 0 },
            //         extent: self.vk_context.swapchain_extent, // from your vulkanContext
            //     })
            //     .clear_values(&clear_values);
        }
        println!("[SYSTEM]: Simulation Terminated.");
    }
}
