use ash::vk::{self, ImageLayout};
use std::path::Path;

use crate::vulkan_context;

pub struct Texture {
    pub image: vk::Image,
    pub memory: vk::DeviceMemory,
    pub view: vk::ImageView,
    pub sampler: vk::Sampler,
    pub width: u32,  // loaded image width
    pub height: u32, // loaded image height
}

impl Texture {
    pub fn load_from_file(
        device: &ash::Device,
        instance: &ash::Instance,
        physical_device: vk::PhysicalDevice,
        command_pool: vk::CommandPool,
        graphics_queue: vk::Queue,
        path: &Path,
    ) -> Self {
        //1. Load image pixels using the image crate
        let img = image::open(path)
            .expect("Failed to load texture image")
            .to_rgba8();
        let (width, height) = img.dimensions();
        let image_data = img.into_raw();
        let image_size = image_data.len() as vk::DeviceSize;

        //2. [STAGING BUFFER] Create a temporary host-visible buffer to hold raw CPU pixels
        let (staging_buffer, stagin_buffer_memory) =
            crate::vulkan_context::VulkanContext::create_buffer(
                device,
                instance,
                physical_device,
                image_size,
                vk::BufferUsageFlags::TRANSFER_SRC,
                vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
            );

        //Copy the uncompressed pixel array directly into staging memory
        unsafe {
            let data_ptr = device
                .map_memory(
                    stagin_buffer_memory,
                    0,
                    image_size,
                    vk::MemoryMapFlags::empty(),
                )
                .unwrap();
            std::ptr::copy_nonoverlapping(
                image_data.as_ptr(),
                data_ptr as *mut u8,
                image_data.len(),
            );
            device.unmap_memory(stagin_buffer_memory);
        }

        //Temporarily panicking here until we fill the remainig image allocation steps
        //3.Create the optimal destination Image on the GPU
        let (image, memory) = vulkan_context::VulkanContext::create_image(
            device,
            instance,
            physical_device,
            width,
            height,
            vk::Format::R8G8B8A8_SRGB,
            vk::ImageTiling::OPTIMAL,
            vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::SAMPLED,
            vk::MemoryPropertyFlags::DEVICE_LOCAL, // Pure VRAM performance speed
        );

        //4. Transition layout: Undefined -> Transfer Destination
        let cmd =
            crate::vulkan_context::VulkanContext::begin_single_time_commands(device, command_pool);

        let subresource_range = vk::ImageSubresourceRange::builder()
            .aspect_mask(vk::ImageAspectFlags::COLOR)
            .base_mip_level(0)
            .level_count(1)
            .base_array_layer(0)
            .layer_count(1)
            .build();

        let barrier1 = vk::ImageMemoryBarrier::builder()
            .old_layout(vk::ImageLayout::UNDEFINED)
            .new_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(image)
            .subresource_range(subresource_range)
            .src_access_mask(vk::AccessFlags::empty())
            .dst_access_mask(vk::AccessFlags::TRANSFER_WRITE)
            .build(); // Consumes this builder cleanly

        unsafe {
            device.cmd_pipeline_barrier(
                cmd,
                vk::PipelineStageFlags::TOP_OF_PIPE,
                vk::PipelineStageFlags::TRANSFER,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[barrier1],
            );
        }

        //5. Copy staging buffer bytes directly into our Image
        let region = vk::BufferImageCopy::builder()
            .buffer_offset(0)
            .buffer_row_length(0)
            .buffer_image_height(0)
            .image_subresource(
                vk::ImageSubresourceLayers::builder()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .mip_level(0)
                    .base_array_layer(0)
                    .layer_count(1)
                    .build(),
            )
            .image_offset(vk::Offset3D { x: 0, y: 0, z: 0 })
            .image_extent(vk::Extent3D {
                width,
                height,
                depth: 1,
            });
        unsafe {
            device.cmd_copy_buffer_to_image(
                cmd,
                staging_buffer,
                image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &[region.build()],
            );
        }

        //6. Transition layout: Transfer Destination -> Shader Read
        let barrier2 = vk::ImageMemoryBarrier::builder()
            .old_layout(vk::ImageLayout::TRANSFER_DST_OPTIMAL)
            .new_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(image)
            .subresource_range(subresource_range)
            .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
            .dst_access_mask(vk::AccessFlags::SHADER_READ)
            .build(); // Consumes the second builder cleanly

        unsafe {
            device.cmd_pipeline_barrier(
                cmd,
                vk::PipelineStageFlags::TRANSFER,
                vk::PipelineStageFlags::FRAGMENT_SHADER,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &[barrier2],
            );
        }
        crate::vulkan_context::VulkanContext::end_single_time_commands(
            device,
            command_pool,
            graphics_queue,
            cmd,
        );

        //clean up temporary staging buffer resources
        unsafe {
            device.destroy_buffer(staging_buffer, None);
            device.free_memory(stagin_buffer_memory, None);
        }

        //7. Create a ImageView for the shader
        let view_info = vk::ImageViewCreateInfo::builder()
            .image(image)
            .view_type(vk::ImageViewType::TYPE_2D)
            .format(vk::Format::R8G8B8A8_SRGB)
            .subresource_range(
                vk::ImageSubresourceRange::builder()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .base_mip_level(0)
                    .level_count(1)
                    .base_array_layer(0)
                    .layer_count(1)
                    .build(),
            );
        let view = unsafe { device.create_image_view(&view_info, None).unwrap() };

        //8. Create a clean NEARSET for cring 2F sprites
        let sampler_info = vk::SamplerCreateInfo::builder()
            .mag_filter(vk::Filter::NEAREST) // crisp edge mapping
            .min_filter(vk::Filter::NEAREST)
            .address_mode_u(vk::SamplerAddressMode::REPEAT)
            .address_mode_v(vk::SamplerAddressMode::REPEAT)
            .address_mode_w(vk::SamplerAddressMode::REPEAT)
            .anisotropy_enable(false)
            .unnormalized_coordinates(false);
        let sampler = unsafe { device.create_sampler(&sampler_info, None).unwrap() };

        Self {
            image,
            memory,
            view,
            sampler,
            width,
            height,
        }
    }

    pub unsafe fn destroy(&self, device: &ash::Device) {
        device.destroy_sampler(self.sampler, None);
        device.destroy_image_view(self.view, None);
        device.destroy_image(self.image, None);
        device.free_memory(self.memory, None);
    }
}
