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


---
Here is an evaluation of where your engine stands and what core features you need to add next to support your game assets:
Why it's not quite ready yet (The Missing Pieces)

    No Sprite batching or Instancing (Drawing Multiple Tiles)

        Current State: Your draw call in vulkan_context.rs is hardcoded to draw exactly one quad (cmd_draw(..., 4, 1, 0, 0)).

        What's missing: To build a map using your assets/Environment/Tilesets/ directory, you need to draw hundreds of tiles per frame. If you try to make a separate draw call for every single tile, Vulkan will choke. You need to implement Instanced Rendering or a Dynamic Vertex Buffer where you can pass an array of tile positions and their texture coordinates to a single draw call.

    No Texture Atlas / UV Coordinate Animation

        Current State: Your vertices are likely mapped to show the entire image file across the quad, which is why your whole tileset sheet is visible at once.

        What's missing: To animate an orc from assets/Entities/Mobs/Orc Crew/ or a character from Body_A/Animations/Walk_Base/, you can't display the whole sheet. You need to pass UV coordinates (sub-rectangles of the texture) into your shader via Push Constants or Uniform Buffers so the engine knows to only draw, for example, frame 1 of the walking animation, and then flip to frame 2 on the next frame.

    No Camera or Transform Matrices (Positioning & Scale)

        Current State: The quad position is completely hardcoded into the vertex array. If you want to move a character, you can't.

        What's missing: You need a Camera system and 2D Transform Matrices (Position, Rotation, Scale). These are usually sent to the vertex shader via Push Constants (which are incredibly fast in Vulkan) so you can tell the shader: "Draw this sprite at X: 50, Y: 120 with a scale of 2.0."

    No Delta-Time Frame Independent Movement

        Current State: Your loop runs as fast as your screen's refresh rate (V-Sync FIFO present mode).

        What's missing: Game logic needs a clock (std::time::Instant). If an orc moves, its speed must be multiplied by delta_time so it moves at the exact same speed whether the game is running at 60 FPS or 144 FPS.

Roadmap: How to get it Game-Ready

You don't need to build a massive engine before writing gameplay. You can build it incrementally. Here is the best order to tackle this:
Step 1: Add Push Constants for Position and UV Scaling

Modify your PipelineLayout to accept a small struct of data called Push Constants. This will let you send a position vector and a uv_offset vector directly to your shaders for each item you draw without rebuilding descriptor sets. This will let you isolate a single tile or a single animation frame.
Step 2: Implement a simple Orthographic Camera

Right now, you are working in Vulkan's raw NDC space (-1.0 to 1.0). You want to map this to a 2D pixel coordinate space (e.g., 0 to 1280 width, 0 to 720 height). A 2D orthographic projection matrix will make handling your game world coordinates intuitive.
