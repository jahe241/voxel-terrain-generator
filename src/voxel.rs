#[repr(C)]
#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 3],
}

impl Vertex {
    const fn new(p: [f32; 3], n: [f32; 3], color: [f32; 3]) -> Self {
        Self {
            position: p,
            normal: n,
            color,
        }
    }
    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x3,
                    offset: 0,
                    shader_location: 0,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x3,
                    offset: std::mem::size_of::<[f32; 3]>() as u64,
                    shader_location: 1,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x3,
                    offset: std::mem::size_of::<[f32; 6]>() as u64,
                    shader_location: 2,
                },
            ],
        }
    }
}

#[rustfmt::skip]
pub const VERTICES: &[Vertex] = &[
    // +Z (front)
    Vertex::new([-0.5, -0.5,  0.5], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
    Vertex::new([ 0.5, -0.5,  0.5], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
    Vertex::new([ 0.5,  0.5,  0.5], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
    Vertex::new([-0.5,  0.5,  0.5], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
    // -Z (back)
    Vertex::new([-0.5, -0.5, -0.5], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]),
    Vertex::new([-0.5,  0.5, -0.5], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]),
    Vertex::new([ 0.5,  0.5, -0.5], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]),
    Vertex::new([ 0.5, -0.5, -0.5], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]),
    // +X (right)
    Vertex::new([ 0.5, -0.5,  0.5], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
    Vertex::new([ 0.5, -0.5, -0.5], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
    Vertex::new([ 0.5,  0.5, -0.5], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
    Vertex::new([ 0.5,  0.5,  0.5], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
    // -X (left)
    Vertex::new([-0.5, -0.5, -0.5], [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
    Vertex::new([-0.5, -0.5,  0.5], [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
    Vertex::new([-0.5,  0.5,  0.5], [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
    Vertex::new([-0.5,  0.5, -0.5], [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
    // +Y (top)
    Vertex::new([-0.5,  0.5, -0.5], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
    Vertex::new([-0.5,  0.5,  0.5], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
    Vertex::new([ 0.5,  0.5,  0.5], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
    Vertex::new([ 0.5,  0.5, -0.5], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
    // -Y (bottom)
    Vertex::new([-0.5, -0.5, -0.5], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0]),
    Vertex::new([ 0.5, -0.5, -0.5], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0]),
    Vertex::new([ 0.5, -0.5,  0.5], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0]),
    Vertex::new([-0.5, -0.5,  0.5], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0]),
];

#[rustfmt::skip]
pub const INDICES: &[u32] = &[
    // +Z
    0,  1,  2,    0,  2,  3,
    // -Z
    4,  5,  6,    4,  6,  7,
    // +X
    8,  9, 10,    8, 10, 11,
    // -X
    12, 13, 14,  12, 14, 15,
    // +Y
    16, 17, 18,  16, 18, 19,
    // -Y
    20, 21, 22,  20, 22, 23,
];

pub struct WorldPosition {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Debug, Copy, Clone)]
pub enum VoxelType {
    DIRT,
    AIR,
}

impl VoxelType {
    pub fn is_solid(&self) -> bool {
        if let VoxelType::AIR = self {
            false
        } else {
            true
        }
    }
}

pub struct Voxel {
    pub world_position: WorldPosition,
    pub voxel_type: VoxelType,
}

impl Voxel {
    pub fn new(world_position: WorldPosition, voxel_type: VoxelType) -> Self {
        Self {
            world_position,
            voxel_type,
        }
    }

    pub fn calc_vertices(&self) -> Vec<Vertex> {
        let mut vertices = Vec::from(VERTICES);
        for vertex in vertices.iter_mut() {
            vertex.position[0] = vertex.position[0] + self.world_position.x;
            vertex.position[1] = vertex.position[1] + self.world_position.y;
            vertex.position[2] = vertex.position[2] + self.world_position.z;
        }
        vertices
    }
}
