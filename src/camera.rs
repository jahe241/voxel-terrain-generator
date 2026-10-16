use std::{f32::consts::FRAC_PI_2, sync::mpsc, time::Duration};

use cgmath::{InnerSpace, Matrix4, Point3, Rad, Vector3, Vector4};
use wgpu::util::DeviceExt;
use winit::{dpi::PhysicalPosition, event::*, keyboard::KeyCode};

use crate::{
    ui::{DevUI, UICommand},
    voxel::WorldPosition,
    world::world::World,
};

#[rustfmt::skip]
pub const OPENGL_TO_WGPU_MATRIX: cgmath::Matrix4<f32> = cgmath::Matrix4::from_cols(
    cgmath::Vector4::new(1.0, 0.0, 0.0, 0.0),
    cgmath::Vector4::new(0.0, 1.0, 0.0, 0.0),
    cgmath::Vector4::new(0.0, 0.0, 0.5, 0.0),
    cgmath::Vector4::new(0.0, 0.0, 0.5, 1.0),
);

const SAFE_FRAC_PI_2: f32 = FRAC_PI_2 - 0.0001;

pub struct Camera {
    pub position: Point3<f32>,
    yaw: Rad<f32>,
    pitch: Rad<f32>,
}

impl Camera {
    pub fn new<P: Into<Point3<f32>>, R: Into<Rad<f32>>>(position: P, yaw: R, pitch: R) -> Self {
        Self {
            position: position.into(),
            yaw: yaw.into(),
            pitch: pitch.into(),
        }
    }

    pub fn cacl_matrix(&self) -> Matrix4<f32> {
        let (sin_pitch, cos_pitch) = self.pitch.0.sin_cos();
        let (sin_yaw, cos_yaw) = self.yaw.0.sin_cos();

        Matrix4::look_to_rh(
            self.position,
            Vector3::new(cos_pitch * cos_yaw, sin_pitch, cos_pitch * sin_yaw),
            Vector3::unit_y(),
        )
    }
}

pub struct Projection {
    aspect: f32,
    fovy: Rad<f32>,
    znear: f32,
    zfar: f32,
}

impl Projection {
    pub fn new<F: Into<Rad<f32>>>(width: u32, height: u32, fovy: F, znear: f32, zfar: f32) -> Self {
        Self {
            aspect: width as f32 / height as f32,
            fovy: fovy.into(),
            znear,
            zfar,
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.aspect = width as f32 / height as f32;
    }

    pub fn calc_matrix(&self) -> Matrix4<f32> {
        // Reversed-Z projection, emitting depth directly in wgpu's [0, 1] range:
        // depth is 1.0 at the near plane, 0.0 at the far plane and drops off
        // like 1/z. On a float32 depth buffer this gives a constant *relative*
        // precision error of roughly `z * 2^-23` over the whole view range,
        // instead of the quadratic `z^2 / znear` blow-up of a standard
        // (non-reversed) projection.
        //
        // x/y rows use the same scale as cgmath's `perspective`, and the w row
        // is also identical (`w = -z_eye`), so FOV, aspect, winding and
        // clipping behave exactly as before. Only the depth mapping differs.
        let cot = 1.0 / (self.fovy / 2.0).0.tan();
        let c = self.znear / (self.zfar - self.znear);

        Matrix4::from_cols(
            Vector4::new(cot / self.aspect, 0.0, 0.0, 0.0),
            Vector4::new(0.0, cot, 0.0, 0.0),
            Vector4::new(0.0, 0.0, c, -1.0),
            Vector4::new(0.0, 0.0, c * self.zfar, 0.0),
        )
    }
}

pub struct CameraController {
    amount_left: f32,
    amount_right: f32,
    amount_forward: f32,
    amount_backward: f32,
    amount_up: f32,
    amount_down: f32,
    rotate_horizontal: f32,
    rotate_vertical: f32,
    scroll: f32,
    speed: f32,
    sensitivity: f32,
}

impl CameraController {
    pub fn new(speed: f32, sensitivity: f32) -> Self {
        Self {
            amount_left: 0.0,
            amount_right: 0.0,
            amount_forward: 0.0,
            amount_backward: 0.0,
            amount_up: 0.0,
            amount_down: 0.0,
            rotate_horizontal: 0.0,
            rotate_vertical: 0.0,
            scroll: 0.0,
            speed,
            sensitivity,
        }
    }

    pub fn handle_key(&mut self, key: KeyCode, is_pressed: bool) -> bool {
        let amount = if is_pressed { 1.0 } else { 0.0 };

        match key {
            KeyCode::KeyW => {
                self.amount_forward = amount;
                true
            }
            KeyCode::KeyS => {
                self.amount_backward = amount;
                true
            }
            KeyCode::KeyA => {
                self.amount_left = amount;
                true
            }
            KeyCode::KeyD => {
                self.amount_right = amount;
                true
            }
            KeyCode::Space => {
                self.amount_up = amount;
                true
            }
            KeyCode::ControlLeft => {
                self.amount_down = amount;
                true
            }
            _ => false,
        }
    }

    pub fn handle_mouse(&mut self, mouse_dx: f64, mouse_dy: f64) {
        self.rotate_horizontal = mouse_dx as f32;
        self.rotate_vertical = -mouse_dy as f32;
    }

    pub fn handle_mouse_scroll(&mut self, delta: &MouseScrollDelta) {
        self.scroll = match delta {
            MouseScrollDelta::LineDelta(_, scroll) => -scroll * 100.0,
            MouseScrollDelta::PixelDelta(PhysicalPosition { y: scroll, .. }) => *scroll as f32,
        }
    }

    pub fn update_camera(
        &mut self,
        camera: &mut Camera,
        dt: Duration,
        ui_sender: Option<&mpsc::Sender<UICommand>>,
    ) {
        let dt = dt.as_secs_f32();

        let (yaw_sin, yaw_cos) = camera.yaw.0.sin_cos();
        let forward = Vector3::new(yaw_cos, 0.0, yaw_sin).normalize();
        let right = Vector3::new(-yaw_sin, 0.0, yaw_cos).normalize();
        camera.position += forward * (self.amount_forward - self.amount_backward) * self.speed * dt;
        camera.position += right * (self.amount_right - self.amount_left) * self.speed * dt;
        // Move in/out (aka. "zoom")
        // Note: this isn't an actual zoom. The camera's position
        // changes when zooming. I've added this to make it easier
        // to get closer to an object you want to focus on.
        let (pitch_sin, pitch_cos) = camera.pitch.0.sin_cos();
        let scrollward =
            Vector3::new(pitch_cos * yaw_cos, pitch_sin, pitch_cos * yaw_sin).normalize();

        if let Some(sender) = ui_sender {
            let camera_position = WorldPosition {
                x: camera.position.x,
                y: camera.position.y,
                z: camera.position.z,
            };
            DevUI::send_commands(
                sender,
                vec![
                    UICommand::Message(
                        "Camera Look Vector".to_string(),
                        format!(
                            "({:.2}, {:.2}, {:.2})",
                            scrollward.x, scrollward.y, scrollward.z
                        ),
                    ),
                    UICommand::Message(
                        "Chunk Coord".to_string(),
                        format!(
                            "{:?}",
                            World::get_chunk_coord_from_world_coord(camera_position),
                        ),
                    ),
                    UICommand::Message(
                        "Camera Position".to_string(),
                        format!(
                            "x: {:.2} y: {:.2} z: {:.2}",
                            camera_position.x, camera_position.y, camera_position.z,
                        ),
                    ),
                ],
            );
        }

        camera.position += scrollward * self.scroll * dt * self.speed;
        self.scroll = 0.0;

        // Move up/down. Since we don't use roll, we can just
        // modify the y coordinate directly.
        camera.position.y += (self.amount_up - self.amount_down) * self.speed * dt;

        // Rotate
        camera.yaw += Rad(self.rotate_horizontal) * self.sensitivity * dt;
        camera.pitch += Rad(self.rotate_vertical) * self.sensitivity * dt;

        self.rotate_horizontal = 0.0;
        self.rotate_vertical = 0.0;

        if camera.pitch < -Rad(SAFE_FRAC_PI_2) {
            camera.pitch = -Rad(SAFE_FRAC_PI_2);
        } else if camera.pitch > Rad(SAFE_FRAC_PI_2) {
            camera.pitch = Rad(SAFE_FRAC_PI_2);
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CameraUniform {
    view_position: [f32; 4],
    view_proj: [[f32; 4]; 4],
}

impl Default for CameraUniform {
    fn default() -> Self {
        Self::new()
    }
}

impl CameraUniform {
    pub fn new() -> Self {
        use cgmath::SquareMatrix;
        Self {
            view_position: [0.0; 4],
            view_proj: cgmath::Matrix4::identity().into(),
        }
    }

    pub fn update_view_proj(&mut self, camera: &Camera, projection: &Projection) {
        self.view_position = camera.position.to_homogeneous().into();
        self.view_proj = (projection.calc_matrix() * camera.cacl_matrix()).into();
    }
}

pub struct CameraEngineResource {
    pub camera: Camera,
    pub projection: Projection,
    pub camera_controller: CameraController,
}

impl CameraEngineResource {
    pub fn new(width: u32, height: u32) -> Self {
        let camera = Camera::new((0.0, 0.0, 0.0), cgmath::Deg(0f32), cgmath::Deg(0f32));
        let projection = Projection::new(width, height, cgmath::Deg(45.0), 0.5, 5000.0);
        let camera_controller = CameraController::new(100.0, 0.4);

        Self {
            camera,
            projection,
            camera_controller,
        }
    }
}

pub struct CameraGPUResource {
    pub camera_uniform: CameraUniform,
    pub camera_bind_group_layout: wgpu::BindGroupLayout,
    pub camera_bind_group: wgpu::BindGroup,
    pub camera_buffer: wgpu::Buffer,
}

impl CameraGPUResource {
    pub fn new(device: &wgpu::Device) -> Self {
        let camera_uniform = CameraUniform::new();
        let camera_bind_group_layout =
            device.create_bind_group_layout(&CameraGPUResource::desc_layout());

        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("camera buffer"),
            contents: bytemuck::cast_slice(&[camera_uniform]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let camera_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Camera bind group"),
            layout: &camera_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
        });
        Self {
            camera_uniform,
            camera_bind_group_layout,
            camera_bind_group,
            camera_buffer,
        }
    }

    pub fn desc_layout() -> wgpu::BindGroupLayoutDescriptor<'static> {
        wgpu::BindGroupLayoutDescriptor {
            label: Some("Camera Bind group layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        }
    }
}
