use std::{sync::Arc, time::Duration};

use anyhow::Ok;
use winit::{
    event::{MouseButton, MouseScrollDelta},
    event_loop::ActiveEventLoop,
    keyboard::KeyCode,
};

use crate::{
    camera::{self, CameraEngineResource},
    render::{context, renderer},
    world::{
        chunk::ChunkCoord,
        mesher::ChunkMesh,
        world::{ChunkState, World},
    },
};

pub struct Engine {
    pub gpu_context: context::GPUContext,
    pub renderer: renderer::Renderer,
    pub camera_res: camera::CameraEngineResource,
    pub mouse_pressed: bool,
    pub world: World,
}

impl Engine {
    pub async fn new(window: Arc<winit::window::Window>) -> anyhow::Result<Self> {
        let gpu_context = pollster::block_on(context::GPUContext::new(window))?;
        let renderer = renderer::Renderer::new(&gpu_context)?;
        let camera = CameraEngineResource::new(gpu_context.config.width, gpu_context.config.height);

        Ok(Self {
            gpu_context,
            renderer,
            camera_res: camera,
            mouse_pressed: false,
            world: World::default(),
        })
    }

    pub fn update(&mut self, delta: Duration) {
        self.camera_res
            .camera_controller
            .update_camera(&mut self.camera_res.camera, delta);

        self.world.update(&self.camera_res.camera);

        let mut chunk_meshs: Vec<(ChunkCoord, ChunkMesh)> = Vec::new();
        // Mesh the chunks
        for (coord, chunk) in self.world.get_to_be_meshed_chunks().iter() {
            let chunk_mesh = ChunkMesh::mesh_chunk_greedy(chunk);
            self.world.chunks.insert(*coord, ChunkState::Meshed);
            chunk_meshs.push((*coord, chunk_mesh));
        }
        // Upload meshed chunks to renderer
        self.renderer
            .take_meshed_chunks(chunk_meshs, &self.gpu_context);
    }

    pub fn render(&mut self) -> anyhow::Result<()> {
        self.gpu_context.window.request_redraw();

        if !self.gpu_context.is_surface_configured {
            return Ok(());
        }

        self.renderer
            .render(&self.gpu_context, &self.camera_res, &self.world)?;
        Ok(())
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.gpu_context.resize(width, height);
        self.camera_res.projection.resize(width, height);
        self.renderer.resize(&self.gpu_context);
    }

    pub fn handle_key(&mut self, event_loop: &ActiveEventLoop, code: KeyCode, is_pressed: bool) {
        match (code, is_pressed) {
            (KeyCode::Escape, true) => event_loop.exit(),
            (KeyCode::KeyR, true) => {
                self.renderer.switch_line_pipeline(&self.gpu_context);
            }
            _ => {
                self.camera_res
                    .camera_controller
                    .handle_key(code, is_pressed);
            }
        }
    }

    pub fn handle_mouse_scroll(&mut self, delta: MouseScrollDelta) {
        self.camera_res
            .camera_controller
            .handle_mouse_scroll(&delta);
    }

    pub fn handle_mouse_click(&mut self, button: &MouseButton, is_pressed: bool) {
        self.mouse_pressed = if let MouseButton::Left = *button {
            is_pressed
        } else {
            false
        }
    }

    pub fn handle_mouse_move(&mut self, delta: (f64, f64)) {
        if !self.mouse_pressed {
            return;
        }
        self.camera_res
            .camera_controller
            .handle_mouse(delta.0, delta.1);
    }
}
