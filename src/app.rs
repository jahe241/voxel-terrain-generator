use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use winit::{
    application::ApplicationHandler,
    event::{DeviceEvent, KeyEvent, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::PhysicalKey,
    window::Window,
};

use crate::engine;

pub struct App {
    engine: Option<engine::Engine>,
    last_frame_time: Instant,
}

impl App {
    pub fn new(_event_loop: &EventLoop<()>) -> Self {
        Self {
            engine: None,
            last_frame_time: Instant::now(),
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        #[allow(unused_mut)]
        let mut window_attributes = Window::default_attributes();

        let window = Arc::new(event_loop.create_window(window_attributes).unwrap());

        let engine = Some(pollster::block_on(engine::Engine::new(window.clone())).unwrap());
        self.engine = engine;
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        let app_state = match &mut self.engine {
            Some(context) => context,
            None => return,
        };
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => app_state.resize(size.width, size.height),
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = now - self.last_frame_time;
                self.last_frame_time = now;
                /*
                 *
                // Cap rendering at ~60 fps
                let min_frame_time = 1f64 / 60f64;
                let wait_time = min_frame_time - dt.as_secs_f64();
                if wait_time > 0f64 {
                    std::thread::sleep(Duration::from_secs_f64(wait_time));
                }
                */
                app_state.update(dt);
                let fps = 1000f64 / dt.as_millis() as f64;
                println!("FPS: {fps}");
                match app_state.render() {
                    Ok(_) => {}
                    Err(e) => {
                        log::error!("{e}");
                        event_loop.exit();
                    }
                }
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state: key_state,
                        ..
                    },
                ..
            } => app_state.handle_key(event_loop, code, key_state.is_pressed()),
            WindowEvent::MouseWheel { delta, .. } => {
                app_state.handle_mouse_scroll(delta);
            }
            WindowEvent::MouseInput { state, button, .. } => {
                app_state.handle_mouse_click(&button, state.is_pressed())
            }
            _ => {}
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: winit::event::DeviceId,
        event: winit::event::DeviceEvent,
    ) {
        match event {
            DeviceEvent::MouseMotion { delta } => {
                if let Some(state) = &mut self.engine {
                    state.handle_mouse_move(delta);
                }
            }
            _ => {}
        }
    }
}
