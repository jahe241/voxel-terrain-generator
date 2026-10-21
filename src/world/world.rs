use std::cmp::{Reverse, max};
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::sync::{Arc, mpsc};

pub const GENERATION_SEED: i32 = 420;

pub const CHUNK_VIEW_DISTANCE: i32 = 32;
pub const CHUNK_Y_MAX: i32 = 10;
pub const CHUNK_Y_MIN: i32 = -2;

pub const MAX_GEN_IN_FLIGHT: u32 = CHUNK_VIEW_DISTANCE as u32 * 4;

use egui::emath::OrderedFloat;

use crate::ui::DevUI;
use crate::utils::{vec_distance_2d_non_euclidean, vec_distance_3d_euclidean};
use crate::voxel::Corner;
use crate::world::chunk::ChunkRef;
use crate::world::mesher::MeshRef;
use crate::world::terrain_builders::TerrainBuilderV2;
use crate::{
    camera::Camera,
    ui::UICommand,
    voxel::WorldPosition,
    world::{
        chunk::{CHUNK_SIZE, Chunk, ChunkBorders, ChunkCoord},
        terrain_builders::TerrainPerlinBuilder,
    },
};

#[derive(Clone, Debug)]
pub enum ChunkState {
    Requested,
    Generating,
    Generated(ChunkRef),
    Meshing(ChunkRef),
    Meshed(ChunkRef, MeshRef),
}

pub type ChunkMap = HashMap<ChunkCoord, ChunkState>;
type MeshChannles = (
    mpsc::Sender<(ChunkCoord, Chunk)>,
    mpsc::Receiver<(ChunkCoord, Chunk)>,
);

#[derive(Eq, PartialOrd, Ord, PartialEq, Debug, Clone, Copy)]
pub struct ChunkDistance(OrderedFloat<f32>, ChunkCoord);

impl ChunkDistance {
    pub fn new(distance: f32, coord: ChunkCoord) -> Self {
        Self(OrderedFloat(distance), coord)
    }
}

/**
 * Helper structs that keeps track which chunks need to be generated.
 */
#[derive(Debug, Default)]
struct GenerationBookkeeper {
    generation_pending: BinaryHeap<Reverse<ChunkDistance>>,
    chunk_set: HashSet<ChunkCoord>,
    gen_in_flight: u32,
}

impl GenerationBookkeeper {
    /**
     * Pop as much elements, as the MAX_GEN_IN_FLIGHT budget allows.
     */
    pub fn pop(&mut self, chunk_map: &ChunkMap) -> Vec<ChunkDistance> {
        let mut out = Vec::with_capacity(MAX_GEN_IN_FLIGHT as usize);
        let amount_to_pop = max(MAX_GEN_IN_FLIGHT - self.gen_in_flight, 0);
        let mut popped = 0;
        while popped < amount_to_pop {
            if self.generation_pending.is_empty() {
                break;
            }
            if let Some(s) = self.generation_pending.pop() {
                match chunk_map.get(&s.0.1) {
                    Some(ChunkState::Requested) => {
                        out.push(s.0);
                        self.chunk_set.remove(&s.0.1);
                        popped += 1;
                    }
                    // When here the chunk is no longer needed -> remove it from the Set
                    _ => {
                        self.chunk_set.remove(&s.0.1);
                    }
                }
            }
        }
        out
    }

    pub fn push(&mut self, items: Vec<ChunkDistance>) {
        for i in items.into_iter() {
            if self.chunk_set.contains(&i.1) {
                continue;
            }
            self.generation_pending.push(Reverse(i));
            self.chunk_set.insert(i.1);
        }
    }

    pub fn rebuild(&mut self, camera: &Camera) {
        let temp = std::mem::take(&mut self.generation_pending).into_vec();
        let camera_position = World::get_chunk_coord_from_world_coord(cgmath::Vector3 {
            x: camera.position.x,
            y: camera.position.y,
            z: camera.position.z,
        });
        for i in temp.into_iter() {
            let distance = vec_distance_2d_non_euclidean(camera_position, i.0.1);
            self.generation_pending
                .push(Reverse(ChunkDistance(OrderedFloat(distance as f32), i.0.1)));
        }
    }
}

pub struct World {
    pub chunks: ChunkMap,
    pub sun_position: WorldPosition,
    pub noise_fn: noise::Perlin,
    pub fast_noise_fn: Arc<fastnoise_lite::FastNoiseLite>,

    generation_book_keeper: GenerationBookkeeper,

    generating_channel: MeshChannles,

    generation_count: u64,
    generation_time_avg: f64,
    generation_time_channel: (mpsc::Sender<f64>, mpsc::Receiver<f64>),

    last_camera_chunk: Option<ChunkCoord>,

    ui_sender: mpsc::Sender<UICommand>,

    terrain_builder: TerrainBuilderV2,
}

impl World {
    pub fn new(ui_sender: mpsc::Sender<UICommand>) -> Self {
        let chunks = ChunkMap::new();
        let perlin_function = noise::Perlin::new(GENERATION_SEED as u32);
        let fast_noise = TerrainPerlinBuilder::build_fast_noise();

        Self {
            chunks,
            sun_position: (0f32, 0f32, 0f32).into(),
            noise_fn: perlin_function,
            fast_noise_fn: Arc::new(fast_noise),
            generation_book_keeper: GenerationBookkeeper::default(),
            generating_channel: mpsc::channel(),
            generation_count: 0,
            generation_time_avg: 0f64,
            generation_time_channel: mpsc::channel(),
            last_camera_chunk: None,
            ui_sender,
            terrain_builder: TerrainBuilderV2::new(GENERATION_SEED),
        }
    }

    pub fn get_chunk_data(&self, chunk_coord: &ChunkCoord) -> Option<&Chunk> {
        let chunk_state = self.chunks.get(chunk_coord);
        match chunk_state {
            Some(
                ChunkState::Generated(chunk)
                | ChunkState::Meshing(chunk)
                | ChunkState::Meshed(chunk, _),
            ) => Some(chunk),
            _ => None,
        }
    }

    pub fn get_chunk_borders(&self, chunk_coord: &ChunkCoord) -> ChunkBorders {
        let up = {
            self.get_chunk_data(&[chunk_coord[0], chunk_coord[1] + 1, chunk_coord[2]])
                .expect("Chunk above (+y) was not present")
                .border_occupancy_masks
                .down
        };
        let down = {
            self.get_chunk_data(&[chunk_coord[0], chunk_coord[1] - 1, chunk_coord[2]])
                .expect("Chunk below (-y) was not present")
                .border_occupancy_masks
                .up
        };

        let left = {
            self.get_chunk_data(&[chunk_coord[0] - 1, chunk_coord[1], chunk_coord[2]])
                .expect("Chunk left (-x) was not present")
                .border_occupancy_masks
                .right
        };

        let right = {
            self.get_chunk_data(&[chunk_coord[0] + 1, chunk_coord[1], chunk_coord[2]])
                .expect("Chunk right (+x) was not present")
                .border_occupancy_masks
                .left
        };

        let front = {
            self.get_chunk_data(&[chunk_coord[0], chunk_coord[1], chunk_coord[2] + 1])
                .expect("Chunk in front (+z) was not present")
                .border_occupancy_masks
                .back
        };

        let back = {
            self.get_chunk_data(&[chunk_coord[0], chunk_coord[1], chunk_coord[2] - 1])
                .expect("Chunk behind (-z) was not present")
                .border_occupancy_masks
                .front
        };

        let left_back = {
            self.get_chunk_data(&[chunk_coord[0] - 1, chunk_coord[1], chunk_coord[2] - 1])
                .expect("Chunk left back (-x,-z)")
                .border_occupancy_masks
                .right_front
        };

        let left_front = {
            self.get_chunk_data(&[chunk_coord[0] - 1, chunk_coord[1], chunk_coord[2] + 1])
                .expect("Chunk left front (-x,+z)")
                .border_occupancy_masks
                .right_back
        };

        let right_back = {
            self.get_chunk_data(&[chunk_coord[0] + 1, chunk_coord[1], chunk_coord[2] - 1])
                .expect("Chunk right back (+x,-z)")
                .border_occupancy_masks
                .left_front
        };

        let right_front = {
            self.get_chunk_data(&[chunk_coord[0] + 1, chunk_coord[1], chunk_coord[2] + 1])
                .expect("Chunk right front (+x,+z)")
                .border_occupancy_masks
                .left_back
        };

        let left_down = {
            self.get_chunk_data(&[chunk_coord[0] - 1, chunk_coord[1] - 1, chunk_coord[2]])
                .expect("Chunk left down (-x,-y)")
                .border_occupancy_masks
                .right_up
        };

        let left_up = {
            self.get_chunk_data(&[chunk_coord[0] - 1, chunk_coord[1] + 1, chunk_coord[2]])
                .expect("Chunk left up (-x,+y)")
                .border_occupancy_masks
                .right_down
        };

        let right_down = {
            self.get_chunk_data(&[chunk_coord[0] + 1, chunk_coord[1] - 1, chunk_coord[2]])
                .expect("Chunk right down (+x,-y)")
                .border_occupancy_masks
                .left_up
        };

        let right_up = {
            self.get_chunk_data(&[chunk_coord[0] + 1, chunk_coord[1] + 1, chunk_coord[2]])
                .expect("Chunk right up (+x,+y)")
                .border_occupancy_masks
                .left_down
        };

        let down_back = {
            self.get_chunk_data(&[chunk_coord[0], chunk_coord[1] - 1, chunk_coord[2] - 1])
                .expect("Chunk down back (-y,-z)")
                .border_occupancy_masks
                .up_front
        };

        let down_front = {
            self.get_chunk_data(&[chunk_coord[0], chunk_coord[1] - 1, chunk_coord[2] + 1])
                .expect("Chunk down front (-y,+z)")
                .border_occupancy_masks
                .up_back
        };

        let up_back = {
            self.get_chunk_data(&[chunk_coord[0], chunk_coord[1] + 1, chunk_coord[2] - 1])
                .expect("Chunk up back (+y,-z)")
                .border_occupancy_masks
                .down_front
        };

        let up_front = {
            self.get_chunk_data(&[chunk_coord[0], chunk_coord[1] + 1, chunk_coord[2] + 1])
                .expect("Chunk up front (+y,+z)")
                .border_occupancy_masks
                .down_back
        };

        let mut corners: u8 = 0;

        // Left Down Back
        if self
            .get_chunk_data(&[chunk_coord[0] - 1, chunk_coord[1] - 1, chunk_coord[2] - 1])
            .expect("Chunk left down back (-x,-y,-z)")
            .get_corner(Corner::RightUpFront)
        {
            corners |= 1 << 0;
        }

        // Left Down Front
        if self
            .get_chunk_data(&[chunk_coord[0] - 1, chunk_coord[1] - 1, chunk_coord[2] + 1])
            .expect("Chunk left down front (-x,-y,+z)")
            .get_corner(Corner::RightUpBack)
        {
            corners |= 1 << 1;
        }

        // Left Up Back
        if self
            .get_chunk_data(&[chunk_coord[0] - 1, chunk_coord[1] + 1, chunk_coord[2] - 1])
            .expect("Chunk left up back (-x,+y,-z)")
            .get_corner(Corner::RightDownFront)
        {
            corners |= 1 << 2;
        }

        // Left Up Front
        if self
            .get_chunk_data(&[chunk_coord[0] - 1, chunk_coord[1] + 1, chunk_coord[2] + 1])
            .expect("Chunk left up front (-x,+y,+z)")
            .get_corner(Corner::RightDownBack)
        {
            corners |= 1 << 3;
        }

        // Right Down Back
        if self
            .get_chunk_data(&[chunk_coord[0] + 1, chunk_coord[1] - 1, chunk_coord[2] - 1])
            .expect("Chunk right down back (+x,-y,-z)")
            .get_corner(Corner::LeftUpFront)
        {
            corners |= 1 << 4;
        }

        // Right Down Front
        if self
            .get_chunk_data(&[chunk_coord[0] + 1, chunk_coord[1] - 1, chunk_coord[2] + 1])
            .expect("Chunk right down front (+x,-y,+z)")
            .get_corner(Corner::LeftUpBack)
        {
            corners |= 1 << 5;
        }

        // Right Up Back
        if self
            .get_chunk_data(&[chunk_coord[0] + 1, chunk_coord[1] + 1, chunk_coord[2] - 1])
            .expect("Chunk right up back (+x,+y,-z)")
            .get_corner(Corner::LeftDownFront)
        {
            corners |= 1 << 6;
        }

        // Right Up Front
        if self
            .get_chunk_data(&[chunk_coord[0] + 1, chunk_coord[1] + 1, chunk_coord[2] + 1])
            .expect("Chunk right up front (+x,+y,+z)")
            .get_corner(Corner::LeftDownBack)
        {
            corners |= 1 << 7;
        }

        ChunkBorders {
            up,
            down,
            left,
            right,
            front,
            back,
            left_back,
            left_front,
            right_back,
            right_front,
            left_down,
            left_up,
            right_down,
            right_up,
            down_back,
            down_front,
            up_back,
            up_front,
            corners,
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
                    if let None | Some(ChunkState::Requested) | Some(ChunkState::Generating) =
                        other_chunk
                    {
                        return false;
                    }
                }
            }
        }
        true
    }

    pub fn get_to_be_meshed_chunks(&self) -> Vec<(ChunkCoord, ChunkRef)> {
        let mut ret: Vec<(ChunkCoord, ChunkRef)> = Vec::new();
        for (coord, state) in self.chunks.iter() {
            if let ChunkState::Generated(chunk) = state
                && !chunk.is_empty()
                && self.are_adjecent_chunk_generated(coord)
            {
                ret.push((*coord, chunk.clone()));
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

    pub fn get_requested_chunks(&mut self, camera: &Camera) -> Vec<ChunkDistance> {
        let camera_chunk_coord = World::get_chunk_coord_from_world_coord(
            (camera.position.x, camera.position.y, camera.position.z).into(),
        );
        if let Some(s) = self.last_camera_chunk
            && camera_chunk_coord[0] == s[0]
            && camera_chunk_coord[2] == s[2]
        {
            return Vec::new();
        } else {
            self.last_camera_chunk = Some(camera_chunk_coord);
            self.generation_book_keeper.rebuild(camera);
        }
        let max_cap =
            ((CHUNK_VIEW_DISTANCE + 1) * 2).pow(2) + (2 * (CHUNK_Y_MAX - CHUNK_Y_MIN + 1));
        let mut out = Vec::with_capacity(max_cap as usize);
        for x in -CHUNK_VIEW_DISTANCE..CHUNK_VIEW_DISTANCE + 1 {
            for z in -CHUNK_VIEW_DISTANCE..CHUNK_VIEW_DISTANCE + 1 {
                for y in CHUNK_Y_MIN..=CHUNK_Y_MAX {
                    let chunk_coord = [camera_chunk_coord[0] + x, y, camera_chunk_coord[2] + z];
                    self.chunks.entry(chunk_coord).or_insert_with(|| {
                        let camera_distance =
                            vec_distance_3d_euclidean(camera_chunk_coord, chunk_coord);
                        out.push(ChunkDistance::new(camera_distance, chunk_coord));
                        ChunkState::Requested
                    });
                }
            }
        }
        out
    }

    pub fn generate_requested_chunks(&mut self, thread_pool: &threadpool::ThreadPool) {
        let requested = self.generation_book_keeper.pop(&self.chunks);
        for coord in requested.into_iter() {
            let coord_clone = coord.1;
            let sender_clone = self.generating_channel.0.clone();
            let time_sender = self.generation_time_channel.0.clone();
            let fast_noise_clone = self.fast_noise_fn.clone();
            let terrain_builder_clone = self.terrain_builder.clone();
            thread_pool.execute(move || {
                let chunk = terrain_builder_clone.build_chunk_faster(
                    //&fast_noise_clone,
                    coord_clone,
                    Some(time_sender),
                );
                if let Err(e) = sender_clone.send((coord_clone, chunk)) {
                    eprint!("Could not send generation data: {}", e);
                }
            });
            self.generation_book_keeper.gen_in_flight += 1;
            self.chunks.insert(coord.1, ChunkState::Generating);
        }

        for (coord, chunk) in self.generating_channel.1.try_iter() {
            self.chunks
                .insert(coord, ChunkState::Generated(Arc::new(chunk)));
            self.generation_book_keeper.gen_in_flight -= 1;
        }
    }

    pub fn unload_chunks(&mut self, camera: &Camera) -> Vec<ChunkCoord> {
        let camera_chunk_coord = World::get_chunk_coord_from_world_coord(
            (camera.position.x, camera.position.y, camera.position.z).into(),
        );
        let mut coords_to_remove: Vec<ChunkCoord> = Vec::new();
        for coord in self.chunks.keys() {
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
        let requested = self.get_requested_chunks(camera);
        self.generation_book_keeper.push(requested);
        self.generate_requested_chunks(thread_pool);

        let mut generation_time_batch: f64 = 0f64;
        let mut generation_time_batch_count: u64 = 0;
        for generation_time in self.generation_time_channel.1.try_iter() {
            generation_time_batch += generation_time;
            generation_time_batch_count += 1;
        }
        if generation_time_batch_count > 0 {
            let generation_time_batch_avg =
                generation_time_batch / generation_time_batch_count as f64;
            if self.generation_time_avg == 0.0 {
                self.generation_time_avg = generation_time_batch_avg;
            } else {
                const ALPHA: f64 = 0.01;
                self.generation_time_avg +=
                    ALPHA * (generation_time_batch_avg - self.generation_time_avg);
            }

            self.generation_count += generation_time_batch_count;
        }

        let noise_values = self.terrain_builder.get_noise_values(
            camera.position.x.round() as i32,
            camera.position.z.round() as i32,
        );

        DevUI::send_commands(
            &self.ui_sender,
            vec![
                UICommand::Message(
                    "Avg Chunk Generation Time".to_string(),
                    format!("{:.2}us", self.generation_time_avg * 1000f64 * 1000f64),
                ),
                UICommand::Message(
                    "Chunk Generations".to_string(),
                    format!("{}", self.generation_count),
                ),
                UICommand::Message("Noise Values: ".to_string(), format!("{}", noise_values)),
            ],
        );
    }
}
