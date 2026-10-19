use std::{
    collections::BTreeMap,
    sync::{Arc, mpsc},
    time::Instant,
};

use crate::{
    voxel::{AO_LUT, Facing, INDICES, VERTICES, Vertex, Voxel, VoxelType, WorldPosition},
    world::chunk::{CHUNK_SIZE, CHUNK_SIZE_USIZE, Chunk, ChunkBorders, PaddedChunk},
};

pub type MeshRef = Arc<ChunkMesh>;

#[derive(Clone, Debug)]
pub struct ChunkMesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl ChunkMesh {
    pub fn new_empty() -> Self {
        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
        }
    }

    pub fn mesh_chunk(chunk: &Chunk) -> Self {
        let mut count_voxels = 0;
        let mut vertices: Vec<Vertex> = Vec::new();
        let mut indices: Vec<u32> = Vec::new();
        for x in 0..CHUNK_SIZE {
            for y in 0..CHUNK_SIZE {
                for z in 0..CHUNK_SIZE {
                    let voxel_type = chunk.get(x, y, z);
                    if voxel_type.is_solid() {
                        let voxel = Voxel {
                            world_position: WorldPosition {
                                x: x as f32,
                                y: y as f32,
                                z: z as f32,
                            },
                            voxel_type,
                        };
                        vertices.extend(voxel.calc_vertices());
                        indices.extend(
                            INDICES
                                .iter()
                                .map(|e| e + (count_voxels * VERTICES.len() as u32)),
                        );
                        count_voxels += 1;
                    }
                }
            }
        }
        ChunkMesh { vertices, indices }
    }

    pub fn mesh_chunk_face_culling(chunk: &Chunk) -> Self {
        let mut vertices: Vec<Vertex> = Vec::new();
        let mut indices: Vec<u32> = Vec::new();
        for x_chunk in 0..CHUNK_SIZE {
            for y_chunk in 0..CHUNK_SIZE {
                for z_chunk in 0..CHUNK_SIZE {
                    let voxel_type = chunk.get(x_chunk, y_chunk, z_chunk);
                    if voxel_type.is_solid() {
                        let occupied_back = if z_chunk == 0 {
                            false
                        } else {
                            chunk.get(x_chunk, y_chunk, z_chunk - 1).is_solid()
                        };
                        let occupied_front = if z_chunk == CHUNK_SIZE - 1 {
                            false
                        } else {
                            chunk.get(x_chunk, y_chunk, z_chunk + 1).is_solid()
                        };
                        let occupied_right = if x_chunk == CHUNK_SIZE - 1 {
                            false
                        } else {
                            chunk.get(x_chunk + 1, y_chunk, z_chunk).is_solid()
                        };
                        let occupied_left = if x_chunk == 0 {
                            false
                        } else {
                            chunk.get(x_chunk - 1, y_chunk, z_chunk).is_solid()
                        };
                        let occupied_up = if y_chunk == CHUNK_SIZE - 1 {
                            false
                        } else {
                            chunk.get(x_chunk, y_chunk + 1, z_chunk).is_solid()
                        };
                        let occupied_down = if y_chunk == 0 {
                            false
                        } else {
                            chunk.get(x_chunk, y_chunk - 1, z_chunk).is_solid()
                        };

                        let mut voxel_vertices: Vec<Vertex> = Vec::new();
                        let mut voxel_indices: Vec<u32> = Vec::new();

                        let x_world = x_chunk as i32 + (chunk.coord[0] * CHUNK_SIZE as i32);
                        let y_world = y_chunk as i32 + (chunk.coord[1] * CHUNK_SIZE as i32);
                        let z_world = z_chunk as i32 + (chunk.coord[2] * CHUNK_SIZE as i32);
                        let world_position: WorldPosition =
                            (x_world as f32, y_world as f32, z_world as f32).into();
                        if !occupied_back {
                            let (face_vertices, face_indices) = Voxel::vertices_side(
                                Facing::Back,
                                &world_position,
                                vertices.len() as u32 + voxel_vertices.len() as u32,
                            );
                            voxel_vertices.extend(face_vertices);
                            voxel_indices.extend(face_indices);
                        }
                        if !occupied_front {
                            let (face_vertices, face_indices) = Voxel::vertices_side(
                                Facing::Front,
                                &world_position,
                                vertices.len() as u32 + voxel_vertices.len() as u32,
                            );
                            voxel_vertices.extend(face_vertices);
                            voxel_indices.extend(face_indices);
                        }
                        if !occupied_up {
                            let (face_veritces, face_indices) = Voxel::vertices_side(
                                Facing::Up,
                                &world_position,
                                vertices.len() as u32 + voxel_vertices.len() as u32,
                            );
                            voxel_vertices.extend(face_veritces);
                            voxel_indices.extend(face_indices);
                        }
                        if !occupied_down {
                            let (face_vertices, face_indices) = Voxel::vertices_side(
                                Facing::Down,
                                &world_position,
                                vertices.len() as u32 + voxel_vertices.len() as u32,
                            );
                            voxel_vertices.extend(face_vertices);
                            voxel_indices.extend(face_indices);
                        }
                        if !occupied_right {
                            let (face_vertices, face_indices) = Voxel::vertices_side(
                                Facing::Right,
                                &world_position,
                                vertices.len() as u32 + voxel_vertices.len() as u32,
                            );
                            voxel_vertices.extend(face_vertices);
                            voxel_indices.extend(face_indices);
                        }
                        if !occupied_left {
                            let (face_vertices, face_indices) = Voxel::vertices_side(
                                Facing::Left,
                                &world_position,
                                vertices.len() as u32 + voxel_vertices.len() as u32,
                            );
                            voxel_vertices.extend(face_vertices);
                            voxel_indices.extend(face_indices);
                        }
                        let voxel_color = voxel_type.get_color();
                        for v in voxel_vertices.iter_mut() {
                            v.color = voxel_color;
                        }
                        vertices.extend(voxel_vertices);
                        indices.extend(voxel_indices);
                    }
                }
            }
        }
        ChunkMesh { vertices, indices }
    }

    pub fn mesh_chunk_binary_face_culling(chunk: &Chunk) -> Self {
        let mut vertices: Vec<Vertex> = Vec::new();
        let mut indices: Vec<u32> = Vec::new();

        let mut x_mask = [[0u32; CHUNK_SIZE as usize]; CHUNK_SIZE as usize];
        let mut y_mask = [[0u32; CHUNK_SIZE as usize]; CHUNK_SIZE as usize];
        let mut z_mask = [[0u32; CHUNK_SIZE as usize]; CHUNK_SIZE as usize];

        for z in 0..CHUNK_SIZE {
            for y in 0..CHUNK_SIZE {
                for x in 0..CHUNK_SIZE {
                    if chunk.get(x, y, z).is_solid() {
                        x_mask[z as usize][y as usize] |= 1 << x;
                        y_mask[z as usize][x as usize] |= 1 << y;
                        z_mask[y as usize][x as usize] |= 1 << z;
                    }
                }
            }
        }

        let mut emit = |face: Facing, x: u32, y: u32, z: u32| {
            let voxel_type = chunk.get(x, y, z);
            let world_position: WorldPosition = (
                (x as i32 + chunk.coord[0] * CHUNK_SIZE as i32) as f32,
                (y as i32 + chunk.coord[1] * CHUNK_SIZE as i32) as f32,
                (z as i32 + chunk.coord[2] * CHUNK_SIZE as i32) as f32,
            )
                .into();

            let (mut face_vertices, face_indices) =
                Voxel::vertices_side(face, &world_position, vertices.len() as u32);
            let voxel_color = voxel_type.get_color();

            for v in face_vertices.iter_mut() {
                v.color = voxel_color;
            }

            vertices.extend(face_vertices);
            indices.extend(face_indices);
        };

        // Z faces: bit = z, row indexed by (y, x)
        #[allow(clippy::needless_range_loop)]
        for y in 0..CHUNK_SIZE as usize {
            for x in 0..CHUNK_SIZE as usize {
                let m = z_mask[y][x];
                let mut back = m & !(m << 1);
                while back != 0 {
                    let z = back.trailing_zeros();
                    emit(Facing::Back, x as u32, y as u32, z);
                    back &= back - 1;
                }
                let mut front = m & !(m >> 1);
                while front != 0 {
                    let z = front.trailing_zeros();
                    emit(Facing::Front, x as u32, y as u32, z);
                    front &= front - 1;
                }
            }
        }

        // Y faces: bit = y, row indexed by (z, x)
        #[allow(clippy::needless_range_loop)]
        for z in 0..CHUNK_SIZE as usize {
            for x in 0..CHUNK_SIZE as usize {
                let m = y_mask[z][x];
                let mut down = m & !(m << 1);
                while down != 0 {
                    let y = down.trailing_zeros();
                    emit(Facing::Down, x as u32, y, z as u32);
                    down &= down - 1;
                }
                let mut up = m & !(m >> 1);
                while up != 0 {
                    let y = up.trailing_zeros();
                    emit(Facing::Up, x as u32, y, z as u32);
                    up &= up - 1;
                }
            }
        }

        // X faces: bit = x, row indexed by (z, y)
        #[allow(clippy::needless_range_loop)]
        for z in 0..CHUNK_SIZE as usize {
            for y in 0..CHUNK_SIZE as usize {
                let m = x_mask[z][y];
                let mut left = m & !(m << 1);
                while left != 0 {
                    let x = left.trailing_zeros();
                    emit(Facing::Left, x, y as u32, z as u32);
                    left &= left - 1;
                }
                let mut right = m & !(m >> 1);
                while right != 0 {
                    let x = right.trailing_zeros();
                    emit(Facing::Right, x, y as u32, z as u32);
                    right &= right - 1;
                }
            }
        }
        ChunkMesh { vertices, indices }
    }

    pub fn mesh_chunk_greedy_fast(
        chunk: &Chunk,
        chunk_border: &ChunkBorders,
        time_channel: Option<mpsc::Sender<f64>>,
    ) -> Self {
        let before = Instant::now();

        if chunk.is_empty() {
            return ChunkMesh::new_empty();
        }

        let mut mesh_builder = MeshBuilder::new();
        let padded_chunk = PaddedChunk::from_chunk_and_borders(chunk, chunk_border);

        // TODO: Currently hardcoded block type, need to change that
        const BLOCK_TYPES_LEN: usize = 2;
        const BLOCK_TYPES: [VoxelType; 2] = [VoxelType::Dirt, VoxelType::Stone];

        // Occupancy mask for each axis (x, y, z)
        // The axis represents the slice
        // For example occupancy_mask[0] are for the left and right faces where slice=x, row=z bit=y
        // For reference look at const FACES
        let mut occupancy_mask = [[[0u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE]; 3];
        // Same as occupancy mask only grouped by each block type
        let mut type_mask = [[[[0u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE]; 3]; BLOCK_TYPES_LEN];

        // Build the occupancy and type mask for each axis
        for z in 0..CHUNK_SIZE {
            for y in 0..CHUNK_SIZE {
                for x in 0..CHUNK_SIZE {
                    let vt = chunk.get(x, y, z);
                    if vt.is_solid() {
                        let vt_idx: u32 = vt.into();
                        let vt_idx = (vt_idx - 1u32) as usize;
                        occupancy_mask[0][x as usize][z as usize] |= 1u32 << y;
                        occupancy_mask[1][y as usize][x as usize] |= 1u32 << z;
                        occupancy_mask[2][z as usize][y as usize] |= 1u32 << x;
                        type_mask[vt_idx][0][x as usize][z as usize] |= 1u32 << y;
                        type_mask[vt_idx][1][y as usize][x as usize] |= 1u32 << z;
                        type_mask[vt_idx][2][z as usize][y as usize] |= 1u32 << x;
                    }
                }
            }
        }

        // Iterate over each Face direction
        #[allow(clippy::needless_range_loop)]
        for spec in FACES {
            for block_type in 0..BLOCK_TYPES_LEN {
                for slice in 0..CHUNK_SIZE_USIZE {
                    // Faces withing the slice with the same ao signature get grouped together
                    // Used later for correctly greedy merging faces with the same ao value together.
                    // We use a B-Tree here for deterministic loop later when greedy merging
                    let mut ao_bucket: BTreeMap<u8, [u32; CHUNK_SIZE_USIZE]> = BTreeMap::new();
                    for row in 0..CHUNK_SIZE_USIZE {
                        // This is the whole face culling. Just take the type mask and the corresponding neighbour occupancy mask
                        // FACE CULLING + BAKED AO CALCULATION ----------------------
                        // Visible faces withing the row
                        let mut m = type_mask[block_type][spec.axis as usize][slice][row]
                            & !neighbour_mask(&spec, slice, row, chunk_border, &occupancy_mask);
                        while m != 0 {
                            let bit = m.trailing_zeros() as usize;
                            let pos = calc_pos(&spec, slice, row, bit);
                            // Calculate ao value for each corner of the face
                            let ao = [
                                corner_ao(&padded_chunk, &spec, pos, spec.corners[0]),
                                corner_ao(&padded_chunk, &spec, pos, spec.corners[1]),
                                corner_ao(&padded_chunk, &spec, pos, spec.corners[2]),
                                corner_ao(&padded_chunk, &spec, pos, spec.corners[3]),
                            ];
                            // The ao signature that is used to group faces together
                            let ao_signature = pack_ao(ao);
                            ao_bucket
                                .entry(ao_signature)
                                .or_insert([0u32; CHUNK_SIZE_USIZE])[row] |= 1u32 << bit;
                            m &= m - 1;
                        }
                        // ----------------------------------------------------------
                    }
                    // Greedy Merge for every inserted ao signature
                    // Take the resulting GreedyRect and calculate the correct position, etc. for the vertices.
                    for (ao_sig, mut mask) in ao_bucket.into_iter() {
                        for rect in greedy_merge_fast(&mut mask).into_iter() {
                            let ao = unpack_ao(ao_sig);
                            let mut pos = calc_pos(&spec, slice, rect.row, rect.bit);
                            // Move pos from chunk local to world position
                            pos[0] += chunk.coord[0] * CHUNK_SIZE as i32;
                            pos[1] += chunk.coord[1] * CHUNK_SIZE as i32;
                            pos[2] += chunk.coord[2] * CHUNK_SIZE as i32;
                            let (vertices, indices) = Voxel::vertices_side_sized_wo_offset(
                                spec.facing,
                                &WorldPosition {
                                    x: pos[0] as f32,
                                    y: pos[1] as f32,
                                    z: pos[2] as f32,
                                },
                                rect.width,
                                rect.height,
                                BLOCK_TYPES[block_type].get_color(),
                                ao,
                            );
                            mesh_builder.push(vertices, indices);
                        }
                    }
                }
            }
        }

        if let Some(channel) = time_channel {
            let after = Instant::now();
            let _ = channel.send((after - before).as_secs_f64());
        }

        let (vertices, indices) = mesh_builder.finish();
        Self { vertices, indices }
    }
}

/**
 * Retrieves the occupacy mask for the neighbouring slice along the face normal.
 * Falls back to ChunkBorders when one position is at an edge of the chunk.
 *
 */
#[inline]
fn neighbour_mask(
    spec: &FaceSpec,
    slice: usize,
    row: usize,
    chunk_borders: &ChunkBorders,
    occupancy_mask: &[[[u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE]; 3],
) -> u32 {
    match spec.facing {
        Facing::Back => {
            if slice == 0 {
                chunk_borders.back[row]
            } else {
                occupancy_mask[spec.axis as usize][slice - 1][row]
            }
        }
        Facing::Front => {
            if slice == CHUNK_SIZE_USIZE - 1 {
                chunk_borders.front[row]
            } else {
                occupancy_mask[spec.axis as usize][slice + 1][row]
            }
        }
        Facing::Left => {
            if slice == 0 {
                chunk_borders.left[row]
            } else {
                occupancy_mask[spec.axis as usize][slice - 1][row]
            }
        }
        Facing::Right => {
            if slice == CHUNK_SIZE_USIZE - 1 {
                chunk_borders.right[row]
            } else {
                occupancy_mask[spec.axis as usize][slice + 1][row]
            }
        }
        Facing::Down => {
            if slice == 0 {
                chunk_borders.down[row]
            } else {
                occupancy_mask[spec.axis as usize][slice - 1][row]
            }
        }
        Facing::Up => {
            if slice == CHUNK_SIZE_USIZE - 1 {
                chunk_borders.up[row]
            } else {
                occupancy_mask[spec.axis as usize][slice + 1][row]
            }
        }
    }
}

fn greedy_merge_fast(mask: &mut [u32; CHUNK_SIZE_USIZE]) -> Vec<GreedyRect> {
    const S: usize = CHUNK_SIZE as usize;
    let mut ret = Vec::new();
    for mask_row in 0..S {
        let mut m = mask[mask_row];
        while m != 0 {
            let beginning_offset = m.trailing_zeros();
            let grow_width = (m >> beginning_offset).trailing_ones();

            let grow_window = if grow_width == 32 {
                u32::MAX
            } else {
                ((1u32 << grow_width) - 1) << beginning_offset
            };
            let mut grow_height = 1usize;

            while mask_row + grow_height < S
                && (mask[mask_row + grow_height] & grow_window) == grow_window
            {
                grow_height += 1;
            }
            for mask_row_value in mask.iter_mut().skip(mask_row).take(grow_height) {
                *mask_row_value &= !grow_window;
            }
            ret.push(GreedyRect {
                row: mask_row,
                bit: beginning_offset as usize,
                width: grow_width,
                height: grow_height as u32,
            });
            m &= !grow_window;
        }
    }
    ret
}

struct GreedyRect {
    row: usize,
    bit: usize,
    width: u32,
    height: u32,
}

/**
 * Calculate the x,y,z position from spec, slice, row and bit.
 */
#[inline]
fn calc_pos(spec: &FaceSpec, slice: usize, row: usize, bit: usize) -> [i32; 3] {
    let mut ret = [0i32; 3];
    let (axis_row, axis_bit) = spec.axis.get_row_bit_axis();
    ret[spec.axis as usize] = slice as i32;
    ret[axis_row] = row as i32;
    ret[axis_bit] = bit as i32;
    ret
}

/**
 * Calculates the ao count of a single corner
 */
#[inline]
fn corner_ao(
    padded_chunk: &PaddedChunk,
    face_spec: &FaceSpec,
    pos: [i32; 3],
    corner_offset: (i8, i8),
) -> u8 {
    let axis = face_spec.axis as usize;
    let (axis_row, axis_bit) = face_spec.axis.get_row_bit_axis();
    let mut base = pos;
    base[axis] += face_spec.facing_sign;

    let mut side1 = base;
    side1[axis_row] += corner_offset.1 as i32;
    let mut side2 = base;
    side2[axis_bit] += corner_offset.0 as i32;
    let mut corner = base;
    corner[axis_row] += corner_offset.1 as i32;
    corner[axis_bit] += corner_offset.0 as i32;

    let (s1, s2, c) = (
        padded_chunk.is_solid(side1[0], side1[1], side1[2]),
        padded_chunk.is_solid(side2[0], side2[1], side2[2]),
        padded_chunk.is_solid(corner[0], corner[1], corner[2]),
    );
    if s1 && s2 {
        3
    } else {
        s1 as u8 + s2 as u8 + c as u8
    }
}

/**
 * Used for easier mesh construction.
 * Does the index offset on push.
 */
pub struct MeshBuilder {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
}
impl Default for MeshBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl MeshBuilder {
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
        }
    }

    pub fn push(&mut self, vertices: Vec<Vertex>, indices: Vec<u32>) {
        let index_offset = self.vertices.len();
        self.vertices.extend(vertices);
        self.indices
            .extend(indices.iter().map(|e| e + index_offset as u32));
    }

    pub fn finish(self) -> (Vec<Vertex>, Vec<u32>) {
        (self.vertices, self.indices)
    }
}

/**
 * Represent a 3D axis and the slice, row, bit layout for each.
 */
#[derive(Debug, Clone, Copy)]
pub enum Axis {
    X = 0,
    Y = 1,
    Z = 2,
}
impl Axis {
    /**
     * Returns (row_axis, bit_axis) for a face whose normal is this axis.
     * The mask is indexed like mask[axis][slice][row] with the bit position along bit_axis.
     * Used to get x,y,z coords from axis, slice, row.
     */
    pub fn get_row_bit_axis(&self) -> (usize, usize) {
        match self {
            Axis::X => (2, 1),
            Axis::Y => (0, 2),
            Axis::Z => (1, 0),
        }
    }
}

/**
 * Holds all the face specific data. Used for creating the FACES lookup table for easy iterating over all faces.
 * Allows us to loop through each face and generalize the culling and merging problem for all axis.
 */
struct FaceSpec {
    facing: Facing,
    axis: Axis,
    /// Right, Up, Front is positive, ohter facings are negative
    facing_sign: i32,
    /**
     * Per output vertex i (in VERTICES order for this face)a:
     * corners[i].0 = corner offset sign aling the bit/width axis
     * corners[i].1 = corner offset sign along the row/height axis
     */
    corners: [(i8, i8); 4],
}

/**
 * Lookup Table for all faces. Used in the new greedy mesher for easy loop over all face directions.
 */
const FACES: [FaceSpec; 6] = [
    // vertex order per VERTICES comment:
    // Front: [LD,      RD,      RU,      LU    ]
    FaceSpec {
        facing: Facing::Front,
        axis: Axis::Z,
        facing_sign: 1,
        corners: [(-1, -1), (1, -1), (1, 1), (-1, 1)],
    },
    // Back:  [LD,      LU,      RU,      RD    ]
    FaceSpec {
        facing: Facing::Back,
        axis: Axis::Z,
        facing_sign: -1,
        corners: [(-1, -1), (-1, 1), (1, 1), (1, -1)],
    },
    // Right: [DF,      DB,      UB,      UF    ]   (the odd one — v=Front is +Z)
    FaceSpec {
        facing: Facing::Right,
        axis: Axis::X,
        facing_sign: 1,
        corners: [(-1, 1), (-1, -1), (1, -1), (1, 1)],
    },
    // Left:  [DB,      DF,      UF,      UB    ]
    FaceSpec {
        facing: Facing::Left,
        axis: Axis::X,
        facing_sign: -1,
        corners: [(-1, -1), (-1, 1), (1, 1), (1, -1)],
    },
    // Up:    [LB,      LF,      RF,      RB    ]
    FaceSpec {
        facing: Facing::Up,
        axis: Axis::Y,
        facing_sign: 1,
        corners: [(-1, -1), (1, -1), (1, 1), (-1, 1)],
    },
    // Down:  [LB,      RB,      RF,      LF    ]
    FaceSpec {
        facing: Facing::Down,
        axis: Axis::Y,
        facing_sign: -1,
        corners: [(-1, -1), (-1, 1), (1, 1), (1, -1)],
    },
];

/**
 * Takes the ao count of a face and packs it into a 8 bit signature.
 * As a ao count for a single corner of the face cannot go above 3, each corner occupies 2 bits
 * | 1| 2| 3| 4|
 * |00|00|00|00|
 */
#[inline]
fn pack_ao(c: [u8; 4]) -> u8 {
    c[0] | c[1] << 2 | c[2] << 4 | c[3] << 6
}

/**
 * Unpacks the given ao signature into the [f32; 4] array of ao values.
 * It first reverses the process of pack_ao. This gives us the indices [0..=3] for the AO_LUT value.
 * With the derived indices the [f32; 4] array is constructed.
 */
#[inline]
fn unpack_ao(sig: u8) -> [f32; 4] {
    [
        AO_LUT[(sig & 3) as usize],
        AO_LUT[((sig >> 2) & 3) as usize],
        AO_LUT[((sig >> 4) & 3) as usize],
        AO_LUT[((sig >> 6) & 3) as usize],
    ]
}
