use std::{
    cmp::{max, min},
    sync::mpsc,
    time::Instant,
};

use noise::NoiseFn;

use crate::{
    voxel::VoxelType,
    world::chunk::{CHUNK_SIZE, CHUNK_VOXEL_COUNT, Chunk, ChunkCoord},
};

pub const STONE_HEIGHT: u32 = 10;

pub const PERLIN_FREQUENCY: f64 = 0.009f64;
pub const DOMAIN_WARP_AMP: f32 = 50.0;

pub struct TerrainPerlinBuilder {}

impl TerrainPerlinBuilder {
    pub fn build_chunk(
        noise_function: noise::Perlin,
        chunk_coord: ChunkCoord,
        time_sender: Option<mpsc::Sender<f64>>,
    ) -> Chunk {
        let before = Instant::now();
        let mut chunk_data = [VoxelType::Air; CHUNK_VOXEL_COUNT as usize];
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

        Chunk::new(Box::new(chunk_data), chunk_coord, false)
    }

    pub fn get_height(noise_function: noise::Perlin, x: i32, z: i32) -> u32 {
        let noise_value =
            noise_function.get([x as f64 * PERLIN_FREQUENCY, z as f64 * PERLIN_FREQUENCY]);
        let noise_value = (noise_value + 1f64) * 0.5f64;

        let height = (noise_value * CHUNK_SIZE as f64).round() as u32;
        height
    }

    pub fn build_chunk_fast(
        noise_function: &fastnoise_lite::FastNoiseLite,
        chunk_coord: ChunkCoord,
        time_sender: Option<mpsc::Sender<f64>>,
    ) -> Chunk {
        let before = Instant::now();
        let mut chunk = Chunk::new_empty(chunk_coord);
        for x_chunk in 0..CHUNK_SIZE {
            for z_chunk in 0..CHUNK_SIZE {
                let x_world = x_chunk as i32 + (chunk_coord[0] * CHUNK_SIZE as i32);
                let z_world = z_chunk as i32 + (chunk_coord[2] * CHUNK_SIZE as i32);

                let (domain_x, domain_y) =
                    noise_function.domain_warp_2d(x_world as f32, z_world as f32);
                let height = TerrainPerlinBuilder::get_height_fast(
                    &noise_function,
                    domain_x as i32,
                    domain_y as i32,
                );
                let chunk_height = min(
                    max(0, height as i32 - chunk.coord[1] * CHUNK_SIZE as i32) as u32,
                    CHUNK_SIZE,
                );

                if chunk_height <= 0 {
                    continue;
                }
                let chunk_stone_height = min(
                    max(
                        0,
                        min(STONE_HEIGHT, height) as i32 - (chunk.coord[1] * CHUNK_SIZE as i32),
                    ) as u32,
                    CHUNK_SIZE,
                );
                chunk.set_y_slice(x_chunk, z_chunk, 0..chunk_stone_height, VoxelType::Stone);
                chunk.set_y_slice(
                    x_chunk,
                    z_chunk,
                    min(chunk_stone_height, chunk_height)..chunk_height,
                    VoxelType::Dirt,
                );
                chunk.is_empty = false;
            }
        }

        let after = Instant::now();
        if let Some(sender) = time_sender {
            if let Err(e) = sender.send((after - before).as_secs_f64()) {
                eprint!("Could not send generation time: {}", e);
            }
        }

        chunk
    }

    pub fn get_height_fast(noise_function: &fastnoise_lite::FastNoiseLite, x: i32, z: i32) -> u32 {
        let noise_value = noise_function.get_noise_2d(x as f32, z as f32);
        let noise_value = (noise_value + 1f32) * 0.5f32;
        let noise_value = noise_value;
        let height = (noise_value * CHUNK_SIZE as f32 * 3.).round() as u32;
        height
    }

    pub fn build_fast_noise() -> fastnoise_lite::FastNoiseLite {
        let mut noise = fastnoise_lite::FastNoiseLite::with_seed(420);
        noise.set_noise_type(Some(fastnoise_lite::NoiseType::Perlin));
        noise.set_frequency(Some(PERLIN_FREQUENCY as f32));
        noise.set_domain_warp_type(Some(fastnoise_lite::DomainWarpType::OpenSimplex2));
        noise.set_domain_warp_amp(Some(DOMAIN_WARP_AMP));
        noise
    }
}
