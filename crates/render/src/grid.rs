use eframe::wgpu;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct GridUniforms {
    pub view_proj: [[f32; 4]; 4],
    pub inv_view_proj: [[f32; 4]; 4],
    pub eye: [f32; 4],
    /// bg, minor, major, axis x, axis y — in the target's colour space.
    pub colors: [[f32; 4]; 5],
}

pub(crate) struct Grid {
    pipeline: wgpu::RenderPipeline,
    pub uniforms: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

impl Grid {
    pub fn new(device: &wgpu::Device, target: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::include_wgsl!("grid.wgsl"));
        let uniforms = crate::viewport::uniform_buffer::<GridUniforms>(device, "grid");
        let (layout, bind_group) = crate::viewport::uniform_bind_group(device, &uniforms, "grid");
        let pipeline = crate::viewport::pipeline(
            device,
            "grid",
            &shader,
            &[&layout],
            &[],
            target,
            true,
            wgpu::CompareFunction::Always,
        );
        Self {
            pipeline,
            uniforms,
            bind_group,
        }
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'static>) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.draw(0..3, 0..1);
    }
}
