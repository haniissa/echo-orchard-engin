use crate::vertex::Vertex;
use crate::vulkan_context::VulkanContext;

use crate::commands::SpritePushConstant;
use ash::{
    Device,
    vk::{self, DescriptorSetLayoutCreateInfo},
};
use std::ffi::CStr;

pub struct PipelineManager {
    pub pipeline: vk::Pipeline,
    pub layout: vk::PipelineLayout,
    pub descriptor_set_layout: vk::DescriptorSetLayout,
    pub descriptor_pool: vk::DescriptorPool,
    pub descriptor_set: vk::DescriptorSet,
    pub vert_module: vk::ShaderModule,
    pub frag_module: vk::ShaderModule,
    pub device: ash::Device,
    pub texture: crate::texture::Texture,
}

impl PipelineManager {
    //A simplified view of the pipeline layout configuration
    pub fn create_pipeline(
        device: &ash::Device,
        render_pass: vk::RenderPass,
        texture: crate::texture::Texture,
    ) -> Self {
        //1. Load the shaders we compiled with build.rs
        let vert_module = VulkanContext::create_shader_module(
            device,
            include_bytes!(concat!(env!("OUT_DIR"), "/base_vert.spv")),
        );
        let frag_module = VulkanContext::create_shader_module(
            device,
            include_bytes!(concat!(env!("OUT_DIR"), "/base_frag.spv")),
        );

        //2. Define the stages
        let shader_stages = [
            vk::PipelineShaderStageCreateInfo::builder()
                .stage(vk::ShaderStageFlags::VERTEX)
                .module(vert_module)
                .name(std::ffi::CStr::from_bytes_with_nul(b"main\0").unwrap())
                .build(),
            vk::PipelineShaderStageCreateInfo::builder()
                .stage(vk::ShaderStageFlags::FRAGMENT)
                .module(frag_module)
                .name(std::ffi::CStr::from_bytes_with_nul(b"main\0").unwrap())
                .build(),
        ];

        //Create descriptor set layout for the texture sampler
        let sampler_layout_binding = vk::DescriptorSetLayoutBinding::builder()
            .binding(1) // matches layout (binding = 1) in shader
            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::FRAGMENT)
            .build();

        let descriptor_set_layout_info = vk::DescriptorSetLayoutCreateInfo::builder()
            .bindings(&[sampler_layout_binding])
            .build();

        let descriptor_set_layout = unsafe {
            device
                .create_descriptor_set_layout(&descriptor_set_layout_info, None)
                .unwrap()
        };

        //4. Create Descriptor Pool
        let descriptor_pool = Self::create_descriptor_pool(device);

        //5. Create and Write Descriptor Set
        let descriptor_set =
            Self::create_descriptor_set(device, descriptor_pool, descriptor_set_layout, &texture);

        let binding_descriptions = [Vertex::get_binding_description()];
        let attribute_descriptions = Vertex::get_attribute_description();

        let vertex_input_info = vk::PipelineVertexInputStateCreateInfo::builder()
            .vertex_binding_descriptions(&binding_descriptions)
            .vertex_attribute_descriptions(&attribute_descriptions)
            .build();

        //Pipline layout (how data enters the pipeline)
        // let pipeline_layout_info = vk::PipelineLayoutCreateInfo::default();
        let set_layouts = [descriptor_set_layout];

        //Push constants range
        let push_constant_ranges = [vk::PushConstantRange::builder()
            .stage_flags(vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT)
            .offset(0)
            .size(std::mem::size_of::<crate::pipeline::SpritePushConstant>() as u32)
            .build()];

        let pipeline_layout_info = vk::PipelineLayoutCreateInfo::builder()
            .set_layouts(&set_layouts)
            .push_constant_ranges(&push_constant_ranges)
            .build();

        let layout = unsafe {
            device
                .create_pipeline_layout(&pipeline_layout_info, None)
                .unwrap()
        };

        //4. Define how raw vertices are assembled into geometry primitives
        let input_assembly_info = vk::PipelineInputAssemblyStateCreateInfo::builder()
            .topology(vk::PrimitiveTopology::TRIANGLE_STRIP) //Perfect for an index-less 4-vertex quad!
            .primitive_restart_enable(false);

        //1. Viewport & Scissor (Defines the drawing window boundary)
        let viewports = [vk::Viewport {
            x: 0.0,
            y: 0.0,
            width: 800.0,
            height: 600.0,
            min_depth: 0.0,
            max_depth: 1.0,
        }];
        let scissors = [vk::Rect2D {
            offset: vk::Offset2D { x: 0, y: 0 },
            extent: vk::Extent2D {
                width: 800,
                height: 600,
            },
        }];

        let viewport_state_info = vk::PipelineViewportStateCreateInfo::builder()
            .viewports(&viewports)
            .scissors(&scissors);

        //2. Rasterizer (Turns geometry into fragments/pixels)
        let rasterizer_info = vk::PipelineRasterizationStateCreateInfo::builder()
            .depth_clamp_enable(false)
            .rasterizer_discard_enable(false)
            .polygon_mode(vk::PolygonMode::FILL)
            .cull_mode(vk::CullModeFlags::NONE) //Turn off culling so orient
            .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
            .line_width(1.0);

        //2.Multisampler (For anti-aliasing - leave disabled for pixel art!)
        let multisample_info = vk::PipelineMultisampleStateCreateInfo::builder()
            .rasterization_samples(vk::SampleCountFlags::TYPE_1)
            .sample_shading_enable(false);

        //4.Color Blending (Tells vulkan how to mix overlapping transparent)
        let color_blend_attachment = vk::PipelineColorBlendAttachmentState::builder()
            .color_write_mask(vk::ColorComponentFlags::RGBA)
            .blend_enable(true)
            .src_color_blend_factor(vk::BlendFactor::SRC_ALPHA) // use source alpha channel
            .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA) // Mix with background color
            .color_blend_op(vk::BlendOp::ADD)
            .src_alpha_blend_factor(vk::BlendFactor::ONE)
            .dst_alpha_blend_factor(vk::BlendFactor::ZERO)
            .alpha_blend_op(vk::BlendOp::ADD)
            .build();

        let color_blend_info = vk::PipelineColorBlendStateCreateInfo::builder()
            .logic_op_enable(false)
            .attachments(std::slice::from_ref(&color_blend_attachment));

        //5. The full configuration (The "Monster" Struct)
        let pipeline_info = vk::GraphicsPipelineCreateInfo::builder()
            .stages(&shader_stages)
            //... here you would assInputAssembly, Viewport, Rasterizer, etc.
            .vertex_input_state(&vertex_input_info)
            .input_assembly_state(&input_assembly_info)
            .viewport_state(&viewport_state_info)
            .rasterization_state(&rasterizer_info)
            .multisample_state(&multisample_info)
            .color_blend_state(&color_blend_info)
            .layout(layout)
            .render_pass(render_pass)
            .subpass(0);

        //Create the pipeline and extract it
        let pipeline = unsafe {
            device
                .create_graphics_pipelines(
                    vk::PipelineCache::null(),
                    &[pipeline_info.build()],
                    None,
                )
                .expect("Failed to create graphics pipeline")[0]
        };

        Self {
            pipeline,
            layout,
            descriptor_set_layout,
            descriptor_pool,
            descriptor_set,
            vert_module,
            frag_module,
            device: device.clone(),
            texture,
        }
    }

    pub fn create_descriptor_set_layout(device: &ash::Device) -> vk::DescriptorSetLayout {
        //binding slot for our 2D texture sampler
        let sampler_layout_binding = vk::DescriptorSetLayoutBinding::builder()
            .binding(1) // must match layout(binding = 1) in fragment shader
            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::FRAGMENT); // Only our fragment

        let layout_info = vk::DescriptorSetLayoutCreateInfo::builder()
            .bindings(std::slice::from_ref(&sampler_layout_binding));

        unsafe {
            device
                .create_descriptor_set_layout(&layout_info, None)
                .expect("Failed to create Descriptor Set Layout")
        }
    }
    //Create the Descriptor Pool
    pub fn create_descriptor_pool(device: &ash::Device) -> vk::DescriptorPool {
        let pool_sizes = [vk::DescriptorPoolSize::builder()
            .ty(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .descriptor_count(10) // Allocating space for 1 texture descriptor
            .build()];

        let pool_info = vk::DescriptorPoolCreateInfo::builder()
            .pool_sizes(&pool_sizes)
            .max_sets(10); // We only need 1 descriptor set for our current test texture

        unsafe {
            device
                .create_descriptor_pool(&pool_info, None)
                .expect("Failed to create Descriptor Pool")
        }
    }
    //4.Allocate and Write the Descriptor Set
    pub fn create_descriptor_set(
        device: &ash::Device,
        descriptor_pool: vk::DescriptorPool,
        layout: vk::DescriptorSetLayout,
        texture: &crate::texture::Texture,
    ) -> vk::DescriptorSet {
        //1. Allocate the descriptor set handle
        let layouts = [layout];
        let alloc_info = vk::DescriptorSetAllocateInfo::builder()
            .descriptor_pool(descriptor_pool)
            .set_layouts(&layouts);

        let descriptor_set = unsafe { device.allocate_descriptor_sets(&alloc_info).unwrap()[0] };

        //2.Configure the texture information struct
        let image_info = vk::DescriptorImageInfo::builder()
            .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
            .image_view(texture.view)
            .sampler(texture.sampler)
            .build();

        //3. Update(write) the descriptor set to point to our image data
        let descriptor_write = vk::WriteDescriptorSet::builder()
            .dst_set(descriptor_set)
            .dst_binding(1) // match your shader binding base.frag
            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .image_info(std::slice::from_ref(&image_info));

        unsafe {
            device.update_descriptor_sets(&[descriptor_write.build()], &[]);
        }
        descriptor_set
    }
    pub fn create_extra_descriptor_set(
        &self,
        texture: &crate::texture::Texture,
    ) -> vk::DescriptorSet {
        Self::create_descriptor_set(
            &self.device,
            self.descriptor_pool,
            self.descriptor_set_layout,
            texture,
        )
    }
}

impl Drop for PipelineManager {
    fn drop(&mut self) {
        unsafe {
            // We pass the device down or keep a reference to destroy these
            // Note: You will need to store `device` inside your PipelineManager
            //Destroy the texture GPU resources
            self.device.destroy_sampler(self.texture.sampler, None);
            self.device.destroy_image_view(self.texture.view, None);
            self.device.destroy_image(self.texture.image, None);
            self.device.free_memory(self.texture.memory, None);

            //Destory pipeline resources
            self.device.destroy_pipeline(self.pipeline, None);
            self.device.destroy_pipeline_layout(self.layout, None);
            self.device
                .destroy_descriptor_pool(self.descriptor_pool, None);
            self.device
                .destroy_descriptor_set_layout(self.descriptor_set_layout, None);
            self.device.destroy_shader_module(self.vert_module, None);
            self.device.destroy_shader_module(self.frag_module, None);
        }
    }
}
