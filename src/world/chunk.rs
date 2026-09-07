use crate::voxel::VoxelType;

pub const CHUNK_SIZE: u32 = 32;
pub const CELL_COUNT: u32 = CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE;

pub type ChunkCoord = [i32; 3];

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

#[derive(Clone, Copy)]
pub struct NeighborBorders {
    // -Z neighbor, its z=S-1 slab: row=y, bit=x  → replaces any_x[S-1][y] (mesher.rs:311)
    pub back: [u32; CHUNK_SIZE as usize],
    // +Z neighbor, its z=0 slab:   row=y, bit=x  → replaces any_x[0][y]   (mesher.rs:312)
    pub front: [u32; CHUNK_SIZE as usize],
    // -X neighbor, its x=S-1 slab: row=z, bit=y  → replaces any_y[S-1][z] (mesher.rs:351)
    pub left: [u32; CHUNK_SIZE as usize],
    // +X neighbor, its x=0 slab:   row=z, bit=y  → replaces any_y[0][z]   (mesher.rs:352)
    pub right: [u32; CHUNK_SIZE as usize],
    // -Y neighbor, its y=S-1 slab: row=x, bit=z  → replaces any_z[S-1][x] (mesher.rs:391)
    pub down: [u32; CHUNK_SIZE as usize],
    // +Y neighbor, its y=0 slab:   row=x, bit=z  → replaces any_z[0][x]   (mesher.rs:392)
    pub up: [u32; CHUNK_SIZE as usize],
}
