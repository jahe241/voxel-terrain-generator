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
    world::scene::Scene,
};

pub struct Engine {
    pub gpu_context: context::GPUContext,
    pub renderer: renderer::Renderer,
    pub camera: camera::CameraEngineResource,
    pub mouse_pressed: bool,
    pub scene: Scene,
}

impl Engine {
    pub async fn new(window: Arc<winit::window::Window>) -> anyhow::Result<Self> {
        let gpu_context = pollster::block_on(context::GPUContext::new(window))?;
        let renderer = renderer::Renderer::new(&gpu_context)?;
        let camera = CameraEngineResource::new(gpu_context.config.width, gpu_context.config.height);

        Ok(Self {
            gpu_context,
            renderer,
            camera,
            mouse_pressed: false,
            scene: Scene::default(),
        })
    }

    pub fn update(&mut self, delta: Duration) {
        self.camera
            .camera_controller
            .update_camera(&mut self.camera.camera, delta);
    }

    pub fn render(&mut self) -> anyhow::Result<()> {
        self.gpu_context.window.request_redraw();

        if !self.gpu_context.is_surface_configured {
            return Ok(());
        }

        self.renderer
            .render(&self.gpu_context, &self.camera, &mut self.scene)?;
        Ok(())
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.gpu_context.resize(width, height);
        self.camera.projection.resize(width, height);
        self.renderer.resize(&self.gpu_context);
    }

    pub fn handle_key(&mut self, event_loop: &ActiveEventLoop, code: KeyCode, is_pressed: bool) {
        match (code, is_pressed) {
            (KeyCode::Escape, true) => event_loop.exit(),
            (KeyCode::KeyR, true) => {
                self.renderer.switch_line_pipeline(&self.gpu_context);
            }
            _ => {
                self.camera.camera_controller.handle_key(code, is_pressed);
            }
        }
    }

    pub fn handle_mouse_scroll(&mut self, delta: MouseScrollDelta) {
        self.camera.camera_controller.handle_mouse_scroll(&delta);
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
        self.camera.camera_controller.handle_mouse(delta.0, delta.1);
    }
}
