use noise::NoiseFn;

use crate::{
    voxel::VoxelType,
    world::chunk::{CELL_COUNT, CHUNK_SIZE, Chunk, ChunkCoord},
};

pub struct TerrainPerlinBuilder {}

impl TerrainPerlinBuilder {
    pub fn build_chunk(noise_function: noise::Perlin, chunk_coord: ChunkCoord) -> Chunk {
        let mut chunk_data = [VoxelType::AIR; CELL_COUNT as usize];
        for x_chunk in 0..CHUNK_SIZE {
            for z_chunk in 0..CHUNK_SIZE {
                let x_world = x_chunk as i32  + (chunk_coord[0] * CHUNK_SIZE as i32);
                let z_world = z_chunk as i32 + (chunk_coord[2] * CHUNK_SIZE as i32);

                let noise_value = noise_function.get([x_world as f64 * 0.05f64, z_world as f64 * 0.05f64]);
                let noise_value = (noise_value + 1f64) * 0.5f64;
                println!("noise value: {}", noise_value);

                let height = (noise_value * CHUNK_SIZE as f64).round() as u32;
                println!("heightmap height: {}", height);
                for y_chunk in 0..CHUNK_SIZE {
                    let y_world = y_chunk as i32 + (chunk_coord[1] * CHUNK_SIZE as i32);
                    if y_world < 0 {
                        continue;
                    }
                    if y_world <= height as i32 {
                        let idx = Chunk::idx(x_chunk, y_chunk, z_chunk) as usize;
                        chunk_data[idx] = VoxelType::DIRT;
                    }
                }
            }
        }

        Chunk::new(Box::new(chunk_data), chunk_coord)
    }
}
