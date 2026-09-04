use crate::world::{terrain_builders::TerrainPerlinBuilder, chunk::Chunk};

pub struct Scene {
    pub chunks: Vec<Chunk>,
}

impl Scene {
    pub fn new_flat() -> Self {
        let chunk = Chunk::new_flat();
        Self {
            chunks: vec![chunk],
        }
    }
}

impl Default for Scene {
    fn default() -> Self {
        let mut chunks: Vec<Chunk> = Vec::new();
        let perlin_function = noise::Perlin::new(420);

        for x in -2..2 {
            for z in -2..2 {
                let chunk = TerrainPerlinBuilder::build_chunk(perlin_function, [x, 0, z]);
                chunks.push(chunk);
            }
        }
        Self { chunks }
    }
}
