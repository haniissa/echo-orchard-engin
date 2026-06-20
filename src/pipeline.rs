use crate::vertex::Vertex;
use crate::vulkan_context::VulkanContext;

use ash::{
    Device,
    vk::{self, DescriptorSetLayoutCreateInfo},
};
use std::ffi::CStr;

pub struct PipelineManager {
    pub pipeline: vk::Pipeline,
    pub layout: vk::PipelineLayout,
    pub descriptor_set_layout: vk::DescriptorSetLayout,
    pub vert_module: vk::ShaderModule,
    pub frag_module: vk::ShaderModule,
    pub device: ash::Device,
}

impl PipelineManager {
    //A simplified view of the pipeline layout configuration
    pub fn create_pipeline(device: &ash::Device, render_pass: vk::RenderPass) -> Self {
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

        let binding_descriptions = [Vertex::get_binding_description()];
        let attribute_descriptions = Vertex::get_attribute_description();

        let vertex_input_info = vk::PipelineVertexInputStateCreateInfo::builder()
            .vertex_binding_descriptions(&binding_descriptions)
            .vertex_attribute_descriptions(&attribute_descriptions)
            .build();

        //3. Pipeline Layout (How data enters the pipeline)
        let pipeline_layout_info = vk::PipelineLayoutCreateInfo::default();
        let layout = unsafe {
            device
                .create_pipeline_layout(&pipeline_layout_info, None)
                .unwrap()
        };

        //4. The full configuration (The "Monster" Struct)
        let pipeline_info = vk::GraphicsPipelineCreateInfo::builder()
            .stages(&shader_stages)
            //... here you would assInputAssembly, Viewport, Rasterizer, etc.
            .vertex_input_state(&vertex_input_info)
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
            device: device.clone(),
        }
    }
}

impl Drop for PipelineManager {
    fn drop(&mut self) {
        unsafe {
            //We pass the device down or keep a reference to destroy these
            //Note: You will need to store `device` inside your PipelineManager
            self.device.destroy_pipeline(self.pipeline, None);
            self.device.destroy_pipeline_layout(self.layout, None);
        }
    }
}
