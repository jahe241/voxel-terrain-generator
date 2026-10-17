use std::{
    collections::BTreeMap,
    sync::{Arc, mpsc},
};

use crate::render::context::GPUContext;

pub enum UICommand {
    Message(String, String),
    Remove(String),
}

pub struct DevUI {
    context: egui::Context,
    state: egui_winit::State,
    renderer: egui_wgpu::Renderer,
    window: Arc<winit::window::Window>,

    pub labels: BTreeMap<String, String>,
    pub ui_receiver: mpsc::Receiver<UICommand>,

    clipped_primitives: Vec<egui::ClippedPrimitive>,
    screen_descriptor: egui_wgpu::ScreenDescriptor,
    textures_to_free: Vec<egui::TextureId>,
}

impl DevUI {
    pub fn new(
        window: Arc<winit::window::Window>,
        device: &wgpu::Device,
        output_color_format: wgpu::TextureFormat,
        ui_receiver: mpsc::Receiver<UICommand>,
    ) -> Self {
        let context = egui::Context::default();
        let size = window.inner_size();
        let renderer = egui_wgpu::Renderer::new(
            device,
            output_color_format,
            egui_wgpu::RendererOptions {
                ..Default::default()
            },
        );
        let state = egui_winit::State::new(
            context.clone(),
            egui::ViewportId::ROOT,
            window.as_ref(),
            None,
            None,
            None,
        );
        Self {
            context,
            state,
            renderer,
            window,
            clipped_primitives: Vec::new(),
            screen_descriptor: egui_wgpu::ScreenDescriptor {
                size_in_pixels: [size.width, size.height],
                pixels_per_point: 1.0,
            },
            textures_to_free: Vec::new(),
            labels: BTreeMap::new(),
            ui_receiver,
        }
    }

    pub fn handle_window_event(&mut self, event: &winit::event::WindowEvent) -> bool {
        let response = self.state.on_window_event(&self.window, event);
        response.consumed
    }

    pub fn is_using_pointer(&self) -> bool {
        self.context.egui_is_using_pointer()
    }

    pub fn update(&mut self, gpu_context: &GPUContext) {
        // Collect inputs
        let input = self.state.take_egui_input(&self.window);

        // Collect the sent commands
        for command in self.ui_receiver.try_iter() {
            match command {
                UICommand::Message(title, message) => {
                    self.labels.insert(title, message);
                }
                UICommand::Remove(title) => {
                    self.labels.remove(&title);
                }
            }
        }

        // Run the ui pass
        self.context.begin_pass(input);
        egui::Window::new("Debug").show(&self.context, |ui| {
            for (title, message) in self.labels.iter() {
                ui.label(format!("{title}: {message}"));
            }
        });
        let full_output = self.context.end_pass();

        self.state
            .handle_platform_output(&self.window, full_output.platform_output);

        // Tesselate shapes into triangles
        let size = self.window.inner_size();
        self.screen_descriptor = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [size.width, size.height],
            pixels_per_point: full_output.pixels_per_point,
        };
        self.clipped_primitives = self
            .context
            .tessellate(full_output.shapes, full_output.pixels_per_point);

        // Upload font/textures. Draining both leaves delta emply wich matters: TexturesDelta panics on drop if unapplied
        let mut delta = full_output.textures_delta;
        for (id, deltas) in delta.set.drain() {
            for d in deltas {
                self.renderer
                    .update_texture(&gpu_context.device, &gpu_context.queue, id, &d);
            }
        }
        self.textures_to_free = delta.free.drain().collect();
    }

    pub fn render(
        &mut self,
        gpu_context: &GPUContext,
        render_pass: &mut wgpu::RenderPass<'static>,
        encoder: &mut wgpu::CommandEncoder,
    ) {
        self.renderer.update_buffers(
            &gpu_context.device,
            &gpu_context.queue,
            encoder,
            &self.clipped_primitives,
            &self.screen_descriptor,
        );
        self.renderer.render(
            render_pass,
            &self.clipped_primitives,
            &self.screen_descriptor,
        );
    }

    pub fn end_frame(&mut self) {
        for id in self.textures_to_free.drain(..) {
            self.renderer.free_texture(&id);
        }
    }

    pub fn send_command(sender: &mpsc::Sender<UICommand>, command: UICommand) {
        if let Err(e) = sender.send(command) {
            eprintln!("Error while sending to dev ui: {}", e);
        }
    }

    pub fn send_commands(sender: &mpsc::Sender<UICommand>, commands: Vec<UICommand>) {
        for command in commands {
            if let Err(e) = sender.send(command) {
                eprintln!("Error while sending to dev ui: {}", e);
            }
        }
    }
}
