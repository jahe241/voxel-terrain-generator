use winit::event_loop::EventLoop;

use crate::{app::App, state::State};

pub mod app;
pub mod state;

pub fn run() -> anyhow::Result<()> {
    env_logger::init();

    let event_loop = EventLoop::new()?;

    let mut app = App::new(&event_loop);
    event_loop.run_app(&mut app)?;

    Ok(())
}
