use winit::event_loop::EventLoop;

use crate::app::App;

pub mod app;
pub mod camera;
pub mod engine;
pub mod playground;
pub mod render;
pub mod voxel;
pub mod world;
pub mod light;
pub mod ui;
pub mod utils;


pub fn run() -> anyhow::Result<()> {
    env_logger::init();

    let event_loop = EventLoop::new()?;

    let mut app = App::new(&event_loop);
    event_loop.run_app(&mut app)?;

    Ok(())
}
