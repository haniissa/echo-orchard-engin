use ash::{
    Entry, Instance,
    extensions::khr::Swapchain,
    vk::{self, Framebuffer, Handle},
};
use sdl3::{surface, video::VkInstance};
use std::ffi::CString;

pub struct VulkanContext {
    pub entry: Entry,
    pub instance: Instance,
    pub device: ash::Device,
    pub physical_device: vk::PhysicalDevice,
    pub surface: vk::SurfaceKHR,
    pub swapchain_loader: Swapchain, //The `Functions` for swapchain
    pub swapchain_images: Vec<vk::Image>, // The Glasses
    pub swapchain_image_views: Vec<vk::ImageView>,
    pub swapchain_format: vk::Format,
    pub swapchain_extent: vk::Extent2D,
    pub swapchain: vk::SwapchainKHR,
    pub command_buffer: vk::CommandBuffer,
    pub framebuffers: Vec<vk::Framebuffer>,
    pub render_pass: vk::RenderPass,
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

        let surface_handle = unsafe {
            window
                .vulkan_create_surface(instance.handle().as_raw() as VkInstance)
                .expect("Failed to create Surface")
        };

        let surface = vk::SurfaceKHR::from_raw(surface_handle as u64);

        let physical_device = Self::pick_physical_device(&instance);

        //we need a Graphics Queue to draw our pixels
        let queue_priorities = [1.0_f32];
        let queue_create_info = vk::DeviceQueueCreateInfo::builder()
            .queue_family_index(0) // We'll refine this later with proper family searching
            .queue_priorities(&queue_priorities);

        let device_create_info = vk::DeviceCreateInfo::builder()
            .queue_create_infos(std::slice::from_ref(&queue_create_info));

        let device = unsafe {
            instance
                .create_device(physical_device, &device_create_info, None)
                .expect("failed to create Logical Device")
        };

        let swapchain_loader = Swapchain::new(&instance, &device);

        // Build the swap-chain
        let swapchain_extent = vk::Extent2D {
            width: 1280,
            height: 720,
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
}

impl Drop for VulkanContext {
    fn drop(&mut self) {
        unsafe {
            for &framebuffer in &self.framebuffers {
                self.device.destroy_framebuffer(framebuffer, None);
            }
            self.device.destroy_render_pass(self.render_pass, None); //   Destroy pass AFTER framebuffer
            //Clearn up swapchain images
            for view in &self.swapchain_image_views {
                self.device.destroy_image_view(*view, None);
            }

            self.swapchain_loader
                .destroy_swapchain(self.swapchain, None);
            self.device.destroy_device(None);
            self.instance.destroy_instance(None);
        }
    }
}
