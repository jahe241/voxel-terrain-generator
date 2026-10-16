use std::{collections::HashMap, sync::mpsc};

use wgpu::util::DeviceExt;

use crate::{
    camera, light,
    render::{
        context::{self, GPUContext},
        texture,
    },
    ui::{self, DevUI, UICommand},
    voxel::{self, VERTEX_SIZE},
    world::{self, chunk::ChunkCoord, mesher::ChunkMesh},
};

// Used for "saving" already meshed chunks  (vertex buffer, index buffer, indices.len)
pub type ChunkMeshMap = HashMap<ChunkCoord, (wgpu::Buffer, wgpu::Buffer, u32)>;

pub struct Renderer {
    camera_res: camera::CameraGPUResource,
    light_res: light::LightGPUResource,
    depth_texture: texture::Texture,
    msaa_color_texture: texture::Texture,
    terrain_pipeline_layout: wgpu::PipelineLayout,
    terrain_render_pipeline: wgpu::RenderPipeline,
    line_mode: bool,
    chunk_mesh_map: ChunkMeshMap,
    ui_sender: mpsc::Sender<UICommand>,
}

impl Renderer {
    pub fn new(
        gpu_context: &context::GPUContext,
        ui_sender: mpsc::Sender<UICommand>,
    ) -> anyhow::Result<Self> {
        let depth_texture = texture::Texture::create_depth_texture(
            &gpu_context.device,
            &gpu_context.config,
            "Depth Texture",
        );

        let msaa_color_texture = texture::Texture::create_msaa_color_texture(
            &gpu_context.device,
            &gpu_context.config,
            "MSAA Color Texture",
        );

        let camera_res = camera::CameraGPUResource::new(&gpu_context.device);
        let light_res = light::LightGPUResource::new(&gpu_context.device);

        let terrain_pipeline_layout =
            gpu_context
                .device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("terrain pipeline layout"),
                    bind_group_layouts: &[
                        Some(&camera_res.camera_bind_group_layout),
                        Some(&light_res.light_bind_group_layout),
                    ],
                    immediate_size: 0,
                });

        let terrain_render_pipeline = {
            let shader = wgpu::ShaderModuleDescriptor {
                label: Some("Voxel Shader"),
                source: wgpu::ShaderSource::Wgsl(include_str!("../shader.wgsl").into()),
            };
            Self::create_render_pipeline(
                &gpu_context.device,
                &terrain_pipeline_layout,
                gpu_context.config.format,
                Some(texture::Texture::DEPTH_FORMAT),
                &[Some(voxel::Vertex::desc())],
                shader,
                false,
            )
        };

        Ok(Self {
            camera_res,
            light_res,
            depth_texture,
            msaa_color_texture,
            terrain_pipeline_layout,
            terrain_render_pipeline,
            line_mode: false,
            chunk_mesh_map: ChunkMeshMap::new(),
            ui_sender,
        })
    }

    pub fn unload_chunks(&mut self, chunks_to_remove: &[ChunkCoord]) {
        for coord in chunks_to_remove.iter() {
            self.chunk_mesh_map.remove(coord);
        }
    }

    pub fn take_meshed_chunks(
        &mut self,
        meshes: Vec<(ChunkCoord, ChunkMesh)>,
        gpu_context: &GPUContext,
    ) {
        for mesh in meshes.iter() {
            // If the map contains the key, then  the chunk will be remeshed and no new buffer is created
            if mesh.1.vertices.is_empty() {
                continue;
            }
            let vertex_buffer =
                gpu_context
                    .device
                    .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("vertex buffer"),
                        contents: bytemuck::cast_slice(&mesh.1.vertices),
                        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    });
            let index_buffer =
                gpu_context
                    .device
                    .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("index buffer"),
                        contents: bytemuck::cast_slice(&mesh.1.indices),
                        usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                    });
            let index_len = mesh.1.indices.len() as u32;
            self.chunk_mesh_map
                .insert(mesh.0, (vertex_buffer, index_buffer, index_len));
        }
    }

    pub fn render(
        &mut self,
        gpu_context: &context::GPUContext,
        camera: &camera::CameraEngineResource,
        _world: &world::world::World,
        dev_ui: &mut ui::DevUI,
    ) -> anyhow::Result<()> {
        let output = match gpu_context.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(surface_texture) => surface_texture,
            wgpu::CurrentSurfaceTexture::Suboptimal(surface_texture) => surface_texture,
            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Validation => {
                // Skip this frame
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                gpu_context
                    .surface
                    .configure(&gpu_context.device, &gpu_context.config);
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                // You could recreate the devices and all resources
                // created with it here, but we'll just bail
                anyhow::bail!("Lost device");
            }
        };

        self.camera_res
            .camera_uniform
            .update_view_proj(&camera.camera, &camera.projection);
        gpu_context.queue.write_buffer(
            &self.camera_res.camera_buffer,
            0,
            bytemuck::cast_slice(&[self.camera_res.camera_uniform]),
        );

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder =
            gpu_context
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("Render Encoder"),
                });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.msaa_color_texture.view,
                    resolve_target: Some(&view),
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.1,
                            g: 0.2,
                            b: 0.3,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_texture.view,
                    depth_ops: Some(wgpu::Operations {
                        // Reversed-Z: the far plane is depth 0.0, the near
                        // plane is 1.0.
                        load: wgpu::LoadOp::Clear(0.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });

            let mut vertex_count: u64 = 0;
            let mut vertex_buffer_size: u64 = 0;
            let mut chunks_rendered: u64 = 0;

            render_pass.set_pipeline(&self.terrain_render_pipeline);
            render_pass.set_bind_group(0, &self.camera_res.camera_bind_group, &[]);
            render_pass.set_bind_group(1, &self.light_res.light_bind_group, &[]);
            for (vertex_buffer, index_buffer, indices_len) in self.chunk_mesh_map.values() {
                render_pass.set_vertex_buffer(0, vertex_buffer.slice(..));
                render_pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                render_pass.draw_indexed(0..*indices_len, 0, 0..1);

                // UI Stuff
                vertex_count += vertex_buffer.size() / VERTEX_SIZE as u64;
                vertex_buffer_size += vertex_buffer.size();
                chunks_rendered += 1;
            }

            DevUI::send_commands(
                &self.ui_sender,
                vec![
                    UICommand::Message("Vertex Count".to_string(), format!("{vertex_count}")),
                    UICommand::Message(
                        "Vertex Buffer Size".to_string(),
                        format!("{} MB", vertex_buffer_size / (1024 * 1024)),
                    ),
                    UICommand::Message("Chunks rendered".to_string(), format!("{chunks_rendered}")),
                ],
            );
        }
        {
            let ui_render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("egui render pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            dev_ui.render(
                gpu_context,
                &mut ui_render_pass.forget_lifetime(),
                &mut encoder,
            );
        }

        // submit will accept anything that implements IntoIter
        gpu_context.queue.submit(std::iter::once(encoder.finish()));
        gpu_context.queue.present(output);

        Ok(())
    }

    pub fn switch_line_pipeline(&mut self, gpu_context: &context::GPUContext) {
        let shader = wgpu::ShaderModuleDescriptor {
            label: Some("Voxel Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../shader.wgsl").into()),
        };
        self.line_mode = !self.line_mode;
        self.terrain_render_pipeline = Renderer::create_render_pipeline(
            &gpu_context.device,
            &self.terrain_pipeline_layout,
            gpu_context.config.format,
            Some(texture::Texture::DEPTH_FORMAT),
            &[Some(voxel::Vertex::desc())],
            shader,
            self.line_mode,
        )
    }

    pub fn create_render_pipeline(
        device: &wgpu::Device,
        layout: &wgpu::PipelineLayout,
        color_format: wgpu::TextureFormat,
        depth_format: Option<wgpu::TextureFormat>,
        vertex_layouts: &[Option<wgpu::VertexBufferLayout>],
        shader: wgpu::ShaderModuleDescriptor,
        line_mode: bool,
    ) -> wgpu::RenderPipeline {
        let shader = device.create_shader_module(shader);

        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Render Pipeline"),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: vertex_layouts,
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: color_format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                unclipped_depth: false,
                polygon_mode: if line_mode {
                    wgpu::PolygonMode::Line
                } else {
                    wgpu::PolygonMode::Fill
                },
                conservative: false,
            },
            depth_stencil: depth_format.map(|format| wgpu::DepthStencilState {
                format,
                depth_write_enabled: Some(true),
                // Reversed-Z: a closer fragment has a *larger* depth value.
                // GreaterEqual passes a fragment exactly at the far plane
                // against the cleared 0.0.
                depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: texture::Texture::MSAA_SAMPLE_COUNT,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        })
    }

    pub fn resize(&mut self, gpu_context: &context::GPUContext) {
        self.depth_texture = texture::Texture::create_depth_texture(
            &gpu_context.device,
            &gpu_context.config,
            "Depth Texture",
        );
        self.msaa_color_texture = texture::Texture::create_msaa_color_texture(
            &gpu_context.device,
            &gpu_context.config,
            "MSAA Color Texture",
        );
    }
}
