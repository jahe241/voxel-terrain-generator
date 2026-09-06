use std::collections::HashMap;

use noise::{NoiseFn, Perlin};

use crate::{
    voxel::WorldPosition,
    world::{
        chunk::{CHUNK_SIZE, Chunk, ChunkCoord},
        terrain_builders::TerrainPerlinBuilder,
    },
};

pub type ChunkMap = HashMap<ChunkCoord, Chunk>;

pub struct Scene {
    pub chunks: ChunkMap,
    pub sun_position: WorldPosition,
    pub noise_fn: Box<dyn NoiseFn<f64, 2>>,
}

impl Scene {
    pub fn new_flat() -> Self {
        let chunk = Chunk::new_flat();
        let mut chunk_map = HashMap::new();
        chunk_map.insert((0, 0, 0).into(), chunk);
        let noise_fn = Box::new(Perlin::new(420));
        Self {
            chunks: chunk_map,
            sun_position: (0f32, 0f32, 0f32).into(),
            noise_fn,
        }
    }

    pub fn get_chunk_coord_from_world_coord(world_position: WorldPosition) -> ChunkCoord {
        let chunk_x = (world_position.x / CHUNK_SIZE as f32).round() as i32;
        let chunk_y = (world_position.y / CHUNK_SIZE as f32).round() as i32;
        let chunk_z = (world_position.z / CHUNK_SIZE as f32).round() as i32;
        [chunk_x, chunk_y, chunk_z]
    }
}

impl Default for Scene {
    fn default() -> Self {
        let mut chunks = ChunkMap::new();
        let perlin_function = noise::Perlin::new(420);

        for x in -10..10 {
            for z in -10..10 {
                let chunk = TerrainPerlinBuilder::build_chunk(perlin_function, [x, 0, z]);
                chunks.insert((x, 0, z).into(), chunk);
            }
        }
        Self {
            chunks,
            sun_position: (0f32, 0f32, 0f32).into(),
            noise_fn: Box::new(perlin_function),
        }
    }
}
