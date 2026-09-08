use std::collections::HashMap;
use std::sync::mpsc;

use noise::Perlin;

pub const CHUNK_VIEW_DISTANCE: i32 = 20;
pub const CHUNK_Y_MAX: i32 = 5;
pub const CHUNK_Y_MIN: i32 = -5;

pub const GENERATION_BUDGET: usize = 32;

use crate::{
    camera::Camera,
    voxel::{Facing, WorldPosition},
    world::{
        chunk::{CHUNK_SIZE, Chunk, ChunkBorders, ChunkCoord},
        mesher::ChunkMesh,
        terrain_builders::TerrainPerlinBuilder,
    },
};

#[derive(Clone, Debug)]
pub enum ChunkState {
    Requested,
    Generating,
    Generated(Chunk),
    Meshing(Chunk),
    Meshed(Chunk, ChunkMesh),
}

pub type ChunkMap = HashMap<ChunkCoord, ChunkState>;

pub struct World {
    pub chunks: ChunkMap,
    pub sun_position: WorldPosition,
    pub noise_fn: noise::Perlin,
    generating_channel: (
        mpsc::Sender<(ChunkCoord, Chunk)>,
        mpsc::Receiver<(ChunkCoord, Chunk)>,
    ),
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
            generating_channel: mpsc::channel(),
        }
    }

    pub fn get_chunk_data(&self, chunk_coord: &ChunkCoord) -> Option<Chunk> {
        let chunk_state = self.chunks.get(chunk_coord);
        match chunk_state {
            Some(
                ChunkState::Generated(chunk)
                | ChunkState::Meshing(chunk)
                | ChunkState::Meshed(chunk, _),
            ) => Some(chunk.clone()),
            _ => None,
        }
    }

    pub fn get_chunk_borders(&self, chunk_coord: &ChunkCoord) -> ChunkBorders {
        let up = {
            let chunk_data =
                self.get_chunk_data(&[chunk_coord[0], chunk_coord[1] + 1, chunk_coord[2]]);
            if let Some(chunk) = chunk_data {
                chunk.get_chunk_slice(Facing::Down)
            } else {
                [0; 32]
            }
        };
        let down = {
            let chunk_data =
                self.get_chunk_data(&[chunk_coord[0], chunk_coord[1] - 1, chunk_coord[2]]);
            if let Some(chunk) = chunk_data {
                chunk.get_chunk_slice(Facing::Up)
            } else {
                [0; 32]
            }
        };

        let left = {
            let chunk_data =
                self.get_chunk_data(&[chunk_coord[0] - 1, chunk_coord[1], chunk_coord[2]]);
            if let Some(chunk) = chunk_data {
                chunk.get_chunk_slice(Facing::Right)
            } else {
                [0; 32]
            }
        };

        let right = {
            let chunk_data =
                self.get_chunk_data(&[chunk_coord[0] + 1, chunk_coord[1], chunk_coord[2]]);
            if let Some(chunk) = chunk_data {
                chunk.get_chunk_slice(Facing::Left)
            } else {
                [0; 32]
            }
        };

        let front = {
            let chunk_data =
                self.get_chunk_data(&[chunk_coord[0], chunk_coord[1], chunk_coord[2] + 1]);
            if let Some(chunk) = chunk_data {
                chunk.get_chunk_slice(Facing::Back)
            } else {
                [0; 32]
            }
        };

        let back = {
            let chunk_data =
                self.get_chunk_data(&[chunk_coord[0], chunk_coord[1], chunk_coord[2] - 1]);
            if let Some(chunk) = chunk_data {
                chunk.get_chunk_slice(Facing::Front)
            } else {
                [0; 32]
            }
        };

        ChunkBorders {
            up,
            down,
            left,
            right,
            front,
            back,
        }
    }

    pub fn get_chunk_coord_from_world_coord(world_position: WorldPosition) -> ChunkCoord {
        let chunk_x = (world_position.x / CHUNK_SIZE as f32).floor() as i32;
        let chunk_y = (world_position.y / CHUNK_SIZE as f32).floor() as i32;
        let chunk_z = (world_position.z / CHUNK_SIZE as f32).floor() as i32;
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

    pub fn set_chunks_to_meshing(&mut self, coords: &[ChunkCoord]) {
        for coord in coords {
            let chunk_state = self.chunks.get(coord);
            if let Some(ChunkState::Generated(chunk)) = chunk_state {
                self.chunks
                    .insert(*coord, ChunkState::Meshing(chunk.clone()));
            }
        }
    }

    pub fn set_chunks_to_generating(&mut self, coords: &[ChunkCoord]) {
        for coord in coords {
            self.chunks.insert(*coord, ChunkState::Generating);
        }
    }

    pub fn update_requested_chunks(&mut self, camera: &Camera) {
        let camera_chunk_coord = World::get_chunk_coord_from_world_coord(
            (camera.position.x, camera.position.y, camera.position.z).into(),
        );
        for x in -CHUNK_VIEW_DISTANCE..CHUNK_VIEW_DISTANCE + 1 {
            for z in -CHUNK_VIEW_DISTANCE..CHUNK_VIEW_DISTANCE + 1 {
                for y in CHUNK_Y_MIN..=CHUNK_Y_MAX {
                    let chunk_coord = [camera_chunk_coord[0] + x, y, camera_chunk_coord[2] + z];
                    if !self.chunks.contains_key(&chunk_coord) {
                        self.chunks.insert(chunk_coord, ChunkState::Requested);
                    }
                }
            }
        }
    }

    pub fn generate_requested_chunks(
        &mut self,
        thread_pool: &threadpool::ThreadPool,
        camera: &Camera,
    ) {
        let camera_position = World::get_chunk_coord_from_world_coord(
            (camera.position.x, camera.position.y, camera.position.z).into(),
        );
        let noise_clone = self.noise_fn.clone();
        let mut requested: Vec<ChunkCoord> = self
            .chunks
            .iter()
            .filter(|e| matches!(*e.1, ChunkState::Requested))
            .map(|e| *e.0)
            .collect();
        requested.sort_by_key(|e| {
            let d = [camera_position[0] - e[0], camera_position[2] - e[2]];
            d[0] * d[0] + d[1] * d[1]
        });
        for coord in requested.into_iter().take(GENERATION_BUDGET) {
            let coord_clone = coord.clone();
            let sender_clone = self.generating_channel.0.clone();
            thread_pool.execute(move || {
                let chunk = TerrainPerlinBuilder::build_chunk(noise_clone, coord_clone);
                sender_clone.send((coord_clone, chunk));
            });
            self.chunks.insert(coord, ChunkState::Generating);
        }

        for (coord, chunk) in self.generating_channel.1.try_iter() {
            self.chunks.insert(coord, ChunkState::Generated(chunk));
        }
    }

    pub fn unload_chunks(&mut self, camera: &Camera) -> Vec<ChunkCoord> {
        let camera_chunk_coord = World::get_chunk_coord_from_world_coord(
            (camera.position.x, camera.position.y, camera.position.z).into(),
        );
        let mut coords_to_remove: Vec<ChunkCoord> = Vec::new();
        for (coord, _) in self.chunks.iter() {
            let distance_vec = [
                (camera_chunk_coord[0] - coord[0]).abs(),
                (camera_chunk_coord[1] - coord[1]).abs(),
                (camera_chunk_coord[2] - coord[2]).abs(),
            ];
            if distance_vec[0] > CHUNK_VIEW_DISTANCE + 2
                || distance_vec[2] > CHUNK_VIEW_DISTANCE + 2
            {
                coords_to_remove.push(*coord);
            }
        }
        for coord in coords_to_remove.iter() {
            self.chunks.remove(coord);
        }
        coords_to_remove
    }

    pub fn update(&mut self, camera: &Camera, thread_pool: &threadpool::ThreadPool) {
        self.update_requested_chunks(camera);
        self.generate_requested_chunks(thread_pool, camera);
    }
}

impl Default for World {
    fn default() -> Self {
        let chunks = ChunkMap::new();
        let perlin_function = noise::Perlin::new(420);

        Self {
            chunks,
            sun_position: (0f32, 0f32, 0f32).into(),
            noise_fn: perlin_function,
            generating_channel: mpsc::channel(),
        }
    }
}
