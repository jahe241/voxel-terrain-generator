use std::{sync::mpsc, time::Instant};

use noise::NoiseFn;

use crate::{
    ui::UICommand,
    voxel::VoxelType,
    world::chunk::{CELL_COUNT, CHUNK_SIZE, Chunk, ChunkCoord},
};

pub const STONE_HEIGHT: u32 = 10;

pub const PERLIN_FREQUENCY: f64 = 0.01f64;

pub struct TerrainPerlinBuilder {}

impl TerrainPerlinBuilder {
    pub fn build_chunk(
        noise_function: noise::Perlin,
        chunk_coord: ChunkCoord,
        time_sender: Option<mpsc::Sender<f64>>,
    ) -> Chunk {
        let before = Instant::now();
        let mut chunk_data = [VoxelType::Air; CELL_COUNT as usize];
        for x_chunk in 0..CHUNK_SIZE {
            for z_chunk in 0..CHUNK_SIZE {
                let x_world = x_chunk as i32 + (chunk_coord[0] * CHUNK_SIZE as i32);
                let z_world = z_chunk as i32 + (chunk_coord[2] * CHUNK_SIZE as i32);

                let height = TerrainPerlinBuilder::get_height(noise_function, x_world, z_world);

                for y_chunk in 0..CHUNK_SIZE {
                    let y_world = y_chunk as i32 + (chunk_coord[1] * CHUNK_SIZE as i32);
                    if y_world < 0 {
                        continue;
                    }
                    if y_world > height as i32 {
                        continue;
                    }

                    let idx = Chunk::idx(x_chunk, y_chunk, z_chunk) as usize;
                    if y_world <= STONE_HEIGHT as i32 {
                        chunk_data[idx] = VoxelType::Stone
                    } else if y_world <= height as i32 {
                        chunk_data[idx] = VoxelType::Dirt;
                    }
                }
            }
        }

        let after = Instant::now();
        if let Some(sender) = time_sender {
            if let Err(e) = sender.send((after - before).as_secs_f64()) {
                eprint!("Could not send generation time: {}", e);
            }
        }

        Chunk::new(Box::new(chunk_data), chunk_coord)
    }

    pub fn get_height(noise_function: noise::Perlin, x: i32, z: i32) -> u32 {
        let noise_value =
            noise_function.get([x as f64 * PERLIN_FREQUENCY, z as f64 * PERLIN_FREQUENCY]);
        let noise_value = (noise_value + 1f64) * 0.5f64;

        let height = (noise_value * CHUNK_SIZE as f64).round() as u32;
        height
    }
}
