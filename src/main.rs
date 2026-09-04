// mod mode;
// use mode::{Engine, VulkanContext};
mod camera;
mod commands;
mod engine;
mod physics;
mod pipeline;
mod player;
mod render_pass;
mod texture;
mod tilemap;
mod vertex;
mod vulkan_context;

use ash::{Device, vk};
use engine::Engine;
use vulkan_context::VulkanContext;

fn main() {
    env_logger::init();
    println!("[SYSTEM]: Initializing Debugger Interface...");
    let mut engine = Engine::new("Project: RE-WRITE", 800, 600);

    //2. Start Graphics (Vulkan)
    println!("[SYSTEM]: Loading Vulkan Context...");
    // let _vk_context = VulkanContext::new(&engine.window);

    //This is the hearbeat of your game
    engine.run();
}
