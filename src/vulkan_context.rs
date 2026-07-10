use ash::{
    Entry, Instance,
    extensions::khr::Swapchain,
    vk::{self, Framebuffer, Handle},
};
use image::buffer;
use sdl3::{surface, video::VkInstance};
use std::ffi::CString;

use crate::commands::SpritePushConstant;
use crate::{pipeline, vertex::VERTICES};

pub struct VulkanContext {
    pub entry: Entry,
    pub instance: Instance,
    pub device: ash::Device,
    pub physical_device: vk::PhysicalDevice,
    pub surface: vk::SurfaceKHR,
    pub swapchain_loader: Swapchain, //The `Functions` for swapchain
    pub surface_loader: ash::extensions::khr::Surface,
    pub swapchain_images: Vec<vk::Image>, // The Glasses
    pub swapchain_image_views: Vec<vk::ImageView>,
    pub swapchain_format: vk::Format,
    pub swapchain_extent: vk::Extent2D,
    pub swapchain: vk::SwapchainKHR,
    pub command_buffer: vk::CommandBuffer,
    pub framebuffers: Vec<vk::Framebuffer>,
    pub render_pass: vk::RenderPass,
    pub image_available_semaphore: vk::Semaphore,
    pub render_finished_semaphore: vk::Semaphore,
    pub in_flight_fence: vk::Fence,
    pub graphics_queue: vk::Queue,
    pub command_pool: vk::CommandPool,
    pub vertex_buffer: vk::Buffer,
    pub vertex_buffer_memory: vk::DeviceMemory,
    // pub pipeline_layout: vk::PipelineLayout,
    // pub descriptor_pool: vk::DescriptorPool,
    // pub descriptor_set: vk::DescriptorSet,
}

impl VulkanContext {
    pub fn new(window: &sdl3::video::Window) -> Self {
        let entry = unsafe { Entry::load().expect("Failed to load Vulkan symbols") };

        //1. Define the App Info (Narrative touch!)
        let app_name = CString::new("Echo Orchard").unwrap();
        let engine_name = CString::new("Rewrite Engine").unwrap();
        let app_info = vk::ApplicationInfo::builder()
            .application_name(&app_name)
            .engine_name(&engine_name)
            .api_version(vk::API_VERSION_1_3);
        //2. Get required extensions from SDL3
        //this is a "Senior" move: SDL3 knows what Vulkan extensions the OS needs.
        let extension_names = window.vulkan_instance_extensions().unwrap();

        //Convert each String to a CString, then collect raw pointers
        let extension_cstrings: Vec<CString> = extension_names
            .iter()
            .map(|name| CString::new(name.as_str()).unwrap())
            .collect();

        let extension_ptr: Vec<*const i8> =
            extension_cstrings.iter().map(|cs| cs.as_ptr()).collect();

        let layer_names = [std::ffi::CString::new("VK_LAYER_KHRONOS_validation").unwrap()];
        let layer_names_ptrs: Vec<*const i8> =
            layer_names.iter().map(|name| name.as_ptr()).collect();

        let create_info = vk::InstanceCreateInfo::builder()
            .application_info(&app_info)
            .enabled_layer_names(&layer_names_ptrs) // this is the key
            .enabled_extension_names(&extension_ptr);

        let instance = unsafe {
            entry
                .create_instance(&create_info, None)
                .expect("Failed to create Vulkan Instance")
        };

        let surface_loader = ash::extensions::khr::Surface::new(&entry, &instance);

        // let surface_handle = unsafe {
        //     window
        //         .vulkan_create_surface(instance.handle().as_raw() as VkInstance)
        //         .expect("Failed to create Surface")
        // };

        // let surface = vk::SurfaceKHR::from_raw(surface_handle as u64);

        let raw_instance_ptr = instance.handle().as_raw();

        let surface_handle = unsafe {
            window
                .vulkan_create_surface(raw_instance_ptr as VkInstance)
                .expect("Failed to create Surface")
        };

        //Extract the raw bits from SDL3's surface wrapper so ash can ingest it
        let raw_surface_bits = surface_handle as u64;
        let surface = vk::SurfaceKHR::from_raw(raw_surface_bits);

        let physical_device = Self::pick_physical_device(&instance);

        //we need a Graphics Queue to draw our pixels
        let queue_priorities = [1.0_f32];
        let queue_create_info = vk::DeviceQueueCreateInfo::builder()
            .queue_family_index(0) // We'll refine this later with proper family searching
            .queue_priorities(&queue_priorities);

        //1. Define the required device extension name string
        let device_extensions = [ash::extensions::khr::Swapchain::name().as_ptr()];

        let device_create_info = vk::DeviceCreateInfo::builder()
            .queue_create_infos(std::slice::from_ref(&queue_create_info))
            .enabled_extension_names(&device_extensions);

        let device = unsafe {
            instance
                .create_device(physical_device, &device_create_info, None)
                .expect("failed to create Logical Device")
        };

        //Get the handle to the Graphics Queue
        let graphics_queue = unsafe {
            device.get_device_queue(0, 0) // queue_family_index: 0, queue_index:0
        };

        let swapchain_loader = Swapchain::new(&instance, &device);

        let capabilities = unsafe {
            surface_loader
                .get_physical_device_surface_capabilities(physical_device, surface)
                .expect("Failed to get surface  capabilities")
        };

        // Build the swap-chain
        let swapchain_extent = vk::Extent2D {
            width: capabilities.current_extent.width,
            height: capabilities.current_extent.height,
        }; //Match your window

        let swapchain_format = vk::Format::B8G8R8A8_UNORM;

        let create_info = vk::SwapchainCreateInfoKHR::builder()
            .surface(surface)
            .min_image_count(2) // Double buffering
            .image_format(swapchain_format)
            .image_color_space(vk::ColorSpaceKHR::SRGB_NONLINEAR)
            .image_extent(swapchain_extent)
            .image_array_layers(1)
            .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
            .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
            .pre_transform(vk::SurfaceTransformFlagsKHR::IDENTITY)
            .composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE)
            .present_mode(vk::PresentModeKHR::FIFO) // V-Sync
            .clipped(true);

        let swapchain = unsafe {
            swapchain_loader
                .create_swapchain(&create_info, None)
                .expect("Failed to create swapchain")
        };

        let swapchain_images = unsafe {
            swapchain_loader
                .get_swapchain_images(swapchain)
                .expect("Failed to get swapchain images")
        };

        //3. Create the Surface (The Bridge)
        //SDL3 handles the platform-specific (Window11) surface creation

        // Create image views for each swap-chain image
        let swapchain_image_views: Vec<vk::ImageView> = swapchain_images
            .iter()
            .map(|&image| {
                let create_view_info = vk::ImageViewCreateInfo::builder()
                    .image(image)
                    .view_type(vk::ImageViewType::TYPE_2D)
                    .format(vk::Format::B8G8R8A8_UNORM) // Must match swapchain format
                    .subresource_range(
                        vk::ImageSubresourceRange::builder()
                            .aspect_mask(vk::ImageAspectFlags::COLOR)
                            .base_mip_level(0)
                            .level_count(1)
                            .base_array_layer(0)
                            .layer_count(1)
                            .build(),
                    );
                unsafe {
                    device
                        .create_image_view(&create_view_info, None)
                        .expect("Failed to create Image View")
                }
            })
            .collect();

        //Create Render Pass
        let render_pass = crate::render_pass::create_render_pass(&device, swapchain_format);

        //we need to know which queue family supports graphics
        let queue_family_index = 0; // we assume 0 for now

        let pool_info = vk::CommandPoolCreateInfo::builder()
            .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER) // allows us to reuse the buffer
            .queue_family_index(queue_family_index);

        let command_pool = unsafe {
            device
                .create_command_pool(&pool_info, None)
                .expect("Failed to create Command Pool")
        };

        let alloc_info = vk::CommandBufferAllocateInfo::builder()
            .command_pool(command_pool)
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_buffer_count(1);

        let command_buffer = unsafe { device.allocate_command_buffers(&alloc_info).unwrap()[0] };

        let framebuffers: Vec<vk::Framebuffer> = swapchain_image_views
            .iter()
            .map(|&image_view| {
                let attachments = [image_view];

                let framebuffer_info = vk::FramebufferCreateInfo::builder()
                    .render_pass(render_pass) // Links the bluprint to this canvas
                    .attachments(&attachments) // Attaches the actual swapchain image
                    .width(swapchain_extent.width) // must match swapchain width
                    .height(swapchain_extent.height) // Must match swapchain height
                    .layers(1);
                unsafe {
                    device
                        .create_framebuffer(&framebuffer_info, None)
                        .expect("Failed to Framebuffer")
                }
            })
            .collect();

        let semaphore_info = vk::SemaphoreCreateInfo::default();
        let fence_info = vk::FenceCreateInfo::builder().flags(vk::FenceCreateFlags::SIGNALED); // Start signaled so our first frame doesn't freeze waiting for nothing

        let image_available_semaphore =
            unsafe { device.create_semaphore(&semaphore_info, None).unwrap() };
        let render_finished_semaphore =
            unsafe { device.create_semaphore(&semaphore_info, None).unwrap() };
        let in_flight_fence = unsafe { device.create_fence(&fence_info, None).unwrap() };

        let buffer_size =
            (std::mem::size_of::<crate::vertex::Vertex>() * VERTICES.len()) as vk::DeviceSize;

        //We use HOST_VISIBLE (so the CPU can write to it) and HOST_COHERENT (so changes flush instantly)
        let (vertex_buffer, vertex_buffer_memory) = Self::create_buffer(
            &device,
            &instance,
            physical_device,
            buffer_size,
            vk::BufferUsageFlags::VERTEX_BUFFER,
            vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
        );
        //🗺️ Map the
        // GPU memory so the CPU can write to it
        unsafe {
            let data_ptr = device
                .map_memory(
                    vertex_buffer_memory,
                    0,
                    buffer_size,
                    vk::MemoryMapFlags::empty(),
                )
                .unwrap();

            //copy the Rust array directly into th eraw GPmemory pointer
            std::ptr::copy_nonoverlapping(VERTICES.as_ptr(), data_ptr as *mut _, VERTICES.len());
            device.unmap_memory(vertex_buffer_memory);
        }

        Self {
            entry,
            instance,
            device,
            physical_device,
            surface,
            swapchain_loader,
            swapchain_images,
            swapchain_image_views,
            swapchain_format,
            swapchain_extent,
            swapchain,
            command_buffer,
            framebuffers,
            render_pass,
            image_available_semaphore,
            render_finished_semaphore,
            in_flight_fence,
            graphics_queue,
            command_pool,
            surface_loader,
            vertex_buffer,
            vertex_buffer_memory,
            // pipeline_layout,
            // descriptor_pool,
            // descriptor_set,
        }
    }
    //Helper: pick a physical device that supports the given surface
    pub fn pick_physical_device(instance: &ash::Instance) -> vk::PhysicalDevice {
        let devices = unsafe { instance.enumerate_physical_devices().unwrap() };

        devices
            .into_iter()
            .find(|device| {
                let props = unsafe { instance.get_physical_device_properties(*device) };
                //We prefer Discrete GPUs for performance
                props.device_type == vk::PhysicalDeviceType::DISCRETE_GPU
                    || props.device_type == vk::PhysicalDeviceType::INTEGRATED_GPU
            })
            .expect("No suitable GPU found!")
    }
    //Helper: create a shader module from SPIR-V bytes
    pub fn create_shader_module(device: &ash::Device, bytes: &[u8]) -> vk::ShaderModule {
        //Vulkan expects 4-byte (u32) alignment for SPIR-V
        let shader_code = ash::util::read_spv(&mut std::io::Cursor::new(bytes))
            .expect("Failed to read SPIR-V code");

        let create_info = vk::ShaderModuleCreateInfo::builder().code(&shader_code);

        unsafe {
            device
                .create_shader_module(&create_info, None)
                .expect("Failed to create shader module")
        }
    }

    pub fn draw_frame(
        &mut self,
        active_pipeline: vk::Pipeline,
        pipeline_layout: vk::PipelineLayout,
        descriptor_set: vk::DescriptorSet,
        sprite_data: &crate::commands::SpritePushConstant, // accept dynamic data here
    ) {
        unsafe {
            // 1. Wait until the GPU is done with this command buffer from the last frame
            self.device
                .wait_for_fences(&[self.in_flight_fence], true, u64::MAX)
                .unwrap();
            self.device.reset_fences(&[self.in_flight_fence]).unwrap();

            //2. Acquire an image from the swapchain
            // this returns the index of the Framebuffer we are allowed to use
            let (image_index, _) = self
                .swapchain_loader
                .acquire_next_image(
                    self.swapchain,
                    u64::MAX,
                    self.image_available_semaphore,
                    vk::Fence::null(),
                )
                .unwrap();

            //3. Reset our command buffer so we can record fresh layout layout commands
            self.device
                .reset_command_buffer(self.command_buffer, vk::CommandBufferResetFlags::empty())
                .unwrap();

            //4. Begin Recording
            let begin_info = vk::CommandBufferBeginInfo::builder()
                .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
            self.device
                .begin_command_buffer(self.command_buffer, &begin_info)
                .unwrap();

            //5. Setup Clear Color (Dark Glitch Gray)
            let clear_values = [vk::ClearValue {
                color: vk::ClearColorValue {
                    float32: [0.12, 0.12, 0.14, 1.0],
                },
            }];

            //6. Begin RenderPass
            let render_pass_info = vk::RenderPassBeginInfo::builder()
                .render_pass(self.render_pass)
                .framebuffer(self.framebuffers[image_index as usize]) // Pick the correct canvas image
                .render_area(vk::Rect2D {
                    offset: vk::Offset2D { x: 0, y: 0 },
                    extent: self.swapchain_extent,
                })
                .clear_values(&clear_values);

            self.device.cmd_begin_render_pass(
                self.command_buffer,
                &render_pass_info,
                vk::SubpassContents::INLINE,
            );
            // [FUTURE HOME OF YOUR DRAW_TILE CALLS]
            // Bind graphics pipeline
            self.device.cmd_bind_pipeline(
                self.command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                active_pipeline,
            );
            //Bind vertex buffers
            let vertex_buffers = [self.vertex_buffer];
            let offsets = [0];
            self.device
                .cmd_bind_vertex_buffers(self.command_buffer, 0, &vertex_buffers, &offsets);

            //Bind our texture descriptor set to Set 0
            self.device.cmd_bind_descriptor_sets(
                self.command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                pipeline_layout,
                0,
                &[descriptor_set],
                &[],
            );

            //Let's configure a push constant to test a single segment of your tileset sheet:
            // let test_sprite = crate::commands::SpritePushConstant {
            //     position: [-0.5, -0.5], // Position on screen
            //     scale: [0.5, 0.5],      // make it half size
            //     uv_offset: [0.0, 0.0],  //Top-left corner of the asset sheet
            //     uv_scale: [0.25, 0.25], //Crop it to show only 1/16th of the sheet area
            // };

            //Convert your struct to raw bytes and push it to the command pipline
            //Convert dynamic player sprite data to taw bytes and push it
            let push_bytes = std::slice::from_raw_parts(
                sprite_data as *const _ as *const u8,
                std::mem::size_of::<crate::commands::SpritePushConstant>(),
            );

            self.device.cmd_push_constants(
                self.command_buffer,
                pipeline_layout,
                vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT,
                0,
                push_bytes,
            );
            //ISSUE the DRAW CALL!
            //4 vertices, 1 instance, starting at vertex 0, instance 0
            self.device.cmd_draw(self.command_buffer, 4, 1, 0, 0);

            // 7. end RenderPass & Stop Recording
            self.device.cmd_end_render_pass(self.command_buffer);
            self.device.end_command_buffer(self.command_buffer).unwrap();

            //8. submit the commands to the Graphics Queue
            let wait_semaphores = [self.image_available_semaphore];
            let wait_stages = [vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT];
            let signal_semaphores = [self.render_finished_semaphore];
            let command_buffers = [self.command_buffer];

            let submit_info = vk::SubmitInfo::builder()
                .wait_semaphores(&wait_semaphores)
                .wait_dst_stage_mask(&wait_stages)
                .command_buffers(&command_buffers)
                .signal_semaphores(&signal_semaphores);

            self.device
                .queue_submit(
                    self.graphics_queue,
                    &[submit_info.build()],
                    self.in_flight_fence,
                )
                .unwrap();

            //9. Present the finished image back onto your Window screen!
            //- Present to screen
            let swapchains = [self.swapchain];
            let image_indices = [image_index];
            let present_info = vk::PresentInfoKHR::builder()
                .wait_semaphores(&signal_semaphores)
                .swapchains(&swapchains)
                .image_indices(&image_indices);

            self.swapchain_loader
                .queue_present(self.graphics_queue, &present_info)
                .unwrap();
        }
    }

    pub fn create_buffer(
        device: &ash::Device,
        instance: &ash::Instance,
        physical_device: vk::PhysicalDevice,
        size: vk::DeviceSize,
        usage: vk::BufferUsageFlags,
        properties: vk::MemoryPropertyFlags,
    ) -> (vk::Buffer, vk::DeviceMemory) {
        //1. Create the buffer handle
        let buffer_info = vk::BufferCreateInfo::builder()
            .size(size)
            .usage(usage)
            .sharing_mode(vk::SharingMode::EXCLUSIVE);

        let buffer = unsafe { device.create_buffer(&buffer_info, None).unwrap() };

        //2.Get memory requirements for this specific buffer type
        let mem_requirements = unsafe { device.get_buffer_memory_requirements(buffer) };

        //3. Find the right memory type index on your physical GPU
        let mem_properties =
            unsafe { instance.get_physical_device_memory_properties(physical_device) };
        let mut memory_type_index = None;

        for i in 0..mem_properties.memory_type_count {
            if (mem_requirements.memory_type_bits & (1 << i)) != 0
                && (mem_properties.memory_types[i as usize].property_flags & properties)
                    == properties
            {
                memory_type_index = Some(i);
                break;
            }
        }

        let memory_type_index = memory_type_index.expect("Failed to find suitable memory type!");

        //4. allocate physical GPU memory
        let alloc_info = vk::MemoryAllocateInfo::builder()
            .allocation_size(mem_requirements.size)
            .memory_type_index(memory_type_index);

        let buffer_memory = unsafe { device.allocate_memory(&alloc_info, None).unwrap() };

        //5. Bind them together
        unsafe { device.bind_buffer_memory(buffer, buffer_memory, 0).unwrap() };

        (buffer, buffer_memory)
    }
    //Method for One-time Commands -------
    pub fn begin_single_time_commands(
        device: &ash::Device,
        command_pool: vk::CommandPool,
    ) -> vk::CommandBuffer {
        let alloc_info = vk::CommandBufferAllocateInfo::builder()
            .level(vk::CommandBufferLevel::PRIMARY)
            .command_pool(command_pool)
            .command_buffer_count(1);

        let command_buffer = unsafe { device.allocate_command_buffers(&alloc_info).unwrap()[0] };
        let begin_info = vk::CommandBufferBeginInfo::builder()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);

        unsafe {
            device
                .begin_command_buffer(command_buffer, &begin_info)
                .unwrap()
        };
        command_buffer
    }

    pub fn end_single_time_commands(
        device: &ash::Device,
        command_pool: vk::CommandPool,
        graphics_queue: vk::Queue,
        command_buffer: vk::CommandBuffer,
    ) {
        unsafe {
            device.end_command_buffer(command_buffer).unwrap();

            let command_buffers = [command_buffer];
            let submit_info = vk::SubmitInfo::builder().command_buffers(&command_buffers);

            device
                .queue_submit(graphics_queue, &[submit_info.build()], vk::Fence::null())
                .unwrap();
            device.queue_wait_idle(graphics_queue).unwrap();
            device.free_command_buffers(command_pool, &[command_buffer]);
        }
    }
    //End ----- Method for One-time Commands -------
    //Image Allocation Helper
    pub fn create_image(
        device: &ash::Device,
        instance: &ash::Instance,
        physical_device: vk::PhysicalDevice,
        width: u32,
        height: u32,
        format: vk::Format,
        tiling: vk::ImageTiling,
        usage: vk::ImageUsageFlags,
        properties: vk::MemoryPropertyFlags,
    ) -> (vk::Image, vk::DeviceMemory) {
        let image_info = vk::ImageCreateInfo::builder()
            .image_type(vk::ImageType::TYPE_2D)
            .extent(vk::Extent3D {
                width,
                height,
                depth: 1,
            })
            .mip_levels(1)
            .array_layers(1)
            .format(format)
            .tiling(tiling)
            .initial_layout(vk::ImageLayout::UNDEFINED)
            .usage(usage)
            .samples(vk::SampleCountFlags::TYPE_1)
            .sharing_mode(vk::SharingMode::EXCLUSIVE);

        let image = unsafe { device.create_image(&image_info, None).unwrap() };
        let mem_requirements = unsafe { device.get_image_memory_requirements(image) };
        let mem_properties =
            unsafe { instance.get_physical_device_memory_properties(physical_device) };

        let mut memory_type_index = None;
        for i in 0..mem_properties.memory_type_count {
            if (mem_requirements.memory_type_bits & (1 << i) != 0)
                && (mem_properties.memory_types[i as usize].property_flags & properties)
                    == properties
            {
                memory_type_index = Some(i);
                break;
            }
        }
        let alloc_info = vk::MemoryAllocateInfo::builder()
            .allocation_size(mem_requirements.size)
            .memory_type_index(memory_type_index.unwrap());

        let image_memory = unsafe { device.allocate_memory(&alloc_info, None).unwrap() };
        unsafe { device.bind_image_memory(image, image_memory, 0).unwrap() };

        (image, image_memory)
    }
}

impl Drop for VulkanContext {
    fn drop(&mut self) {
        unsafe {
            //Wait for GPU to finish
            self.device.device_wait_idle().unwrap();

            //1. Destroy framebuffers
            for &framebuffer in &self.framebuffers {
                self.device.destroy_framebuffer(framebuffer, None);
            }
            //Destroy render pass
            self.device.destroy_render_pass(self.render_pass, None); //   Destroy pass AFTER framebuffer

            //Clearn up swapchain images
            // 2. Destroy image views
            for view in &self.swapchain_image_views {
                self.device.destroy_image_view(*view, None);
            }

            // 3, Destroy synchronization primitives
            self.device
                .destroy_semaphore(self.image_available_semaphore, None);
            self.device
                .destroy_semaphore(self.render_finished_semaphore, None);
            self.device.destroy_fence(self.in_flight_fence, None);

            self.device.destroy_command_pool(self.command_pool, None);

            //4.Destroy buffer and free memory (BEFORE device destruction)
            self.device.destroy_buffer(self.vertex_buffer, None);
            self.device.free_memory(self.vertex_buffer_memory, None);

            //6. Destroy swapchain
            self.swapchain_loader
                .destroy_swapchain(self.swapchain, None);

            //7. Destroy device after swapchain
            self.device.destroy_device(None);

            //8. Destroy surface
            self.surface_loader.destroy_surface(self.surface, None);

            //8. Destroy instance
            self.instance.destroy_instance(None);

            // //9. Destroy descriptor_pool and descriptor_set_layout
            // self.device
            //     .destroy_descriptor_pool(self.descriptor_pool, None);
            // self.device
            //     .destroy_descriptor_set_layout(self.descriptor_set_layout, None);
        }
    }
}
