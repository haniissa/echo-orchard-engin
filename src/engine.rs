use sdl3::Sdl;
use sdl3::pixels::Color;
use sdl3::video::Window;

pub struct Engine {
    pub sdl_context: Sdl,
    pub window: Window,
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

        Self {
            sdl_context,
            window,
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
            // Game logic and vulkan Draw calls will go here
        }
        println!("[SYSTEM]: Simulation Terminated.");
    }
}
