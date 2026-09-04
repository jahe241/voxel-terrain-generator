use crate::{
    voxel::{INDICES, VERTICES, Vertex, Voxel, VoxelFace, VoxelType, WorldPosition}, world::chunk::{CHUNK_SIZE, Chunk},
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
}
