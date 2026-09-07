use std::collections::HashMap;

use noise::{NoiseFn, Perlin};

pub const CHUNK_VIEW_DISTANCE: i32 = 10;

use crate::{
    camera::Camera,
    voxel::WorldPosition,
    world::{
        chunk::{CHUNK_SIZE, Chunk, ChunkCoord},
        terrain_builders::TerrainPerlinBuilder,
    },
};

pub enum ChunkState {
    Requested,
    Generated(Chunk),
    Meshed,
}

pub type ChunkMap = HashMap<ChunkCoord, ChunkState>;

pub struct World {
    pub chunks: ChunkMap,
    pub sun_position: WorldPosition,
    pub noise_fn: noise::Perlin,
}

impl World {
    pub fn new_flat() -> Self {
        let chunk = Chunk::new_flat();
        let mut chunk_map = ChunkMap::new();
        chunk_map.insert((0, 0, 0).into(), ChunkState::Generated(chunk));
        let noise_fn = Perlin::new(420);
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

    fn are_adjecent_chunk_generated(&self, chunk_coord: &ChunkCoord) -> bool {
        for x in -1..2 {
            for y in -1..2 {
                for z in -1..2 {
                    if x == 0 && y == 0 && z == 0 {
                        continue;
                    }
                    let other_chunk = self.chunks.get(&[
                        chunk_coord[0] + x,
                        chunk_coord[1] + y,
                        chunk_coord[2] + z,
                    ]);
                    if let None = other_chunk {
                        return false;
                    }
                    if let ChunkState::Requested = other_chunk.unwrap() {
                        return false;
                    }
                }
            }
        }
        true
    }

    pub fn get_to_be_meshed_chunks(&self) -> Vec<(ChunkCoord, Chunk)> {
        let mut ret: Vec<(ChunkCoord, Chunk)> = Vec::new();
        for (coord, state) in self.chunks.iter() {
            if let ChunkState::Generated(chunk) = state {
                if self.are_adjecent_chunk_generated(coord) {
                    ret.push((*coord, chunk.clone()));
                }
            }
        }
        ret
    }

    pub fn update_requested_chunks(&mut self, camera: &Camera) {
        let camera_chunk_coord = World::get_chunk_coord_from_world_coord(
            (camera.position.x, camera.position.y, camera.position.z).into(),
        );
        for x in -CHUNK_VIEW_DISTANCE..CHUNK_VIEW_DISTANCE {
            for z in -CHUNK_VIEW_DISTANCE..CHUNK_VIEW_DISTANCE {
                for y in -CHUNK_VIEW_DISTANCE..CHUNK_VIEW_DISTANCE {
                    let chunk_coord = [
                        camera_chunk_coord[0] + x,
                        camera_chunk_coord[1] + y,
                        camera_chunk_coord[2] + z,
                    ];
                    if !self.chunks.contains_key(&chunk_coord) {
                        self.chunks.insert(chunk_coord, ChunkState::Requested);
                    }
                }
            }
        }
    }

    pub fn generate_requested_chunks(&mut self) {
        for (coord, chunk_state) in self.chunks.iter_mut() {
            if let ChunkState::Requested = chunk_state {
                let chunk = TerrainPerlinBuilder::build_chunk(self.noise_fn, *coord);
                *chunk_state = ChunkState::Generated(chunk);
            }
        }
    }

    pub fn update(&mut self, camera: &Camera) {
        self.update_requested_chunks(camera);
        self.generate_requested_chunks();
    }
}

impl Default for World {
    fn default() -> Self {
        let mut chunks = ChunkMap::new();
        let perlin_function = noise::Perlin::new(420);

        for x in -10..10 {
            for z in -10..10 {
                let chunk = TerrainPerlinBuilder::build_chunk(perlin_function, [x, 0, z]);
                chunks.insert((x, 0, z).into(), ChunkState::Generated(chunk));
            }
        }
        Self {
            chunks,
            sun_position: (0f32, 0f32, 0f32).into(),
            noise_fn: perlin_function,
        }
    }
}
