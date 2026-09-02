use std::{sync::Arc, time::Duration};

use winit::{
    event::{MouseButton, MouseScrollDelta},
    event_loop::ActiveEventLoop,
    keyboard::KeyCode,
};

use crate::render::{context, renderer, texture};

pub struct Engine {
    pub gpu_context: context::GPUContext,
    pub renderer: renderer::Renderer,

}

impl Engine {
    pub async fn new(window: Arc<winit::window::Window>) -> anyhow::Result<Self> {
        let gpu_context = pollster::block_on(context::GPUContext::new(window))?;
        let renderer = renderer::Renderer::new(&gpu_context)?;

        Ok(Self {
            gpu_context,
            renderer,
        })
    }

    pub fn update(&mut self, delta: Duration) {
        todo!()
    }

    pub fn render(&mut self) -> anyhow::Result<()> {
        self.gpu_context.window.request_redraw();

        if !self.gpu_context.is_surface_configured {
            return Ok(());
        }

        self.renderer.render(gpu_context, camera);

    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.gpu_context.resize(width, height);
        self.depth_texture = texture::Texture::create_depth_texture(
            &self.gpu_context.device,
            &self.gpu_context.config,
            "Depth Texture",
        );
        self.camera_res.projection.resize(width, height);
    }

    pub fn handle_key(&mut self, event_loop: &ActiveEventLoop, key: KeyCode, is_pressed: bool) {
        todo!()
    }

    pub fn handle_mouse_scroll(&mut self, delta: MouseScrollDelta) {
        todo!()
    }

    pub fn handle_mouse_click(&mut self, button: &MouseButton, is_pressed: bool) {
        todo!()
    }

    pub fn handle_mouse_move(&mut self, delta: (f64, f64)) {
        todo!()
    }
}
