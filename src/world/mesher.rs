use std::{
    collections::{BTreeMap, HashMap},
    sync::mpsc,
    time::Instant,
};

use crate::{
    voxel::{
        AO_LUT, AO_LUT_LEN, Facing, INDICES, VERTICES, Vertex, Voxel, VoxelType, WorldPosition,
    },
    world::chunk::{
        CHUNK_SIZE, CHUNK_SIZE_USIZE, Chunk, ChunkBorders, PADDED_CHUNK_SIZE, PaddedChunk,
    },
};

#[derive(Clone, Debug)]
pub struct ChunkMesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl ChunkMesh {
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

    pub fn mesh_chunk_greedy(
        chunk: &Chunk,
        chunk_borders: ChunkBorders,
        time_channel: Option<mpsc::Sender<f64>>,
    ) -> Self {
        let before = Instant::now();
        let mut vertices: Vec<Vertex> = Vec::new();
        let mut indices: Vec<u32> = Vec::new();
        const CHUNK_SIZE_USIZE: usize = CHUNK_SIZE as usize;
        const BLOCK_TYPES: usize = 2;
        let block_type = [VoxelType::Dirt, VoxelType::Stone];
        let padded_chunk = PaddedChunk::from_chunk_and_borders(chunk, &chunk_borders);

        let mut x_bits_by_block_type = [[[0u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE]; BLOCK_TYPES]; // [t][z][y], bit = x  (for Z faces)
        let mut y_bits_by_block_type = [[[0u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE]; BLOCK_TYPES]; // [t][x][z], bit = y  (for X faces)
        let mut z_bits_by_block_type = [[[0u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE]; BLOCK_TYPES]; // [t][y][x], bit = z  (for Y faces)
        let mut x_bits_any_solid_block_type = [[0u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE]; // [z][y], bit = x
        let mut y_bits_any_solid_block_type = [[0u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE]; // [x][z], bit = y
        let mut z_bits_any_solid_block_type = [[0u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE]; // [y][x], bit = z

        for z in 0..CHUNK_SIZE {
            for y in 0..CHUNK_SIZE {
                for x in 0..CHUNK_SIZE {
                    let vt = chunk.get(x, y, z);
                    if vt.is_solid() {
                        let t: u32 = vt.into();
                        // Minus one bc VoxelType::Air == 0
                        let t = (t - 1u32) as usize;
                        assert!(t < BLOCK_TYPES);
                        x_bits_by_block_type[t][z as usize][y as usize] |= 1 << x;
                        y_bits_by_block_type[t][x as usize][z as usize] |= 1 << y;
                        z_bits_by_block_type[t][y as usize][x as usize] |= 1 << z;
                        x_bits_any_solid_block_type[z as usize][y as usize] |= 1 << x;
                        y_bits_any_solid_block_type[x as usize][z as usize] |= 1 << y;
                        z_bits_any_solid_block_type[y as usize][x as usize] |= 1 << z;
                    }
                }
            }
        }
        let mut emit = |face: Facing,
                        x: u32,
                        y: u32,
                        z: u32,
                        w: u32,
                        h: u32,
                        color: [f32; 3],
                        ao_values: [f32; 4]| {
            let world_position: WorldPosition = (
                (x as i32 + chunk.coord[0] * CHUNK_SIZE as i32) as f32,
                (y as i32 + chunk.coord[1] * CHUNK_SIZE as i32) as f32,
                (z as i32 + chunk.coord[2] * CHUNK_SIZE as i32) as f32,
            )
                .into();
            let (mut face_vertices, face_indices) = Voxel::vertices_side_sized(
                face,
                &world_position,
                w,
                h,
                vertices.len() as u32,
                ao_values,
            );
            for v in face_vertices.iter_mut() {
                v.color = color;
            }
            vertices.extend(face_vertices);
            indices.extend(face_indices);
        };
        // Z faces: slice = z, rows = y, bits = x
        // voxel(coord) = (bit, row, slice), width spans x, height spans y
        for block_type_idx in 0..BLOCK_TYPES {
            let mut back_map: HashMap<u8, [[u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE]> =
                HashMap::new();
            let mut front_map: HashMap<u8, [[u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE]> =
                HashMap::new();
            for z in 0..CHUNK_SIZE_USIZE {
                for y in 0..CHUNK_SIZE_USIZE {
                    let m = x_bits_by_block_type[block_type_idx][z][y];
                    let prev = if z == 0 {
                        chunk_borders.back[y]
                    } else {
                        x_bits_any_solid_block_type[z - 1][y]
                    };
                    let next = if z == CHUNK_SIZE_USIZE - 1 {
                        chunk_borders.front[y]
                    } else {
                        x_bits_any_solid_block_type[z + 1][y]
                    };

                    let back_without_ao = m & !prev;
                    let front_without_ao = m & !next;

                    // These are the ao values for the vertices of this quad
                    // Look at voxel.rs const VOXEL, which index corresponds to which vertex
                    for x in 0..CHUNK_SIZE_USIZE {
                        let mut ao_count;
                        // Only AO Check when face should be drawn
                        if front_without_ao & 1u32 << x != 0 {
                            // Front Left Down Corner
                            let mut front_ao = [0u8; 4];
                            let side1 = padded_chunk.is_solid(x as i32, y as i32 - 1, z as i32 + 1);
                            let corner =
                                padded_chunk.is_solid(x as i32 - 1, y as i32 - 1, z as i32 + 1);
                            let side2 = padded_chunk.is_solid(x as i32 - 1, y as i32, z as i32 + 1);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            front_ao[0] = ao_count;

                            // Front Right Down Corner
                            let side1 = padded_chunk.is_solid(x as i32, y as i32 - 1, z as i32 + 1);
                            let corner =
                                padded_chunk.is_solid(x as i32 + 1, y as i32 - 1, z as i32 + 1);
                            let side2 = padded_chunk.is_solid(x as i32 + 1, y as i32, z as i32 + 1);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            front_ao[1] = ao_count;

                            // Front Right Up Corner
                            let side1 = padded_chunk.is_solid(x as i32, y as i32 + 1, z as i32 + 1);
                            let corner =
                                padded_chunk.is_solid(x as i32 + 1, y as i32 + 1, z as i32 + 1);
                            let side2 = padded_chunk.is_solid(x as i32 + 1, y as i32, z as i32 + 1);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            front_ao[2] = ao_count;

                            // Front Left Up Corner
                            let side1 = padded_chunk.is_solid(x as i32, y as i32 + 1, z as i32 + 1);
                            let corner =
                                padded_chunk.is_solid(x as i32 - 1, y as i32 + 1, z as i32 + 1);
                            let side2 = padded_chunk.is_solid(x as i32 - 1, y as i32, z as i32 + 1);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            front_ao[3] = ao_count;

                            let ao_packed = pack_ao(front_ao);
                            if let Some(current) = front_map.get_mut(&ao_packed) {
                                current[z][y] |= 1u32 << x;
                            } else {
                                let mut current = [[0u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE];
                                current[z][y] |= 1u32 << x;
                                front_map.insert(ao_packed, current);
                            }
                        }

                        if back_without_ao & 1u32 << x != 0 {
                            let mut back_ao = [0u8; 4];
                            // Back Left Down Corner
                            let side1 = padded_chunk.is_solid(x as i32, y as i32 - 1, z as i32 - 1);
                            let corner =
                                padded_chunk.is_solid(x as i32 - 1, y as i32 - 1, z as i32 - 1);
                            let side2 = padded_chunk.is_solid(x as i32 - 1, y as i32, z as i32 - 1);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            back_ao[0] = ao_count;

                            // Back Left Up Corner
                            let side1 = padded_chunk.is_solid(x as i32, y as i32 + 1, z as i32 - 1);
                            let corner =
                                padded_chunk.is_solid(x as i32 - 1, y as i32 + 1, z as i32 - 1);
                            let side2 = padded_chunk.is_solid(x as i32 - 1, y as i32, z as i32 - 1);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            back_ao[1] = ao_count;

                            // Back Right Up Corner
                            let side1 = padded_chunk.is_solid(x as i32, y as i32 + 1, z as i32 - 1);
                            let corner =
                                padded_chunk.is_solid(x as i32 + 1, y as i32 + 1, z as i32 - 1);
                            let side2 = padded_chunk.is_solid(x as i32 + 1, y as i32, z as i32 - 1);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            back_ao[2] = ao_count;

                            // Back Right Down Corner
                            let side1 = padded_chunk.is_solid(x as i32, y as i32 - 1, z as i32 - 1);
                            let corner =
                                padded_chunk.is_solid(x as i32 + 1, y as i32 - 1, z as i32 - 1);
                            let side2 = padded_chunk.is_solid(x as i32 + 1, y as i32, z as i32 - 1);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            back_ao[3] = ao_count;

                            let ao_packed = pack_ao(back_ao);
                            if let Some(current) = back_map.get_mut(&ao_packed) {
                                current[z][y] |= 1u32 << x;
                            } else {
                                let mut current = [[0u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE];
                                current[z][y] |= 1u32 << x;
                                back_map.insert(ao_packed, current);
                            }
                        }
                    }
                }
            }
            for chunk_z in 0..CHUNK_SIZE_USIZE {
                for (ao_sig, voxels_by_ao_group) in back_map.iter_mut() {
                    let ao = unpack_ao(*ao_sig);
                    greedy_merge(&mut voxels_by_ao_group[chunk_z], |r, b, w, h| {
                        emit(
                            Facing::Back,
                            b,
                            r as u32,
                            chunk_z as u32,
                            w,
                            h,
                            block_type[block_type_idx].get_color(),
                            ao,
                        );
                    });
                }
                for (ao_sig, voxels_by_ao_group) in front_map.iter_mut() {
                    let ao = unpack_ao(*ao_sig);
                    greedy_merge(&mut voxels_by_ao_group[chunk_z], |r, b, w, h| {
                        emit(
                            Facing::Front,
                            b,
                            r as u32,
                            chunk_z as u32,
                            w,
                            h,
                            block_type[block_type_idx].get_color(),
                            ao,
                        );
                    });
                }
            }
        }

        // X faces: slice = x, rows = z, bits = y
        // voxel(coord) = (slice, bit, row), width spans y, height spans z
        for t in 0..BLOCK_TYPES {
            let mut left_map: HashMap<u8, [[u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE]> =
                HashMap::new();
            let mut right_map: HashMap<u8, [[u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE]> =
                HashMap::new();
            for x in 0..CHUNK_SIZE_USIZE {
                for z in 0..CHUNK_SIZE_USIZE {
                    let m = y_bits_by_block_type[t][x][z];
                    let prev = if x == 0 {
                        chunk_borders.left[z]
                    } else {
                        y_bits_any_solid_block_type[x - 1][z]
                    };
                    let next = if x == CHUNK_SIZE_USIZE - 1 {
                        chunk_borders.right[z]
                    } else {
                        y_bits_any_solid_block_type[x + 1][z]
                    };
                    let left_without_ao = m & !prev;
                    let right_without_ao = m & !next;

                    for y in 0..CHUNK_SIZE {
                        let x_cast = x as i32;
                        let y_cast = y as i32;
                        let z_cast = z as i32;

                        let mut ao_count: u8;
                        if right_without_ao & 1u32 << y != 0 {
                            let mut right_ao = [0u8; 4];
                            // Right Down Front Corner
                            let side1 = padded_chunk.is_solid(x_cast + 1, y_cast - 1, z_cast);
                            let side2 = padded_chunk.is_solid(x_cast + 1, y_cast, z_cast + 1);
                            let corner = padded_chunk.is_solid(x_cast + 1, y_cast - 1, z_cast + 1);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            right_ao[0] = ao_count;
                            // Right Down Back Corner
                            let side1 = padded_chunk.is_solid(x_cast + 1, y_cast - 1, z_cast);
                            let side2 = padded_chunk.is_solid(x_cast + 1, y_cast, z_cast - 1);
                            let corner = padded_chunk.is_solid(x_cast + 1, y_cast - 1, z_cast - 1);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            right_ao[1] = ao_count;
                            // Right Up Back Corner
                            let side1 = padded_chunk.is_solid(x_cast + 1, y_cast + 1, z_cast);
                            let corner = padded_chunk.is_solid(x_cast + 1, y_cast + 1, z_cast - 1);
                            let side2 = padded_chunk.is_solid(x_cast + 1, y_cast, z_cast - 1);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            right_ao[2] = ao_count;
                            // Right Up Front Corner
                            let side1 = padded_chunk.is_solid(x_cast + 1, y_cast + 1, z_cast);
                            let corner = padded_chunk.is_solid(x_cast + 1, y_cast + 1, z_cast + 1);
                            let side2 = padded_chunk.is_solid(x_cast + 1, y_cast, z_cast + 1);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            right_ao[3] = ao_count;

                            let ao_packed = pack_ao(right_ao);
                            if let Some(current) = right_map.get_mut(&ao_packed) {
                                current[x][z] |= 1u32 << y;
                            } else {
                                let mut current = [[0u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE];
                                current[x][z] |= 1u32 << y;
                                right_map.insert(ao_packed, current);
                            }
                        }
                        if left_without_ao & 1u32 << y != 0 {
                            let mut left_ao = [0u8; 4];
                            // Left Down Back Corner
                            let side1 = padded_chunk.is_solid(x_cast - 1, y_cast - 1, z_cast);
                            let corner = padded_chunk.is_solid(x_cast - 1, y_cast - 1, z_cast - 1);
                            let side2 = padded_chunk.is_solid(x_cast - 1, y_cast, z_cast - 1);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            left_ao[0] = ao_count;
                            // Left Down Front Corner
                            let side1 = padded_chunk.is_solid(x_cast - 1, y_cast - 1, z_cast);
                            let corner = padded_chunk.is_solid(x_cast - 1, y_cast - 1, z_cast + 1);
                            let side2 = padded_chunk.is_solid(x_cast - 1, y_cast, z_cast + 1);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            left_ao[1] = ao_count;
                            // Left Up Front Corner
                            let side1 = padded_chunk.is_solid(x_cast - 1, y_cast + 1, z_cast);
                            let corner = padded_chunk.is_solid(x_cast - 1, y_cast + 1, z_cast + 1);
                            let side2 = padded_chunk.is_solid(x_cast - 1, y_cast, z_cast + 1);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            left_ao[2] = ao_count;
                            // Left Up Back Corner
                            let side1 = padded_chunk.is_solid(x_cast - 1, y_cast + 1, z_cast);
                            let corner = padded_chunk.is_solid(x_cast - 1, y_cast + 1, z_cast - 1);
                            let side2 = padded_chunk.is_solid(x_cast - 1, y_cast, z_cast - 1);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            left_ao[3] = ao_count;

                            let ao_packed = pack_ao(left_ao);
                            if let Some(current) = left_map.get_mut(&ao_packed) {
                                current[x][z] |= 1u32 << y;
                            } else {
                                let mut current = [[0u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE];
                                current[x][z] |= 1u32 << y;
                                left_map.insert(ao_packed, current);
                            }
                        }
                    }
                }
            }
            for chunk_x in 0..CHUNK_SIZE_USIZE {
                for (ao_sig, voxels) in left_map.iter_mut() {
                    let ao = unpack_ao(*ao_sig);
                    greedy_merge(&mut voxels[chunk_x], |r, b, w, h| {
                        emit(
                            Facing::Left,
                            chunk_x as u32,
                            b,
                            r as u32,
                            w,
                            h,
                            block_type[t].get_color(),
                            ao,
                        );
                    });
                }
                for (ao_sig, voxels) in right_map.iter_mut() {
                    let ao = unpack_ao(*ao_sig);
                    greedy_merge(&mut voxels[chunk_x], |r, b, w, h| {
                        emit(
                            Facing::Right,
                            chunk_x as u32,
                            b,
                            r as u32,
                            w,
                            h,
                            block_type[t].get_color(),
                            ao,
                        );
                    });
                }
            }
        }

        // Y faces: slice = y, rows = x, bits = z
        // voxel(coord) = (row, slice, bit), width spans z, height spans x
        for t in 0..BLOCK_TYPES {
            let mut up_map: HashMap<u8, [[u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE]> =
                HashMap::new();
            let mut down_map: HashMap<u8, [[u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE]> =
                HashMap::new();
            for y in 0..CHUNK_SIZE_USIZE {
                for x in 0..CHUNK_SIZE_USIZE {
                    let m = z_bits_by_block_type[t][y][x];
                    let prev = if y == 0 {
                        chunk_borders.down[x]
                    } else {
                        z_bits_any_solid_block_type[y - 1][x]
                    };
                    let next = if y == CHUNK_SIZE_USIZE - 1 {
                        chunk_borders.up[x]
                    } else {
                        z_bits_any_solid_block_type[y + 1][x]
                    };
                    let down_without_ao = m & !prev;
                    let up_without_ao = m & !next;

                    for z in 0..CHUNK_SIZE_USIZE {
                        let x_cast = x as i32;
                        let y_cast = y as i32;
                        let z_cast = z as i32;

                        let mut ao_count: u8;

                        if up_without_ao & 1u32 << z != 0 {
                            let mut ao_up = [0u8; 4];
                            // Up Left Back Corner
                            let side1 = padded_chunk.is_solid(x_cast, y_cast + 1, z_cast - 1);
                            let corner = padded_chunk.is_solid(x_cast - 1, y_cast + 1, z_cast - 1);
                            let side2 = padded_chunk.is_solid(x_cast - 1, y_cast + 1, z_cast);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            ao_up[0] = ao_count;
                            // Up Left Front
                            let side1 = padded_chunk.is_solid(x_cast, y_cast + 1, z_cast + 1);
                            let corner = padded_chunk.is_solid(x_cast - 1, y_cast + 1, z_cast + 1);
                            let side2 = padded_chunk.is_solid(x_cast - 1, y_cast + 1, z_cast);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            ao_up[1] = ao_count;
                            // Up Right Front Corner
                            let side1 = padded_chunk.is_solid(x_cast, y_cast + 1, z_cast + 1);
                            let corner = padded_chunk.is_solid(x_cast + 1, y_cast + 1, z_cast + 1);
                            let side2 = padded_chunk.is_solid(x_cast + 1, y_cast + 1, z_cast);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            ao_up[2] = ao_count;
                            // Up Right Back Front
                            let side1 = padded_chunk.is_solid(x_cast, y_cast + 1, z_cast - 1);
                            let corner = padded_chunk.is_solid(x_cast + 1, y_cast + 1, z_cast - 1);
                            let side2 = padded_chunk.is_solid(x_cast + 1, y_cast + 1, z_cast);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            ao_up[3] = ao_count;

                            let ao_packed = pack_ao(ao_up);
                            if let Some(current) = up_map.get_mut(&ao_packed) {
                                current[y][x] |= 1u32 << z;
                            } else {
                                let mut current = [[0u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE];
                                current[y][x] |= 1u32 << z;
                                up_map.insert(ao_packed, current);
                            }
                        }
                        if down_without_ao & 1u32 << z != 0 {
                            let mut ao_down = [0u8; 4];
                            // Down Left Back Corner
                            let side1 = padded_chunk.is_solid(x_cast, y_cast - 1, z_cast - 1);
                            let corner = padded_chunk.is_solid(x_cast - 1, y_cast - 1, z_cast - 1);
                            let side2 = padded_chunk.is_solid(x_cast - 1, y_cast - 1, z_cast);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            ao_down[0] = ao_count;
                            // Down Right Back Front
                            let side1 = padded_chunk.is_solid(x_cast, y_cast - 1, z_cast - 1);
                            let corner = padded_chunk.is_solid(x_cast + 1, y_cast - 1, z_cast - 1);
                            let side2 = padded_chunk.is_solid(x_cast + 1, y_cast - 1, z_cast);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            ao_down[1] = ao_count;
                            // Down Right Front Corner
                            let side1 = padded_chunk.is_solid(x_cast, y_cast - 1, z_cast + 1);
                            let corner = padded_chunk.is_solid(x_cast + 1, y_cast - 1, z_cast + 1);
                            let side2 = padded_chunk.is_solid(x_cast + 1, y_cast - 1, z_cast);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            ao_down[2] = ao_count;
                            // Down Left Front
                            let side1 = padded_chunk.is_solid(x_cast, y_cast - 1, z_cast + 1);
                            let corner = padded_chunk.is_solid(x_cast - 1, y_cast - 1, z_cast + 1);
                            let side2 = padded_chunk.is_solid(x_cast - 1, y_cast - 1, z_cast);
                            ao_count = if side1 && side2 {
                                3
                            } else {
                                side1 as u8 + side2 as u8 + corner as u8
                            };
                            ao_down[3] = ao_count;

                            let ao_packed = pack_ao(ao_down);
                            if let Some(current) = down_map.get_mut(&ao_packed) {
                                current[y][x] |= 1u32 << z;
                            } else {
                                let mut current = [[0u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE];
                                current[y][x] |= 1u32 << z;
                                down_map.insert(ao_packed, current);
                            }
                        }
                    }
                }
            }
            for chunk_y in 0..CHUNK_SIZE_USIZE {
                for (ao_sig, voxels) in up_map.iter_mut() {
                    let ao = unpack_ao(*ao_sig);
                    greedy_merge(&mut voxels[chunk_y], |r, b, w, h| {
                        emit(
                            Facing::Up,
                            r as u32,
                            chunk_y as u32,
                            b,
                            w,
                            h,
                            block_type[t].get_color(),
                            ao,
                        );
                    });
                }
                for (ao_sig, voxels) in down_map.iter_mut() {
                    let ao = unpack_ao(*ao_sig);
                    greedy_merge(&mut voxels[chunk_y], |r, b, w, h| {
                        emit(
                            Facing::Down,
                            r as u32,
                            chunk_y as u32,
                            b,
                            w,
                            h,
                            block_type[t].get_color(),
                            ao,
                        );
                    });
                }
            }
        }

        let after = Instant::now();
        if let Some(sender) = time_channel {
            let _ = sender.send((after - before).as_secs_f64());
        }

        ChunkMesh { vertices, indices }
    }

    pub fn mesh_chunk_greedy_fast(
        chunk: &Chunk,
        chunk_border: &ChunkBorders,
        time_channel: Option<mpsc::Sender<f64>>,
    ) -> Self {
        let before = Instant::now();

        let mut mesh_builder = MeshBuilder::new();
        let padded_chunk = PaddedChunk::from_chunk_and_borders(chunk, chunk_border);

        const BLOCK_TYPES_LEN: usize = 2;
        const BLOCK_TYPES: [VoxelType; 2] = [VoxelType::Dirt, VoxelType::Stone];

        // Occupancy mask for each axis (x, y, z)
        // The axis represents the slice
        // For example occupancy_mask[0] are for the left and right faces where slice=x, row=z bit=y
        // For reference look at const FACING
        let mut occupancy_mask = [[[0u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE]; 3];
        let mut type_mask = [[[[0u32; CHUNK_SIZE_USIZE]; CHUNK_SIZE_USIZE]; 3]; BLOCK_TYPES_LEN];

        // Build the occupancy mask for each axis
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

        for spec in FACES {
            for block_type in 0..BLOCK_TYPES_LEN {
                for slice in 0..CHUNK_SIZE_USIZE {
                    // Slices with the same ao value get grouped together
                    // We use a B-Tree here for deterministic loop later when greedy merging
                    let mut ao_bucket: BTreeMap<u8, [u32; CHUNK_SIZE_USIZE]> = BTreeMap::new();
                    for row in 0..CHUNK_SIZE_USIZE {
                        let mut m = type_mask[block_type][spec.axis as usize][slice][row]
                            & !neighbour_mask(&spec, slice, row, chunk_border, &occupancy_mask);
                        while m != 0 {
                            let bit = m.trailing_zeros() as usize;
                            let pos = calc_pos(&spec, slice, row, bit);
                            let ao = [
                                corner_ao(&padded_chunk, &spec, pos, spec.corners[0]),
                                corner_ao(&padded_chunk, &spec, pos, spec.corners[1]),
                                corner_ao(&padded_chunk, &spec, pos, spec.corners[2]),
                                corner_ao(&padded_chunk, &spec, pos, spec.corners[3]),
                            ];
                            let packed_ao = pack_ao(ao);
                            ao_bucket
                                .entry(packed_ao)
                                .or_insert([0u32; CHUNK_SIZE_USIZE])[row] |= 1u32 << bit;
                            m &= m - 1;
                        }
                    }
                    for (ao_sig, mut mask) in ao_bucket.into_iter() {
                        for rect in greedy_merge_fast(&mut mask).into_iter() {
                            let ao = unpack_ao(ao_sig);
                            let mut pos = calc_pos(&spec, slice, rect.row, rect.bit);
                            pos[0] = pos[0] + chunk.coord[0] * CHUNK_SIZE as i32;
                            pos[1] = pos[1] + chunk.coord[1] * CHUNK_SIZE as i32;
                            pos[2] = pos[2] + chunk.coord[2] * CHUNK_SIZE as i32;
                            let (mut vertices, indices) = Voxel::vertices_side_sized_wo_offset(
                                spec.facing,
                                &WorldPosition {
                                    x: pos[0] as f32,
                                    y: pos[1] as f32,
                                    z: pos[2] as f32,
                                },
                                rect.width,
                                rect.height,
                                ao,
                            );
                            for v in vertices.iter_mut() {
                                v.color = BLOCK_TYPES[block_type].get_color();
                            }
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

#[inline]
fn neighbour_mask(
    spec: &FaceSpec,
    slice: usize,
    row: usize,
    chunk_borders: &ChunkBorders,
    occupancy_mask: &[[[u32; 32]; 32]; 3],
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
            for row_idx in mask_row..mask_row + grow_height {
                mask[row_idx] &= !grow_window;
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
 * Calculate the x,y,z position from spec
 */
#[inline]
fn calc_pos(spec: &FaceSpec, slice: usize, row: usize, bit: usize) -> [i32; 3] {
    let mut ret = [0i32; 3];
    let (axis_row, axis_bit) = spec.axis.get_row_bit();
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
    let (axis_row, axis_bit) = face_spec.axis.get_row_bit();
    let mut base = pos;
    base[axis] += face_spec.facing_sign as i32;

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

pub struct MeshBuilder {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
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

#[derive(Debug, Clone, Copy)]
pub enum Axis {
    X = 0,
    Y = 1,
    Z = 2,
}
impl Axis {
    pub fn get_row_bit(&self) -> (usize, usize) {
        match self {
            Axis::X => (2, 1),
            Axis::Y => (0, 2),
            Axis::Z => (1, 0),
        }
    }
}

struct FaceSpec {
    facing: Facing,
    axis: Axis,
    /// Right, Up, Front is positive, ohter facings are negative
    facing_sign: i32,
    corners: [(i8, i8); 4],
}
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

fn greedy_merge(
    mask: &mut [u32; CHUNK_SIZE as usize],
    mut on_quad: impl FnMut(usize, u32, u32, u32),
) {
    const S: usize = CHUNK_SIZE as usize;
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
            for row_idx in mask_row..mask_row + grow_height {
                mask[row_idx] &= !grow_window;
            }
            on_quad(mask_row, beginning_offset, grow_width, grow_height as u32);
            m &= !grow_window;
        }
    }
}

/**
 * Takes the ao count of a face and packs it into a 8 bit signature.
 * As a ao count for a single corner of the face cannot go above 3, each corner occupies 2 bits
 * | 1| 2| 3| 4|
 * |00|00|00|00|
 */
fn pack_ao(c: [u8; 4]) -> u8 {
    c[0] | c[1] << 2 | c[2] << 4 | c[3] << 6
}

/**
 * Unpacks the given ao signature into the [f32; 4] array of ao values.
 * It first reverses the process of pack_ao. This gives us the indices [0..=3] for the AO_LUT value.
 * With the derived indices the [f32; 4] array is constructed.
 */
fn unpack_ao(sig: u8) -> [f32; 4] {
    [
        AO_LUT[((sig >> 0) & 3) as usize],
        AO_LUT[((sig >> 2) & 3) as usize],
        AO_LUT[((sig >> 4) & 3) as usize],
        AO_LUT[((sig >> 6) & 3) as usize],
    ]
}
