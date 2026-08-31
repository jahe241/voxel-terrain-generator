use std::{sync::Arc, time::Instant};

use winit::{
    application::ApplicationHandler, event::{DeviceEvent, ElementState, Event, KeyEvent, WindowEvent}, event_loop::{ActiveEventLoop, EventLoop}, keyboard::PhysicalKey, window::Window,
};

use crate::state::State;

pub struct App {
    state: Option<State>,
    last_frame_time: Instant,
}

impl App {
    pub fn new(_event_loop: &EventLoop<()>) -> Self {
        Self {
            state: None,
            last_frame_time: Instant::now(),
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        #[allow(unused_mut)]
        let mut window_attributes = Window::default_attributes();

        let window = Arc::new(event_loop.create_window(window_attributes).unwrap());

        {
            // If we are not on web we can use pollster to
            // await the window creation
            self.state = Some(pollster::block_on(State::new(window)).unwrap());
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        let app_state = match &mut self.state {
            Some(canvas) => canvas,
            None => return,
        };
        let now = Instant::now();
        let dt = now - self.last_frame_time;
        self.last_frame_time = now;
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => app_state.resize(size.width, size.height),
            WindowEvent::RedrawRequested => {
                app_state.update(dt);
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
        event_loop: &ActiveEventLoop,
        device_id: winit::event::DeviceId,
        event: winit::event::DeviceEvent,
    )
    {
        match event {
            DeviceEvent::MouseMotion{delta} => {
                if let Some(state) = &mut self.state {
                    state.handle_mouse(delta);
                }

            }
            _ => {}
        }
    }
}
