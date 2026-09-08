use crate::voxel::{Facing, VoxelType};

pub const CHUNK_SIZE: u32 = 32;
pub const CELL_COUNT: u32 = CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE;

pub type ChunkCoord = [i32; 3];

pub struct ChunkBorders {
    pub up: [u32; CHUNK_SIZE as usize],
    pub down: [u32; CHUNK_SIZE as usize],
    pub left: [u32; CHUNK_SIZE as usize],
    pub right: [u32; CHUNK_SIZE as usize],
    pub front: [u32; CHUNK_SIZE as usize],
    pub back: [u32; CHUNK_SIZE as usize],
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
