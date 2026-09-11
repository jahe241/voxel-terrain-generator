use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct LightUniform {
    pub position: [f32; 3],
    padding: u32,
    pub color: [f32; 3],
    padding2: u32,
}

impl Default for LightUniform {
    fn default() -> Self {
        Self {
            position: [0f32, 100f32, 0f32],
            padding: 0,
            color: [0.5f32, 0.5f32, 0.5f32],
            padding2: 0,
        }
    }
}

pub struct LightGPUResource {
    pub light_uniform: LightUniform,
    pub light_bind_group_layout: wgpu::BindGroupLayout,
    pub light_bind_group: wgpu::BindGroup,
    pub light_buffer: wgpu::Buffer,
}

impl LightGPUResource {
    pub fn new(device: &wgpu::Device) -> Self {
        let light_uniform = LightUniform::default();
        let light_bind_group_layout =
            device.create_bind_group_layout(&LightGPUResource::desc_layout());
        let light_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Light buffer"),
            contents: bytemuck::cast_slice(&[light_uniform]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let light_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Light bind group"),
            layout: &light_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: light_buffer.as_entire_binding(),
            }],
        });

        Self {
            light_uniform,
            light_bind_group_layout,
            light_bind_group,
            light_buffer,
        }
    }

    pub fn desc_layout() -> wgpu::BindGroupLayoutDescriptor<'static> {
        wgpu::BindGroupLayoutDescriptor {
            label: Some("Light bind group layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        }
    }
}
