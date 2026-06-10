### Language: Rust (Memory safety without a GC).
### Graphics API: Vulkan (Low-level GPU control).
### Windowing: SDL3 (Handling cross-platform input/windowing)
### Architecture: Entity Component System (ECS)



The correct Vulkan destruction order should be:
   - Framebuffers
   - Render pass
   - Image views
   - Command buffers/pools
   - Semaphores
   - Fences
   - Swapchain
   - Device
   - Instance
