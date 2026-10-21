use std::{
    cmp::{max, min},
    fmt::Display,
    sync::{Arc, mpsc},
    time::Instant,
};

use noise::NoiseFn;

use crate::{
    utils::interpolation::bilinear_interpolation,
    voxel::VoxelType,
    world::{
        chunk::{CHUNK_SIZE, CHUNK_SIZE_USIZE, CHUNK_VOXEL_COUNT, Chunk, ChunkCoord},
        world::{CHUNK_Y_MAX, GENERATION_SEED},
    },
};

pub const STONE_HEIGHT: u32 = 50;

pub const CONTINENTAL_SEED: i32 = GENERATION_SEED * 2;
pub const ERROSION_SEED: i32 = GENERATION_SEED / 2;
pub const CONTINENTAL_FREQUENCY: f32 = 0.001;
pub const ERROSION_FREQUENCY: f32 = 0.001;
pub const DETAIL_FREQUENCY: f32 = 0.05;
pub const HILL_AMP: u32 = 15;
pub const MOUNTAIN_AMP: u32 = (CHUNK_Y_MAX as f32 / 2.) as u32 * CHUNK_SIZE;

pub const PERLIN_FREQUENCY: f64 = 0.0125f64;
pub const DOMAIN_WARP_AMP: f32 = 30.0;

pub const INTERPOLATION_SQUARE_SIZE: usize = 4;
const PERLIN_MAP_SIZE: usize = CHUNK_SIZE_USIZE / INTERPOLATION_SQUARE_SIZE + 1;

type HeightMap = [u32; CHUNK_SIZE_USIZE * CHUNK_SIZE_USIZE];

#[derive(Clone)]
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
        if let Some(sender) = time_sender
            && let Err(e) = sender.send((after - before).as_secs_f64())
        {
            eprint!("Could not send generation time: {}", e);
        }

        Chunk::new(Box::new(chunk_data), chunk_coord, false)
    }

    pub fn get_height(noise_function: noise::Perlin, x: i32, z: i32) -> u32 {
        let noise_value =
            noise_function.get([x as f64 * PERLIN_FREQUENCY, z as f64 * PERLIN_FREQUENCY]);
        let noise_value = (noise_value + 1f64) * 0.5f64;

        (noise_value * CHUNK_SIZE as f64).round() as u32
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
                    noise_function,
                    domain_x as i32,
                    domain_y as i32,
                );
                let chunk_height = min(
                    max(0, height as i32 - chunk.coord[1] * CHUNK_SIZE as i32) as u32,
                    CHUNK_SIZE,
                );

                if chunk_height == 0 {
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
        if let Some(sender) = time_sender
            && let Err(e) = sender.send((after - before).as_secs_f64())
        {
            eprint!("Could not send generation time: {}", e);
        }

        chunk.rebuild_borders();
        chunk
    }

    pub fn build_chunk_faster(
        noise_function: &fastnoise_lite::FastNoiseLite,
        chunk_coord: ChunkCoord,
        time_sender: Option<mpsc::Sender<f64>>,
    ) -> Chunk {
        let before = Instant::now();
        let mut chunk = Chunk::new_empty(chunk_coord);
        let heightmap = Self::build_heightmap_fast(noise_function, chunk_coord);
        for (idx, height) in heightmap.into_iter().enumerate() {
            let x_chunk = idx % CHUNK_SIZE_USIZE;
            let z_chunk = idx / CHUNK_SIZE_USIZE;
            let chunk_height = min(
                max(0, height as i32 - chunk.coord[1] * CHUNK_SIZE as i32) as u32,
                CHUNK_SIZE,
            );
            if chunk_height == 0 {
                continue;
            }
            let chunk_stone_height = min(
                max(
                    0,
                    min(STONE_HEIGHT, height) as i32 - (chunk.coord[1] * CHUNK_SIZE as i32),
                ) as u32,
                CHUNK_SIZE,
            );
            chunk.set_y_slice(
                x_chunk as u32,
                z_chunk as u32,
                0..chunk_stone_height,
                VoxelType::Stone,
            );
            chunk.set_y_slice(
                x_chunk as u32,
                z_chunk as u32,
                chunk_stone_height..chunk_height,
                VoxelType::Dirt,
            );
            chunk.is_empty = false;
        }
        let after = Instant::now();
        if let Some(sender) = time_sender
            && let Err(e) = sender.send((after - before).as_secs_f64())
        {
            eprint!("Could not send generation time: {}", e);
        }
        chunk.rebuild_borders();
        chunk
    }

    pub fn get_height_fast(noise_function: &fastnoise_lite::FastNoiseLite, x: i32, z: i32) -> u32 {
        let noise_value = noise_function.get_noise_2d(x as f32, z as f32);
        let noise_value = (noise_value + 1f32) * 0.5f32;

        (noise_value * CHUNK_SIZE as f32 * 3.).round() as u32
    }

    pub fn build_fast_noise() -> fastnoise_lite::FastNoiseLite {
        let mut noise = fastnoise_lite::FastNoiseLite::with_seed(GENERATION_SEED);
        noise.set_noise_type(Some(fastnoise_lite::NoiseType::Perlin));
        noise.set_frequency(Some(PERLIN_FREQUENCY as f32));
        noise.set_domain_warp_type(Some(fastnoise_lite::DomainWarpType::OpenSimplex2));
        noise.set_domain_warp_amp(Some(DOMAIN_WARP_AMP));
        noise
    }

    #[allow(clippy::needless_range_loop)]
    pub fn build_noise_map(
        noise_function: &fastnoise_lite::FastNoiseLite,
        chunk_coord: ChunkCoord,
    ) -> [[u32; PERLIN_MAP_SIZE]; PERLIN_MAP_SIZE] {
        let mut out = [[0u32; PERLIN_MAP_SIZE]; PERLIN_MAP_SIZE];
        for x in 0..PERLIN_MAP_SIZE {
            let x_chunk = x * INTERPOLATION_SQUARE_SIZE;
            let x_world = x_chunk as i32 + chunk_coord[0] * CHUNK_SIZE as i32;
            for z in 0..PERLIN_MAP_SIZE {
                let z_chunk = z * INTERPOLATION_SQUARE_SIZE;
                let z_world = z_chunk as i32 + chunk_coord[2] * CHUNK_SIZE as i32;
                let (domain_x, domain_z) =
                    noise_function.domain_warp_2d(x_world as f32, z_world as f32);
                out[x][z] = Self::get_height_fast(noise_function, domain_x as i32, domain_z as i32);
            }
        }
        out
    }

    #[allow(clippy::needless_range_loop)]
    pub fn build_heightmap_fast(
        noise_function: &fastnoise_lite::FastNoiseLite,
        chunk_coord: ChunkCoord,
    ) -> HeightMap {
        let mut out: HeightMap = [0u32; CHUNK_SIZE_USIZE * CHUNK_SIZE_USIZE];
        let perlin_map = Self::build_noise_map(noise_function, chunk_coord);
        for x in 0..PERLIN_MAP_SIZE - 1 {
            for z in 0..PERLIN_MAP_SIZE - 1 {
                let q11 = perlin_map[x][z] as f32;
                let q21 = perlin_map[x + 1][z] as f32;
                let q12 = perlin_map[x][z + 1] as f32;
                let q22 = perlin_map[x + 1][z + 1] as f32;
                let interpolated_square = bilinear_interpolation(q11, q12, q21, q22);

                let x_begin = x * INTERPOLATION_SQUARE_SIZE;
                let z_begin = z * INTERPOLATION_SQUARE_SIZE;
                for ix in 0..INTERPOLATION_SQUARE_SIZE {
                    for iz in 0..INTERPOLATION_SQUARE_SIZE {
                        let out_idx_x = x_begin + ix;
                        let out_idx_z = (z_begin + iz) * CHUNK_SIZE_USIZE;
                        let out_idx = out_idx_x + out_idx_z;
                        out[out_idx] =
                            interpolated_square[ix + INTERPOLATION_SQUARE_SIZE * iz] as u32;
                    }
                }
            }
        }
        out
    }
}

pub struct NoiseValues {
    pub continental: f32,
    pub errosion: f32,
    pub temperature: f32,
    pub humidity: f32,
}

impl Display for NoiseValues {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "C: {:.2}; E: {:.2}; H: {:.2}; T: {:.2}",
            self.continental, self.errosion, self.humidity, self.temperature
        )
    }
}

#[derive(Clone)]
pub struct TerrainBuilderV2 {
    pub continental_noise: Arc<fastnoise_lite::FastNoiseLite>,
    pub errosion_noise: Arc<fastnoise_lite::FastNoiseLite>,
    pub temperature_noise: Arc<fastnoise_lite::FastNoiseLite>,
    pub humidity_noise: Arc<fastnoise_lite::FastNoiseLite>,
    pub detail_noise: Arc<fastnoise_lite::FastNoiseLite>,
}

impl TerrainBuilderV2 {
    pub fn new(seed: i32) -> Self {
        let mut continental_noise = fastnoise_lite::FastNoiseLite::new();
        continental_noise.set_noise_type(Some(fastnoise_lite::NoiseType::Perlin));
        continental_noise.set_seed(Some(CONTINENTAL_SEED));
        continental_noise.set_frequency(Some(CONTINENTAL_FREQUENCY));
        continental_noise.set_domain_warp_amp(Some(DOMAIN_WARP_AMP));
        let continental_noise = Arc::new(continental_noise);

        let mut errosion_noise = fastnoise_lite::FastNoiseLite::new();
        errosion_noise.set_noise_type(Some(fastnoise_lite::NoiseType::Perlin));
        errosion_noise.set_seed(Some(ERROSION_SEED));
        errosion_noise.set_frequency(Some(ERROSION_FREQUENCY));
        let errosion_noise = Arc::new(errosion_noise);

        let mut temperature_noise = fastnoise_lite::FastNoiseLite::new();
        temperature_noise.set_noise_type(Some(fastnoise_lite::NoiseType::Perlin));
        temperature_noise.set_seed(Some(seed));
        temperature_noise.set_frequency(Some(CONTINENTAL_FREQUENCY * 2.0));
        let temperature_noise = Arc::new(temperature_noise);

        let mut humidity_noise = fastnoise_lite::FastNoiseLite::new();
        humidity_noise.set_noise_type(Some(fastnoise_lite::NoiseType::Perlin));
        humidity_noise.set_seed(Some(seed));
        humidity_noise.set_frequency(Some(CONTINENTAL_FREQUENCY * 2.0));
        let humidity_noise = Arc::new(humidity_noise);

        let mut detail_noise = fastnoise_lite::FastNoiseLite::new();
        detail_noise.set_noise_type(Some(fastnoise_lite::NoiseType::Perlin));
        detail_noise.set_seed(Some(seed * 5));
        detail_noise.set_frequency(Some(DETAIL_FREQUENCY));
        let detail_noise = Arc::new(detail_noise);

        Self {
            continental_noise,
            errosion_noise,
            temperature_noise,
            humidity_noise,
            detail_noise,
        }
    }

    pub fn get_noise_values(&self, x: i32, z: i32) -> NoiseValues {
        NoiseValues {
            continental: (self.continental_noise.get_noise_2d(x as f32, z as f32) + 1.) / 2.,
            errosion: (self.errosion_noise.get_noise_2d(x as f32, z as f32) + 1.) / 2.,
            temperature: (self.temperature_noise.get_noise_2d(x as f32, z as f32) + 1.) / 2.,
            humidity: (self.humidity_noise.get_noise_2d(x as f32, z as f32) + 1.) / 2.,
        }
    }

    pub fn get_noise_value(noise_fn: &fastnoise_lite::FastNoiseLite, x: f32, z: f32) -> f32 {
        (noise_fn.get_noise_2d(x, z) + 1.) / 2.
    }

    fn smoothstep(x: f32) -> f32 {
        3. * x.powf(2.) - 2. * x.powf(3.)
    }

    pub fn calc_height(&self, x: i32, z: i32) -> u32 {
        let (x, z) = (x as f32, z as f32);

        let continental = (self.continental_noise.get_noise_2d(x, z) + 1.) / 2.;
        let errosion = (self.errosion_noise.get_noise_2d(x, z) + 1.) / 2.;

        let base = if continental < 0.35 {
            (continental / 0.35) * 42. // deep ocean floor -> shelf: 0 -> 42
        } else if continental < 0.48 {
            42.0 + ((continental - 0.35) / 0.13) * 20.0 // shelf -> coast:            42 -> 62
        } else if continental < 0.60 {
            62.0 + ((continental - 0.48) / 0.12) * 16.0 // coast -> lowlands:         62 -> 78
        } else {
            78.0 + ((continental - 0.60) / 0.40) * 17.0 // lowlands -> inland:        78 -> 95
        };

        let mask_t = ((errosion - 0.3) / 0.3).clamp(0.0, 1.);
        let mountain_mask = 1. - Self::smoothstep(mask_t);

        let gate_t = ((continental - 0.42) / 0.13).clamp(0., 1.);
        let land_gate = Self::smoothstep(gate_t);

        let mountains = mountain_mask * land_gate * MOUNTAIN_AMP as f32;

        let detail = (self.detail_noise.get_noise_2d(x, z) + 1.) / 2.;
        let hills = (1. - errosion) * detail * HILL_AMP as f32;

        (base + hills + mountains)
            .round()
            .min(CHUNK_SIZE as f32 * CHUNK_Y_MAX as f32 - 1.)
            .max(50.) as u32
    }

    #[allow(clippy::needless_range_loop)]
    pub fn build_noise_map(
        &self,
        chunk_coord: ChunkCoord,
    ) -> [[u32; PERLIN_MAP_SIZE]; PERLIN_MAP_SIZE] {
        let mut out = [[0u32; PERLIN_MAP_SIZE]; PERLIN_MAP_SIZE];
        for x in 0..PERLIN_MAP_SIZE {
            let x_chunk = x * INTERPOLATION_SQUARE_SIZE;
            let x_world = x_chunk as i32 + chunk_coord[0] * CHUNK_SIZE as i32;
            for z in 0..PERLIN_MAP_SIZE {
                let z_chunk = z * INTERPOLATION_SQUARE_SIZE;
                let z_world = z_chunk as i32 + chunk_coord[2] * CHUNK_SIZE as i32;
                out[x][z] = self.calc_height(x_world, z_world);
            }
        }
        out
    }

    #[allow(clippy::needless_range_loop)]
    pub fn build_heightmap_fast(&self, chunk_coord: ChunkCoord) -> HeightMap {
        let mut out: HeightMap = [0u32; CHUNK_SIZE_USIZE * CHUNK_SIZE_USIZE];
        let perlin_map = self.build_noise_map(chunk_coord);
        for x in 0..PERLIN_MAP_SIZE - 1 {
            for z in 0..PERLIN_MAP_SIZE - 1 {
                let q11 = perlin_map[x][z] as f32;
                let q21 = perlin_map[x + 1][z] as f32;
                let q12 = perlin_map[x][z + 1] as f32;
                let q22 = perlin_map[x + 1][z + 1] as f32;
                let interpolated_square = bilinear_interpolation(q11, q12, q21, q22);

                let x_begin = x * INTERPOLATION_SQUARE_SIZE;
                let z_begin = z * INTERPOLATION_SQUARE_SIZE;
                for ix in 0..INTERPOLATION_SQUARE_SIZE {
                    for iz in 0..INTERPOLATION_SQUARE_SIZE {
                        let out_idx_x = x_begin + ix;
                        let out_idx_z = (z_begin + iz) * CHUNK_SIZE_USIZE;
                        let out_idx = out_idx_x + out_idx_z;
                        out[out_idx] =
                            interpolated_square[ix + INTERPOLATION_SQUARE_SIZE * iz] as u32;
                    }
                }
            }
        }
        out
    }

    pub fn build_chunk_faster(
        &self,
        chunk_coord: ChunkCoord,
        time_sender: Option<mpsc::Sender<f64>>,
    ) -> Chunk {
        let before = Instant::now();
        let mut chunk = Chunk::new_empty(chunk_coord);
        let heightmap = self.build_heightmap_fast(chunk_coord);
        for (idx, height) in heightmap.into_iter().enumerate() {
            let x_chunk = idx % CHUNK_SIZE_USIZE;
            let z_chunk = idx / CHUNK_SIZE_USIZE;
            let chunk_height = min(
                max(0, height as i32 - chunk.coord[1] * CHUNK_SIZE as i32) as u32,
                CHUNK_SIZE,
            );
            if chunk_height == 0 {
                continue;
            }
            let chunk_stone_height = min(
                max(
                    0,
                    min(STONE_HEIGHT, height) as i32 - (chunk.coord[1] * CHUNK_SIZE as i32),
                ) as u32,
                CHUNK_SIZE,
            );
            chunk.set_y_slice(
                x_chunk as u32,
                z_chunk as u32,
                0..chunk_stone_height,
                VoxelType::Stone,
            );
            chunk.set_y_slice(
                x_chunk as u32,
                z_chunk as u32,
                chunk_stone_height..chunk_height,
                VoxelType::Dirt,
            );
            chunk.is_empty = false;
        }
        let after = Instant::now();
        if let Some(sender) = time_sender
            && let Err(e) = sender.send((after - before).as_secs_f64())
        {
            eprint!("Could not send generation time: {}", e);
        }
        chunk.rebuild_borders();
        chunk
    }
}
