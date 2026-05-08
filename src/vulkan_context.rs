use ash::{
    Entry, Instance,
    vk::{self, Handle},
};
use sdl3::video::VkInstance;
use std::ffi::{CStr, CString};

pub struct VulkanContext {
    pub entry: Entry,
    pub instance: Instance,
    pub surface: vk::SurfaceKHR,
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

        let create_info = vk::InstanceCreateInfo::builder()
            .application_info(&app_info)
            .enabled_extension_names(&extension_ptr)
            .build();

        let instance = unsafe {
            entry
                .create_instance(&create_info, None)
                .expect("Failed to create Vulkan Instance")
        };

        let physical_device = Self::pick_physical_device(&instance);

        //we need a Graphics Queue to draw our pixels
        let queue_priorities = [1.0f32];
        let queue_create_info = vk::DeviceQueueCreateInfo::builder()
            .queue_family_index(0) // We'll refine this later with proper family searching
            .queue_priorities(&queue_priorities)
            .build();

        let device_create_info = vk::DeviceCreateInfo::builder()
            .queue_create_infos(std::slice::from_ref(&queue_create_info));

        let device = unsafe {
            instance
                .create_device(physical_device, &device_create_info, None)
                .expect("failed to create Logical Device")
        };

        //3. Create the Surface (The Bridge)
        //SDL3 handles the platform-specific (Window11) surface creation

        let surface_handle = unsafe {
            window
                .vulkan_create_surface(instance.handle().as_raw() as VkInstance)
                .expect("Failed to create Surface")
        };

        let surface = vk::SurfaceKHR::from_raw(surface_handle as u64);

        Self {
            entry,
            instance,
            surface,
        }
    }
    fn pick_physical_device(instance: &ash::Instance) -> vk::PhysicalDevice {
        let devices = unsafe { instance.enumerate_physical_devices().unwrap() };

        //For a portfolio, we find the first device that supports Vulkan
        // Senior tip: In a real engine, you'd score them based on features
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
}
