use std::time::Instant;
use std::{sync::Arc, time::Duration};

use std::sync::mpsc;

use winit::{
    event::{MouseButton, MouseScrollDelta},
    event_loop::ActiveEventLoop,
    keyboard::KeyCode,
};

use crate::ui::{self, DevUI, UICommand};
use crate::world::chunk::Chunk;
use crate::{
    camera::{self, CameraEngineResource},
    render::{context, renderer},
    world::{
        chunk::ChunkCoord,
        mesher::ChunkMesh,
        world::{ChunkState, World},
    },
};

type EngineChannels = (
    mpsc::Sender<(ChunkCoord, Chunk, ChunkMesh)>,
    mpsc::Receiver<(ChunkCoord, Chunk, ChunkMesh)>,
);

pub struct Engine {
    pub gpu_context: context::GPUContext,
    pub renderer: renderer::Renderer,
    pub camera_res: camera::CameraEngineResource,
    pub mouse_pressed: bool,
    pub world: World,

    dev_ui: ui::DevUI,

    gen_thread_pool: threadpool::ThreadPool,
    mesh_thread_pool: threadpool::ThreadPool,

    mesh_channel: EngineChannels,

    mesh_time_channel: (mpsc::Sender<f64>, mpsc::Receiver<f64>),
    mesh_time_avg: f64,
    mesh_count: u64,

    ui_sender: mpsc::Sender<UICommand>,
}

impl Engine {
    pub async fn new(window: Arc<winit::window::Window>) -> anyhow::Result<Self> {
        let gpu_context = pollster::block_on(context::GPUContext::new(window.clone()))?;
        let (sender, receiver) = mpsc::channel::<UICommand>();
        let renderer = renderer::Renderer::new(&gpu_context, sender.clone())?;
        let camera = CameraEngineResource::new(gpu_context.config.width, gpu_context.config.height);
        let dev_ui = ui::DevUI::new(
            window,
            &gpu_context.device,
            gpu_context.config.format,
            receiver,
        );

        let thread_count: usize = {
            if let Ok(s) = std::thread::available_parallelism() {
                s.into()
            } else {
                8
            }
        };

        Ok(Self {
            gpu_context,
            renderer,
            camera_res: camera,
            mouse_pressed: false,
            world: World::new(sender.clone()),
            gen_thread_pool: threadpool::ThreadPool::new(thread_count / 2),
            mesh_thread_pool: threadpool::ThreadPool::new(thread_count / 2),
            mesh_channel: mpsc::channel(),
            dev_ui,
            ui_sender: sender,
            mesh_time_channel: mpsc::channel(),
            mesh_count: 0,
            mesh_time_avg: 0.0,
        })
    }

    pub fn update(&mut self, delta: Duration) {
        self.camera_res.camera_controller.update_camera(
            &mut self.camera_res.camera,
            delta,
            Some(&self.ui_sender),
        );

        self.world
            .update(&self.camera_res.camera, &self.gen_thread_pool);
        let chunks_to_unload = self.world.unload_chunks(&self.camera_res.camera);
        self.renderer.unload_chunks(&chunks_to_unload);

        // Start meshing threads
        for (coord, chunk) in self.world.get_to_be_meshed_chunks().iter() {
            let sender_clone = self.mesh_channel.0.clone();
            let coord_clone = *coord;
            let chunk_clone = chunk.clone();

            let before = Instant::now();
            let chunk_borders = self.world.get_chunk_borders(&coord_clone);
            let after = Instant::now();
            let diff = after - before;
            DevUI::send_command(
                &self.ui_sender,
                UICommand::Message(
                    "Chunk borders time".to_string(),
                    format!("{:.2}us", diff.as_secs_f64() * 1000.0 * 1000.0),
                ),
            );

            let time_sender = self.mesh_time_channel.0.clone();
            self.mesh_thread_pool.execute(move || {
                let chunk_mesh = ChunkMesh::mesh_chunk_greedy_fast(
                    &chunk_clone,
                    &chunk_borders,
                    Some(time_sender),
                );
                if let Err(e) = sender_clone.send((coord_clone, chunk_clone, chunk_mesh)) {
                    println!("Error in meshing thread: {}", e);
                }
            });
            self.world.set_chunks_to_meshing(&[*coord]);
        }
        // Collect result of the meshing threads
        let mut chunk_meshs: Vec<(ChunkCoord, ChunkMesh)> = Vec::new();
        for (coord, chunk, chunk_mesh) in self.mesh_channel.1.try_iter() {
            // Only consume the result, when the chunk mesh is still needed
            if let Some(ChunkState::Meshing(_)) = self.world.chunks.get(&coord) {
                self.world
                    .chunks
                    .insert(coord, ChunkState::Meshed(chunk, chunk_mesh.clone()));
                chunk_meshs.push((coord, chunk_mesh));
            }
        }
        // Upload meshed chunks to renderer
        self.renderer
            .take_meshed_chunks(chunk_meshs, &self.gpu_context);

        // Debug UI calculate meshing time
        let mut mesh_time_batch = 0f64;
        let mut mesh_batch_count = 0u64;
        for mesh_time in self.mesh_time_channel.1.try_iter() {
            mesh_time_batch += mesh_time;
            mesh_batch_count += 1;
        }
        if mesh_batch_count > 0 {
            let mesh_time_batch_avg = mesh_time_batch / mesh_batch_count as f64;
            if self.mesh_time_avg == 0.0 {
                self.mesh_time_avg = mesh_time_batch_avg;
            } else {
                const ALPHA: f64 = 0.1;
                self.mesh_time_avg += ALPHA * (mesh_time_batch_avg - self.mesh_time_avg);
            }
        }
        self.mesh_count += mesh_batch_count;

        DevUI::send_commands(
            &self.ui_sender,
            vec![
                UICommand::Message(
                    "FPS".to_string(),
                    format!("{:.0}", 1f64 / delta.as_secs_f64()),
                ),
                UICommand::Message(
                    "Frame time".to_string(),
                    format!("{:.0} ms", delta.as_secs_f64() * 1000.0),
                ),
                UICommand::Message(
                    "Average Mesh Time".to_string(),
                    format!("{:.2}us", self.mesh_time_avg * 1000f64 * 1000f64),
                ),
                UICommand::Message(
                    "Mesh Time Count".to_string(),
                    format!("{}", self.mesh_count),
                ),
            ],
        );

        self.dev_ui.update(&self.gpu_context);
    }

    pub fn render(&mut self) -> anyhow::Result<()> {
        self.gpu_context.window.request_redraw();

        if !self.gpu_context.is_surface_configured {
            return Ok(());
        }

        self.renderer.render(
            &self.gpu_context,
            &self.camera_res,
            &self.world,
            &mut self.dev_ui,
        )?;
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
