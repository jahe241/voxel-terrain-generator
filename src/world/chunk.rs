use std::{ops::Range, sync::Arc};

use crate::voxel::{Corner, Edge, Facing, VoxelType};

pub const CHUNK_SIZE: u32 = 32;
pub const CHUNK_SIZE_USIZE: usize = CHUNK_SIZE as usize;
pub const CHUNK_VOXEL_COUNT: u32 = CHUNK_SIZE.pow(3);

pub const CHUNK_PADDING: u8 = 2;
pub const PADDED_CHUNK_VOXEL_COUNT: u64 = (CHUNK_SIZE as u64 + CHUNK_PADDING as u64).pow(3);
pub const PADDED_CHUNK_BITMAP_ARRAY_LEN: usize = 615; // (PADDED_CHUNK_VOXEL_COUNT / 64).round_up
pub const PADDED_CHUNK_SIZE: u64 = CHUNK_SIZE as u64 + CHUNK_PADDING as u64;

pub type ChunkCoord = [i32; 3];

#[derive(Debug, Clone, Default)]
pub struct ChunkBorders {
    pub up: [u32; CHUNK_SIZE as usize], // y=chunk_y+1, rows = x, bits = z
    pub down: [u32; CHUNK_SIZE as usize], // y=chunk_y-1, rows = x, bits = z

    pub left: [u32; CHUNK_SIZE as usize], // x=chunk_x-1, rows = z, bits = y
    pub right: [u32; CHUNK_SIZE as usize], // x=chunk_x+1, rows = z, bits = y

    pub front: [u32; CHUNK_SIZE as usize], // z=chunk-1, rows = y, bits = x
    pub back: [u32; CHUNK_SIZE as usize],  // z=chunk-1, rows = y, bits = x

    // bit index = position along the line's free axis.
    pub left_back: u32,  // line along Y at (x=-1, z=-1), bit = y
    pub left_front: u32, // line along Y at (x=-1, z=+S), bit = y
    pub right_back: u32, // ...
    pub right_front: u32,

    pub left_down: u32, // line along Z at (x=-1, y=-1), bit = z
    pub left_up: u32,
    pub right_down: u32,
    pub right_up: u32,

    pub down_back: u32, // line along X at (y=-1, z=-1), bit = x
    pub down_front: u32,
    pub up_back: u32,
    pub up_front: u32,

    // NEW: 8 corner voxels. Bit index = (x+ ? +4:0) | (y+ ? +2:0) | (z+ ? +1:0)
    // e.g. bit 0 = (-1,-1,-1), bit 7 = (CS+1,CS+1,CS+1) in chunk-local coords.
    pub corners: u8,
}

impl ChunkBorders {
    pub fn from_chunk(chunk: &Chunk) -> Self {
        let mut corners = 0u8;
        let mut count = 0u8;
        for x in [0, CHUNK_SIZE - 1] {
            for y in [0, CHUNK_SIZE - 1] {
                for z in [0, CHUNK_SIZE - 1] {
                    if chunk.get(x, y, z).is_solid() {
                        corners |= 1 << count;
                        count += 1;
                    }
                }
            }
        }
        Self {
            up: chunk.get_chunk_slice(Facing::Up),
            down: chunk.get_chunk_slice(Facing::Down),
            left: chunk.get_chunk_slice(Facing::Left),
            right: chunk.get_chunk_slice(Facing::Right),
            front: chunk.get_chunk_slice(Facing::Front),
            back: chunk.get_chunk_slice(Facing::Back),
            left_back: chunk.get_edge(Edge::LeftBack),
            left_front: chunk.get_edge(Edge::LeftFront),
            right_back: chunk.get_edge(Edge::RightBack),
            right_front: chunk.get_edge(Edge::RightFront),
            left_down: chunk.get_edge(Edge::LeftDown),
            left_up: chunk.get_edge(Edge::LeftUp),
            right_down: chunk.get_edge(Edge::RightDown),
            right_up: chunk.get_edge(Edge::RightUp),
            down_back: chunk.get_edge(Edge::DownBack),
            down_front: chunk.get_edge(Edge::DownFront),
            up_back: chunk.get_edge(Edge::UpBack),
            up_front: chunk.get_edge(Edge::UpFront),
            corners,
        }
    }
}

pub type ChunkRef = Arc<Chunk>;

#[derive(Clone, Debug)]
pub struct Chunk {
    pub voxel: Box<[VoxelType; CHUNK_VOXEL_COUNT as usize]>,
    pub coord: ChunkCoord,
    pub is_empty: bool,
    pub border_occupancy_masks: ChunkBorders,
}

impl Chunk {
    pub fn new(
        voxel: Box<[VoxelType; CHUNK_VOXEL_COUNT as usize]>,
        coord: ChunkCoord,
        is_empty: bool,
    ) -> Self {
        Self {
            voxel,
            coord,
            is_empty,
            border_occupancy_masks: ChunkBorders::default(),
        }
    }

    pub fn new_empty(coord: ChunkCoord) -> Self {
        Chunk::new(
            Box::new([VoxelType::Air; CHUNK_VOXEL_COUNT as usize]),
            coord,
            true,
        )
    }

    pub fn idx(x: u32, y: u32, z: u32) -> u32 {
        debug_assert!(x < CHUNK_SIZE && y < CHUNK_SIZE && z < CHUNK_SIZE);

        let chunk_y = y;
        let chunk_x = CHUNK_SIZE * x;
        let chunk_z = CHUNK_SIZE * CHUNK_SIZE * z;

        chunk_y + chunk_x + chunk_z
    }

    pub fn coord(idx: u32) -> (u32, u32, u32) {
        let z = idx / (CHUNK_SIZE * CHUNK_SIZE); // strip z (stride S²)
        let rem = idx % (CHUNK_SIZE * CHUNK_SIZE);
        let x = rem / CHUNK_SIZE; // remainder is x (stride S)
        let y = rem % CHUNK_SIZE; // strip y (stride 1)
        debug_assert!(x < CHUNK_SIZE && y < CHUNK_SIZE && z < CHUNK_SIZE);
        (x, y, z)
    }

    pub fn get(&self, x: u32, y: u32, z: u32) -> VoxelType {
        let idx = Chunk::idx(x, y, z);
        self.voxel[idx as usize]
    }

    pub fn set_y_slice(&mut self, x: u32, z: u32, y: Range<u32>, voxel_type: VoxelType) {
        if y.is_empty() {
            return;
        }
        let array_z = z * CHUNK_SIZE * CHUNK_SIZE;
        let array_x = x * CHUNK_SIZE;

        let y_range_start = array_z + array_x + y.start;
        let y_range_end = array_z + array_x + y.end;
        let slice = &mut self.voxel[y_range_start as usize..y_range_end as usize];
        slice.fill(voxel_type);
    }

    pub fn is_empty(&self) -> bool {
        self.is_empty
    }

    pub fn new_flat() -> Self {
        let mut voxel = Box::new([VoxelType::Air; CHUNK_VOXEL_COUNT as usize]);
        for x in 0..CHUNK_SIZE {
            for y in 0..CHUNK_SIZE {
                for z in 0..CHUNK_SIZE {
                    let idx = Chunk::idx(x, y, z);
                    let coord = Chunk::coord(idx);
                    if coord.1 < CHUNK_SIZE / 2 {
                        voxel[idx as usize] = VoxelType::Dirt;
                    }
                }
            }
        }
        let chunk = Self {
            voxel,
            coord: [0, 0, 0],
            is_empty: false,
            border_occupancy_masks: ChunkBorders::default(),
        };
        let border_occupancy_masks = ChunkBorders::from_chunk(&chunk);
        Self {
            voxel: chunk.voxel,
            coord: chunk.coord,
            is_empty: chunk.is_empty,
            border_occupancy_masks,
        }
    }

    pub fn rebuild_borders(&mut self) {
        self.border_occupancy_masks = ChunkBorders::from_chunk(self);
    }

    pub fn get_chunk_slice(&self, side: Facing) -> [u32; CHUNK_SIZE as usize] {
        let mut ret = [0; CHUNK_SIZE as usize];
        match side {
            Facing::Up | Facing::Down => {
                let y: u32;
                if let Facing::Up = side {
                    y = CHUNK_SIZE - 1;
                } else {
                    y = 0;
                }
                for x in 0..CHUNK_SIZE {
                    let mut row = 0u32;
                    for z in 0..CHUNK_SIZE {
                        let voxel_type = self.get(x, y, z);
                        if voxel_type.is_solid() {
                            row |= 1u32 << z;
                        }
                    }
                    ret[x as usize] = row;
                }
            }
            Facing::Left | Facing::Right => {
                let x: u32;
                if let Facing::Left = side {
                    x = 0;
                } else {
                    x = CHUNK_SIZE - 1;
                }
                for z in 0..CHUNK_SIZE {
                    let mut row: u32 = 0;
                    for y in 0..CHUNK_SIZE {
                        let voxel_type = self.get(x, y, z);
                        if voxel_type.is_solid() {
                            row |= 1u32 << y;
                        }
                    }
                    ret[z as usize] = row;
                }
            }
            Facing::Front | Facing::Back => {
                let z: u32;
                if let Facing::Front = side {
                    z = CHUNK_SIZE - 1;
                } else {
                    z = 0;
                }
                for y in 0..CHUNK_SIZE {
                    let mut row: u32 = 0;
                    for x in 0..CHUNK_SIZE {
                        let voxel_type = self.get(x, y, z);
                        if voxel_type.is_solid() {
                            row |= 1u32 << x;
                        }
                    }
                    ret[y as usize] = row;
                }
            }
        }
        ret
    }

    pub fn get_edge(&self, edge: Edge) -> u32 {
        match edge {
            Edge::LeftBack => {
                let x = 0;
                let z = 0;
                let mut ret: u32 = 0;
                for y in 0..CHUNK_SIZE {
                    if self.get(x, y, z).is_solid() {
                        ret |= 1 << y;
                    }
                }
                ret
            }
            Edge::LeftFront => {
                let x = 0;
                let z = CHUNK_SIZE - 1;
                let mut ret: u32 = 0;
                for y in 0..CHUNK_SIZE {
                    if self.get(x, y, z).is_solid() {
                        ret |= 1 << y;
                    }
                }
                ret
            }
            Edge::RightBack => {
                let x = CHUNK_SIZE - 1;
                let z = 0;
                let mut ret: u32 = 0;
                for y in 0..CHUNK_SIZE {
                    if self.get(x, y, z).is_solid() {
                        ret |= 1 << y;
                    }
                }
                ret
            }
            Edge::RightFront => {
                let x = CHUNK_SIZE - 1;
                let z = CHUNK_SIZE - 1;
                let mut ret: u32 = 0;
                for y in 0..CHUNK_SIZE {
                    if self.get(x, y, z).is_solid() {
                        ret |= 1 << y;
                    }
                }
                ret
            }
            Edge::LeftDown => {
                let x = 0;
                let y = 0;
                let mut ret: u32 = 0;
                for z in 0..CHUNK_SIZE {
                    if self.get(x, y, z).is_solid() {
                        ret |= 1 << z;
                    }
                }
                ret
            }
            Edge::LeftUp => {
                let x = 0;
                let y = CHUNK_SIZE - 1;
                let mut ret: u32 = 0;
                for z in 0..CHUNK_SIZE {
                    if self.get(x, y, z).is_solid() {
                        ret |= 1 << z;
                    }
                }
                ret
            }
            Edge::RightDown => {
                let x = CHUNK_SIZE - 1;
                let y = 0;
                let mut ret: u32 = 0;
                for z in 0..CHUNK_SIZE {
                    if self.get(x, y, z).is_solid() {
                        ret |= 1 << z;
                    }
                }
                ret
            }
            Edge::RightUp => {
                let x = CHUNK_SIZE - 1;
                let y = CHUNK_SIZE - 1;
                let mut ret: u32 = 0;
                for z in 0..CHUNK_SIZE {
                    if self.get(x, y, z).is_solid() {
                        ret |= 1 << z;
                    }
                }
                ret
            }
            Edge::DownBack => {
                let y = 0;
                let z = 0;
                let mut ret: u32 = 0;
                for x in 0..CHUNK_SIZE {
                    if self.get(x, y, z).is_solid() {
                        ret |= 1 << x;
                    }
                }
                ret
            }
            Edge::DownFront => {
                let y = 0;
                let z = CHUNK_SIZE - 1;
                let mut ret: u32 = 0;
                for x in 0..CHUNK_SIZE {
                    if self.get(x, y, z).is_solid() {
                        ret |= 1 << x;
                    }
                }
                ret
            }
            Edge::UpBack => {
                let y = CHUNK_SIZE - 1;
                let z = 0;
                let mut ret: u32 = 0;
                for x in 0..CHUNK_SIZE {
                    if self.get(x, y, z).is_solid() {
                        ret |= 1 << x;
                    }
                }
                ret
            }
            Edge::UpFront => {
                let y = CHUNK_SIZE - 1;
                let z = CHUNK_SIZE - 1;
                let mut ret: u32 = 0;
                for x in 0..CHUNK_SIZE {
                    if self.get(x, y, z).is_solid() {
                        ret |= 1 << x;
                    }
                }
                ret
            }
        }
    }

    pub fn get_corner(&self, corner: Corner) -> bool {
        match corner {
            Corner::RightDownFront => self.get(CHUNK_SIZE - 1, 0, CHUNK_SIZE - 1).is_solid(),
            Corner::RightDownBack => self.get(CHUNK_SIZE - 1, 0, 0).is_solid(),
            Corner::RightUpFront => self
                .get(CHUNK_SIZE - 1, CHUNK_SIZE - 1, CHUNK_SIZE - 1)
                .is_solid(),
            Corner::RightUpBack => self.get(CHUNK_SIZE - 1, CHUNK_SIZE - 1, 0).is_solid(),
            Corner::LeftDownFront => self.get(0, 0, CHUNK_SIZE - 1).is_solid(),
            Corner::LeftDownBack => self.get(0, 0, 0).is_solid(),
            Corner::LeftUpFront => self.get(0, CHUNK_SIZE - 1, CHUNK_SIZE - 1).is_solid(),
            Corner::LeftUpBack => self.get(0, CHUNK_SIZE - 1, 0).is_solid(),
        }
    }
}

pub struct PaddedChunk {
    pub voxels: Box<[u64; PADDED_CHUNK_BITMAP_ARRAY_LEN]>, // 1 bit per voxel, 1=solid, 0=air
}

impl Default for PaddedChunk {
    fn default() -> Self {
        Self::new()
    }
}

impl PaddedChunk {
    pub fn new() -> Self {
        Self {
            voxels: Box::new([0u64; PADDED_CHUNK_BITMAP_ARRAY_LEN]),
        }
    }

    fn set(&mut self, x: i32, y: i32, z: i32) {
        let padded_x = (x + 1) as u64;
        let padded_y = (y + 1) as u64;
        let padded_z = (z + 1) as u64;

        let linear = (padded_y * PADDED_CHUNK_SIZE + padded_z) * PADDED_CHUNK_SIZE + padded_x;
        let word = linear / 64;
        let bit = linear % 64;

        self.voxels[word as usize] |= 1u64 << bit;
    }

    pub fn from_chunk_and_borders(chunk: &Chunk, chunk_borders: &ChunkBorders) -> Self {
        let mut padded_chunk = PaddedChunk::new();

        // Inside chunk
        for x in 0..CHUNK_SIZE {
            for y in 0..CHUNK_SIZE {
                for z in 0..CHUNK_SIZE {
                    if chunk.get(x, y, z).is_solid() {
                        padded_chunk.set(x as i32, y as i32, z as i32);
                    }
                }
            }
        }
        // Adjecent Chunk Sides
        for x in 0..CHUNK_SIZE {
            for z in 0..CHUNK_SIZE {
                if chunk_borders.up[x as usize] & 1u32 << z != 0 {
                    padded_chunk.set(x as i32, CHUNK_SIZE as i32, z as i32);
                }
                if chunk_borders.down[x as usize] & 1u32 << z != 0 {
                    padded_chunk.set(x as i32, -1, z as i32);
                }
            }
        }
        for z in 0..CHUNK_SIZE {
            for y in 0..CHUNK_SIZE {
                if chunk_borders.left[z as usize] & 1u32 << y != 0 {
                    padded_chunk.set(-1, y as i32, z as i32);
                }
                if chunk_borders.right[z as usize] & 1u32 << y != 0 {
                    padded_chunk.set(CHUNK_SIZE as i32, y as i32, z as i32);
                }
            }
        }
        for y in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                if chunk_borders.front[y as usize] & 1u32 << x != 0 {
                    padded_chunk.set(x as i32, y as i32, CHUNK_SIZE as i32);
                }
                if chunk_borders.back[y as usize] & 1u32 << x != 0 {
                    padded_chunk.set(x as i32, y as i32, -1);
                }
            }
        }
        // Adjecent Chunk Edges
        for y in 0..CHUNK_SIZE {
            if chunk_borders.left_back & 1u32 << y != 0 {
                padded_chunk.set(-1, y as i32, -1);
            }
            if chunk_borders.left_front & 1u32 << y != 0 {
                padded_chunk.set(-1, y as i32, CHUNK_SIZE as i32);
            }
            if chunk_borders.right_back & 1u32 << y != 0 {
                padded_chunk.set(CHUNK_SIZE as i32, y as i32, -1);
            }
            if chunk_borders.right_front & 1u32 << y != 0 {
                padded_chunk.set(CHUNK_SIZE as i32, y as i32, CHUNK_SIZE as i32);
            }
        }
        for z in 0..CHUNK_SIZE {
            if chunk_borders.left_down & 1u32 << z != 0 {
                padded_chunk.set(-1, -1, z as i32);
            }
            if chunk_borders.left_up & 1u32 << z != 0 {
                padded_chunk.set(-1, CHUNK_SIZE as i32, z as i32);
            }
            if chunk_borders.right_down & 1u32 << z != 0 {
                padded_chunk.set(CHUNK_SIZE as i32, -1, z as i32);
            }
            if chunk_borders.right_up & 1u32 << z != 0 {
                padded_chunk.set(CHUNK_SIZE as i32, CHUNK_SIZE as i32, z as i32);
            }
        }
        for x in 0..CHUNK_SIZE {
            if chunk_borders.down_back & 1u32 << x != 0 {
                padded_chunk.set(x as i32, -1, -1);
            }
            if chunk_borders.down_front & 1u32 << x != 0 {
                padded_chunk.set(x as i32, -1, CHUNK_SIZE as i32);
            }
            if chunk_borders.up_back & 1u32 << x != 0 {
                padded_chunk.set(x as i32, CHUNK_SIZE as i32, -1);
            }
            if chunk_borders.up_front & 1u32 << x != 0 {
                padded_chunk.set(x as i32, CHUNK_SIZE as i32, CHUNK_SIZE as i32);
            }
        }
        // Adjecent Chunk Corners
        if chunk_borders.corners & 1u8 != 0 {
            padded_chunk.set(-1, -1, -1);
        }
        if chunk_borders.corners << 1 & 1u8 != 0 {
            padded_chunk.set(-1, -1, CHUNK_SIZE as i32);
        }
        if chunk_borders.corners << 2 & 1u8 != 0 {
            padded_chunk.set(-1, CHUNK_SIZE as i32, -1);
        }
        if chunk_borders.corners << 3 & 1u8 != 0 {
            padded_chunk.set(-1, CHUNK_SIZE as i32, CHUNK_SIZE as i32);
        }
        if chunk_borders.corners << 4 & 1u8 != 0 {
            padded_chunk.set(CHUNK_SIZE as i32, -1, -1);
        }
        if chunk_borders.corners << 5 & 1u8 != 0 {
            padded_chunk.set(CHUNK_SIZE as i32, -1, CHUNK_SIZE as i32);
        }
        if chunk_borders.corners << 6 & 1u8 != 0 {
            padded_chunk.set(CHUNK_SIZE as i32, CHUNK_SIZE as i32, -1);
        }
        if chunk_borders.corners << 7 & 1u8 != 0 {
            padded_chunk.set(CHUNK_SIZE as i32, CHUNK_SIZE as i32, CHUNK_SIZE as i32);
        }

        padded_chunk
    }

    pub fn is_solid(&self, x: i32, y: i32, z: i32) -> bool {
        debug_assert!(x >= -1 && x <= CHUNK_SIZE as i32);
        debug_assert!(y >= -1 && y <= CHUNK_SIZE as i32);
        debug_assert!(z >= -1 && z <= CHUNK_SIZE as i32);

        let padded_x = (x + 1) as u64;
        let padded_y = (y + 1) as u64;
        let padded_z = (z + 1) as u64;

        let linear = (padded_y * PADDED_CHUNK_SIZE + padded_z) * PADDED_CHUNK_SIZE + padded_x;
        let word = linear / 64;
        let bit = linear % 64;

        // Is the bit set?
        self.voxels[word as usize] & 1u64 << bit != 0
    }
}

#[cfg(test)]
pub mod chunk_test {
    use crate::world::chunk::Chunk;
    #[test]
    pub fn test_idx() {
        let idx = Chunk::idx(1, 0, 0);
        let coord = Chunk::coord(idx);
        debug_assert_eq!(coord, (1, 0, 0));
    }
}
