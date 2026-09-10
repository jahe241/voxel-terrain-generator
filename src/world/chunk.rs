use crate::voxel::{Corner, Edge, Facing, VoxelType};

pub const CHUNK_SIZE: u32 = 32;
pub const CELL_COUNT: u32 = CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE;

pub type ChunkCoord = [i32; 3];

pub struct ChunkBorders {
    pub up: [u32; CHUNK_SIZE as usize], // y=chunk_y+1, rows = x, bits = z
    pub down: [u32; CHUNK_SIZE as usize], // y=chunk_y-1, rows = x, bits = z
    pub left: [u32; CHUNK_SIZE as usize], // x=chunk_x-1, rows = z, bits = x
    pub right: [u32; CHUNK_SIZE as usize], // x=chunk_x+1, rows = z, bits = x
    pub front: [u32; CHUNK_SIZE as usize], // z=chunk-1, rows = y, bits = x
    pub back: [u32; CHUNK_SIZE as usize], // z=chunk-1, rows = y, bits = x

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

#[derive(Clone, Debug)]
pub struct Chunk {
    pub voxel: Box<[VoxelType; CELL_COUNT as usize]>,
    pub coord: ChunkCoord,
}

impl Chunk {
    pub fn new(voxel: Box<[VoxelType; CELL_COUNT as usize]>, coord: ChunkCoord) -> Self {
        Self { voxel, coord }
    }

    pub fn idx(x: u32, y: u32, z: u32) -> u32 {
        assert!(x < CHUNK_SIZE && y < CHUNK_SIZE && z < CHUNK_SIZE);

        let chunk_x = x;
        let chunk_y = CHUNK_SIZE * y;
        let chunk_z = CHUNK_SIZE * CHUNK_SIZE * z;

        chunk_x + chunk_y + chunk_z
    }

    pub fn coord(idx: u32) -> (u32, u32, u32) {
        let s = CHUNK_SIZE;
        let z = (idx / (s * s)) as u32; // strip z (stride S²)
        let rem = idx % (s * s);
        let y = (rem / s) as u32; // strip y (stride S)
        let x = (rem % s) as u32; // remainder is x (stride 1)
        assert!(x < CHUNK_SIZE && y < CHUNK_SIZE && z < CHUNK_SIZE);
        (x, y, z)
    }

    pub fn get(&self, x: u32, y: u32, z: u32) -> VoxelType {
        let idx = Chunk::idx(x, y, z);
        self.voxel[idx as usize]
    }

    pub fn new_flat() -> Self {
        let mut voxel = Box::new([VoxelType::Air; CELL_COUNT as usize]);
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
        Self {
            voxel,
            coord: [0, 0, 0],
        }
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
            _ => {
                panic!("Wrong Combination of facings")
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

#[cfg(test)]
pub mod chunk_test {
    use crate::world::chunk::Chunk;
    #[test]
    pub fn test_idx() {
        let idx = Chunk::idx(1, 0, 0);
        let coord = Chunk::coord(idx);
        assert_eq!(coord, (1, 0, 0));
    }
}
