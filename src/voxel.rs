pub const VERTEX_SIZE: usize = std::mem::size_of::<Vertex>();

//pub const AO_LUT: [f32; 4] = [0.35, 0.6, 0.8, 1.0];
pub const AO_LUT: [f32; 4] = [1.0, 0.7, 0.4, 0.1];
pub const AO_LUT_LEN: usize = AO_LUT.len();

pub const VERTICES_PER_FACE: u8 = 4;

#[repr(C)]
#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 3],
    pub ao: f32,
}

impl Vertex {
    const fn new(p: [f32; 3], n: [f32; 3], color: [f32; 3]) -> Self {
        Self {
            position: p,
            normal: n,
            color,
            ao: 1.0,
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
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32,
                    offset: std::mem::size_of::<[f32; 9]>() as u64,
                    shader_location: 3,
                },
            ],
        }
    }
}

#[rustfmt::skip]
pub const VERTICES: &[Vertex] = &[
    // +Z (front)
    Vertex::new([-0.5, -0.5,  0.5], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]), // Left Down
    Vertex::new([ 0.5, -0.5,  0.5], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]), // Right Down
    Vertex::new([ 0.5,  0.5,  0.5], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]), // Right Up
    Vertex::new([-0.5,  0.5,  0.5], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]), // Left Up
    // -Z (back)
    Vertex::new([-0.5, -0.5, -0.5], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]), // Left Down
    Vertex::new([-0.5,  0.5, -0.5], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]), // Left Up
    Vertex::new([ 0.5,  0.5, -0.5], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]), // Right Up
    Vertex::new([ 0.5, -0.5, -0.5], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]), // Right Down
    // +X (right)
    Vertex::new([ 0.5, -0.5,  0.5], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]), // Down Front
    Vertex::new([ 0.5, -0.5, -0.5], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]), // Down Back
    Vertex::new([ 0.5,  0.5, -0.5], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]), // Up Back
    Vertex::new([ 0.5,  0.5,  0.5], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]), // Up Front
    // -X (left)
    Vertex::new([-0.5, -0.5, -0.5], [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]), // Down Back
    Vertex::new([-0.5, -0.5,  0.5], [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]), // Down Front
    Vertex::new([-0.5,  0.5,  0.5], [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]), // Up Front
    Vertex::new([-0.5,  0.5, -0.5], [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]), // Up Back
    // +Y (top)
    Vertex::new([-0.5,  0.5, -0.5], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]), // Left Back
    Vertex::new([-0.5,  0.5,  0.5], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]), // Left Front
    Vertex::new([ 0.5,  0.5,  0.5], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]), // Right Front
    Vertex::new([ 0.5,  0.5, -0.5], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]), // Right Back
    // -Y (bottom)
    Vertex::new([-0.5, -0.5, -0.5], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0]), // Left Back
    Vertex::new([ 0.5, -0.5, -0.5], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0]), // Right Back
    Vertex::new([ 0.5, -0.5,  0.5], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0]), // Right Front
    Vertex::new([-0.5, -0.5,  0.5], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0]), // Left Front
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

pub type WorldPosition = cgmath::Vector3<f32>;

#[derive(Debug, Copy, Clone)]
pub enum VoxelType {
    Air,
    Dirt,
    Stone,
}

impl VoxelType {
    pub fn is_solid(&self) -> bool {
        if let VoxelType::Air = self {
            false
        } else {
            true
        }
    }

    pub fn get_color(&self) -> [f32; 3] {
        match self {
            VoxelType::Air => [0f32, 0f32, 0f32],
            VoxelType::Dirt => [0f32, 1f32, 0f32],
            VoxelType::Stone => [0f32, 0f32, 1f32],
        }
    }
}

impl TryFrom<u32> for VoxelType {
    type Error = String;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(VoxelType::Air),
            1 => Ok(VoxelType::Dirt),
            2 => Ok(VoxelType::Stone),
            _ => Err(format!("Invalid value for VoxelType {value}")),
        }
    }
}

impl Into<u32> for VoxelType {
    fn into(self) -> u32 {
        match self {
            VoxelType::Air => 0,
            VoxelType::Dirt => 1,
            VoxelType::Stone => 2,
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub enum Facing {
    Up,
    Down,
    Left,
    Right,
    Front,
    Back,
}

pub enum Edge {
    LeftBack,
    LeftFront,
    RightBack,
    RightFront,
    LeftDown,
    LeftUp,
    RightDown,
    RightUp,
    DownBack,
    DownFront,
    UpBack,
    UpFront,
}

pub enum Corner {
    RightDownFront,
    RightDownBack,
    RightUpFront,
    RightUpBack,
    LeftDownFront,
    LeftDownBack,
    LeftUpFront,
    LeftUpBack,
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

    pub fn vertices_side(
        face: Facing,
        world_position: &WorldPosition,
        index_offset: u32,
    ) -> (Vec<Vertex>, Vec<u32>) {
        let mut vertices: Vec<Vertex>;
        let mut indices: Vec<u32> = Vec::from(&INDICES[0..6]);
        match face {
            Facing::Up => {
                vertices = Vec::from(&VERTICES[16..20]);
            }
            Facing::Down => {
                vertices = Vec::from(&VERTICES[20..]);
            }
            Facing::Back => {
                vertices = Vec::from(&VERTICES[4..8]);
            }
            Facing::Front => {
                vertices = Vec::from(&VERTICES[0..4]);
            }
            Facing::Right => {
                vertices = Vec::from(&VERTICES[8..12]);
            }
            Facing::Left => {
                vertices = Vec::from(&VERTICES[12..16]);
            }
        }
        // Calculate world position for vertices
        for vertex in vertices.iter_mut() {
            vertex.position[0] = vertex.position[0] + world_position.x;
            vertex.position[1] = vertex.position[1] + world_position.y;
            vertex.position[2] = vertex.position[2] + world_position.z;
        }
        // Index offset so the right vertices are indexed
        indices = indices.iter().map(|e| index_offset + e).collect();

        // Color Faces

        (vertices, indices)
    }

    pub fn vertices_side_sized(
        face: Facing,
        world_position: &WorldPosition,
        width: u32,
        height: u32,
        index_offset: u32,
        corner_ao: [f32; 4],
    ) -> (Vec<Vertex>, Vec<u32>) {
        let mut vertices: Vec<Vertex>;
        let mut indices: Vec<u32> = Vec::from(&INDICES[0..6]);

        match face {
            Facing::Up => {
                vertices = Vec::from(&VERTICES[16..20]);
            }
            Facing::Down => {
                vertices = Vec::from(&VERTICES[20..]);
            }
            Facing::Back => {
                vertices = Vec::from(&VERTICES[4..8]);
            }
            Facing::Front => {
                vertices = Vec::from(&VERTICES[0..4]);
            }
            Facing::Right => {
                vertices = Vec::from(&VERTICES[8..12]);
            }
            Facing::Left => {
                vertices = Vec::from(&VERTICES[12..16]);
            }
        }

        let (w_axis, h_axis) = match face {
            Facing::Front | Facing::Back => (0usize, 1usize),
            Facing::Left | Facing::Right => (1usize, 2usize),
            Facing::Up | Facing::Down => (2usize, 0usize),
        };

        let (w, h) = (width as f32, height as f32);

        for (i, vertex) in vertices.iter_mut().enumerate() {
            vertex.ao = corner_ao[i];
            if vertex.position[w_axis] > 0.0 {
                vertex.position[w_axis] = w - 0.5;
            }
            if vertex.position[h_axis] > 0.0 {
                vertex.position[h_axis] = h - 0.5;
            }
            vertex.position[0] += world_position.x;
            vertex.position[1] += world_position.y;
            vertex.position[2] += world_position.z;
        }

        indices = indices.iter().map(|e| index_offset + e).collect();
        (vertices, indices)
    }

    pub fn vertices_side_sized_wo_offset(
        face: Facing,
        world_position: &WorldPosition,
        width: u32,
        height: u32,
        color: [f32; 3],
        corner_ao: [f32; 4],
    ) -> (Vec<Vertex>, Vec<u32>) {
        let mut vertices: Vec<Vertex>;
        let mut indices: Vec<u32> = Vec::from(&INDICES[0..6]);

        match face {
            Facing::Up => {
                vertices = Vec::from(&VERTICES[16..20]);
            }
            Facing::Down => {
                vertices = Vec::from(&VERTICES[20..]);
            }
            Facing::Back => {
                vertices = Vec::from(&VERTICES[4..8]);
            }
            Facing::Front => {
                vertices = Vec::from(&VERTICES[0..4]);
            }
            Facing::Right => {
                vertices = Vec::from(&VERTICES[8..12]);
            }
            Facing::Left => {
                vertices = Vec::from(&VERTICES[12..16]);
            }
        }

        let (w_axis, h_axis) = match face {
            Facing::Front | Facing::Back => (0usize, 1usize),
            Facing::Left | Facing::Right => (1usize, 2usize),
            Facing::Up | Facing::Down => (2usize, 0usize),
        };

        let (w, h) = (width as f32, height as f32);

        for (i, vertex) in vertices.iter_mut().enumerate() {
            vertex.ao = corner_ao[i];
            if vertex.position[w_axis] > 0.0 {
                vertex.position[w_axis] = w - 0.5;
            }
            if vertex.position[h_axis] > 0.0 {
                vertex.position[h_axis] = h - 0.5;
            }
            vertex.position[0] += world_position.x;
            vertex.position[1] += world_position.y;
            vertex.position[2] += world_position.z;

            vertex.color = color;
        }

        (vertices, indices)
    }
}
