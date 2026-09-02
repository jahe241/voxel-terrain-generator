use crate::{voxel::{INDICES, Vertex, Voxel, WorldPosition}, world::chunk::Chunk};

pub struct Scene {
    pub chunks: Vec<Chunk>,
}

impl Default for Scene {
    fn default() -> Self {
        let chunk = Chunk::new_flat();
        Self { chunks: vec![chunk] }
    }
}
