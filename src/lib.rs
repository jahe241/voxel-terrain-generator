use winit::event_loop::EventLoop;

use crate::{app::App, camera::{Camera, OPENGL_TO_WGPU_MATRIX, Projection}};

use cgmath::prelude::*;

pub mod app;
pub mod camera;
pub mod model;
pub mod playground;
pub mod resources;
pub mod render;
pub mod engine;
pub mod voxel;
pub mod world;


#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct LightUniform {
    pub position: [f32; 3],
    padding: u32,
    pub color: [f32; 3],
    padding2: u32,
}


pub fn run() -> anyhow::Result<()> {
    env_logger::init();

    let event_loop = EventLoop::new()?;

    let mut app = App::new(&event_loop);
    event_loop.run_app(&mut app)?;

    Ok(())
}
