use crate::{
    voxel::{INDICES, VERTICES, Vertex, Voxel, VoxelFace, WorldPosition},
    world::chunk::{CHUNK_SIZE, Chunk},
};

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
                                VoxelFace::Back,
                                &world_position,
                                vertices.len() as u32 + voxel_vertices.len() as u32,
                            );
                            voxel_vertices.extend(face_vertices);
                            voxel_indices.extend(face_indices);
                        }
                        if !occupied_front {
                            let (face_vertices, face_indices) = Voxel::vertices_side(
                                VoxelFace::Front,
                                &world_position,
                                vertices.len() as u32 + voxel_vertices.len() as u32,
                            );
                            voxel_vertices.extend(face_vertices);
                            voxel_indices.extend(face_indices);
                        }
                        if !occupied_up {
                            let (face_veritces, face_indices) = Voxel::vertices_side(
                                VoxelFace::Up,
                                &world_position,
                                vertices.len() as u32 + voxel_vertices.len() as u32,
                            );
                            voxel_vertices.extend(face_veritces);
                            voxel_indices.extend(face_indices);
                        }
                        if !occupied_down {
                            let (face_vertices, face_indices) = Voxel::vertices_side(
                                VoxelFace::Down,
                                &world_position,
                                vertices.len() as u32 + voxel_vertices.len() as u32,
                            );
                            voxel_vertices.extend(face_vertices);
                            voxel_indices.extend(face_indices);
                        }
                        if !occupied_right {
                            let (face_vertices, face_indices) = Voxel::vertices_side(
                                VoxelFace::Right,
                                &world_position,
                                vertices.len() as u32 + voxel_vertices.len() as u32,
                            );
                            voxel_vertices.extend(face_vertices);
                            voxel_indices.extend(face_indices);
                        }
                        if !occupied_left {
                            let (face_vertices, face_indices) = Voxel::vertices_side(
                                VoxelFace::Left,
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

        let mut emit = |face: VoxelFace, x: u32, y: u32, z: u32| {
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
                    emit(VoxelFace::Back, x as u32, y as u32, z);
                    back &= back - 1;
                }
                let mut front = m & !(m >> 1);
                while front != 0 {
                    let z = front.trailing_zeros();
                    emit(VoxelFace::Front, x as u32, y as u32, z);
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
                    emit(VoxelFace::Down, x as u32, y, z as u32);
                    down &= down - 1;
                }
                let mut up = m & !(m >> 1);
                while up != 0 {
                    let y = up.trailing_zeros();
                    emit(VoxelFace::Up, x as u32, y, z as u32);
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
                    emit(VoxelFace::Left, x, y as u32, z as u32);
                    left &= left - 1;
                }
                let mut right = m & !(m >> 1);
                while right != 0 {
                    let x = right.trailing_zeros();
                    emit(VoxelFace::Right, x, y as u32, z as u32);
                    right &= right - 1;
                }
            }
        }
        ChunkMesh { vertices, indices }
    }
}
