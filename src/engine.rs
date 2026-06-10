use crate::pipeline::{self, PipelineManager};
// use crate::render_pass::{self, create_render_pass};
use crate::vulkan_context::{self, VulkanContext};

use ash::vk;
use sdl3::Sdl;
use sdl3::pixels::Color;
use sdl3::video::Window;

pub struct Engine {
    pub sdl_context: Sdl,
    pub window: Window,
    pub vk_context: VulkanContext,
    pub pipeline_manager: PipelineManager,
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

        let pipeline_manager =
            PipelineManager::create_pipeline(&vk_context.device, vk_context.render_pass);

        Self {
            sdl_context,
            window,
            vk_context,
            pipeline_manager,
        }
    }
    pub fn run(&mut self) {
        let mut event_pump = self.sdl_context.event_pump().unwrap();
        let mut running: bool = true;

        println!("[SYSTEM]: Simulation Link Established.");

        while running {
            if let Some(event) = event_pump.poll_event() {
                match event {
                    sdl3::event::Event::Quit { .. } => running = false,
                    _ => {}
                }
            }
            //Tell Vulkan to kick off the next frame execution
            let pipeline = self.pipeline_manager.pipeline;
            self.vk_context.draw_frame(pipeline);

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

            let render_pass_begin_info = vk::RenderPassBeginInfo::builder()
                .render_pass(self.vk_context.render_pass)
                .framebuffer(self.vk_context.framebuffers[0]) // Get first framebuffer
                .render_area(vk::Rect2D {
                    offset: vk::Offset2D { x: 0, y: 0 },
                    extent: self.vk_context.swapchain_extent, // from your vulkanContext
                })
                .clear_values(&clear_values);
        }
        println!("[SYSTEM]: Simulation Terminated.");
    }
}
