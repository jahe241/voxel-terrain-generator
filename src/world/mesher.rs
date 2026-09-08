use std::{sync::mpsc, time::Instant};

use crate::{
    voxel::{Facing, INDICES, VERTICES, Vertex, Voxel, VoxelType, WorldPosition},
    world::chunk::{CHUNK_SIZE, Chunk, ChunkBorders},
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

    pub fn mesh_chunk_greedy(chunk: &Chunk, chunk_borders: ChunkBorders, time_channel: Option<mpsc::Sender<f64>>) -> Self {
        let before = Instant::now();
        let mut vertices: Vec<Vertex> = Vec::new();
        let mut indices: Vec<u32> = Vec::new();
        const S: usize = CHUNK_SIZE as usize;
        const LAYERS: usize = 2;
        let layer_type = [VoxelType::Dirt, VoxelType::Stone];

        let mut x_bits = [[[0u32; S]; S]; LAYERS]; // [t][z][y], bit = x  (for Z faces)
        let mut y_bits = [[[0u32; S]; S]; LAYERS]; // [t][x][z], bit = y  (for X faces)
        let mut z_bits = [[[0u32; S]; S]; LAYERS]; // [t][y][x], bit = z  (for Y faces)
        let mut any_x = [[0u32; S]; S]; // [z][y], bit = x
        let mut any_y = [[0u32; S]; S]; // [x][z], bit = y
        let mut any_z = [[0u32; S]; S]; // [y][x], bit = z

        for z in 0..CHUNK_SIZE {
            for y in 0..CHUNK_SIZE {
                for x in 0..CHUNK_SIZE {
                    let vt = chunk.get(x, y, z);
                    if vt.is_solid() {
                        let t = solid_layer(vt).expect("solid type must map to a mask layer");
                        x_bits[t][z as usize][y as usize] |= 1 << x;
                        y_bits[t][x as usize][z as usize] |= 1 << y;
                        z_bits[t][y as usize][x as usize] |= 1 << z;
                        any_x[z as usize][y as usize] |= 1 << x;
                        any_y[x as usize][z as usize] |= 1 << y;
                        any_z[y as usize][x as usize] |= 1 << z;
                    }
                }
            }
        }
        let mut emit = |face: Facing, x: u32, y: u32, z: u32, w: u32, h: u32, color: [f32; 3]| {
            let world_position: WorldPosition = (
                (x as i32 + chunk.coord[0] * CHUNK_SIZE as i32) as f32,
                (y as i32 + chunk.coord[1] * CHUNK_SIZE as i32) as f32,
                (z as i32 + chunk.coord[2] * CHUNK_SIZE as i32) as f32,
            )
                .into();
            let (mut face_vertices, face_indices) =
                Voxel::vertices_side_sized(face, &world_position, w, h, vertices.len() as u32);
            for v in face_vertices.iter_mut() {
                v.color = color;
            }
            vertices.extend(face_vertices);
            indices.extend(face_indices);
        };
        // Z faces: slice = z, rows = y, bits = x
        // voxel(coord) = (bit, row, slice), width spans x, height spans y
        for t in 0..LAYERS {
            let mut back = [[0u32; S]; S];
            let mut front = [[0u32; S]; S];
            for z in 0..S {
                for y in 0..S {
                    let m = x_bits[t][z][y];
                    let prev = if z == 0 {
                        chunk_borders.back[y]
                    } else {
                        any_x[z - 1][y]
                    };
                    let next = if z == S - 1 {
                        chunk_borders.front[y]
                    } else {
                        any_x[z + 1][y]
                    };
                    back[z][y] = m & !prev;
                    front[z][y] = m & !next;
                }
            }
            for s in 0..S {
                greedy_merge(&mut back[s], |r, b, w, h| {
                    emit(
                        Facing::Back,
                        b,
                        r as u32,
                        s as u32,
                        w,
                        h,
                        layer_type[t].get_color(),
                    );
                });
                greedy_merge(&mut front[s], |r, b, w, h| {
                    emit(
                        Facing::Front,
                        b,
                        r as u32,
                        s as u32,
                        w,
                        h,
                        layer_type[t].get_color(),
                    );
                });
            }
        }

        // X faces: slice = x, rows = z, bits = y
        // voxel(coord) = (slice, bit, row), width spans y, height spans z
        for t in 0..LAYERS {
            let mut left = [[0u32; S]; S];
            let mut right = [[0u32; S]; S];
            for x in 0..S {
                for z in 0..S {
                    let m = y_bits[t][x][z];
                    let prev = if x == 0 {
                        chunk_borders.left[z]
                    } else {
                        any_y[x - 1][z]
                    };
                    let next = if x == S - 1 {
                        chunk_borders.right[z]
                    } else {
                        any_y[x + 1][z]
                    };
                    left[x][z] = m & !prev;
                    right[x][z] = m & !next;
                }
            }
            for s in 0..S {
                greedy_merge(&mut left[s], |r, b, w, h| {
                    emit(
                        Facing::Left,
                        s as u32,
                        b,
                        r as u32,
                        w,
                        h,
                        layer_type[t].get_color(),
                    );
                });
                greedy_merge(&mut right[s], |r, b, w, h| {
                    emit(
                        Facing::Right,
                        s as u32,
                        b,
                        r as u32,
                        w,
                        h,
                        layer_type[t].get_color(),
                    );
                });
            }
        }

        // Y faces: slice = y, rows = x, bits = z
        // voxel(coord) = (row, slice, bit), width spans z, height spans x
        for t in 0..LAYERS {
            let mut up = [[0u32; S]; S];
            let mut down = [[0u32; S]; S];
            for y in 0..S {
                for x in 0..S {
                    let m = z_bits[t][y][x];
                    let prev = if y == 0 {
                        chunk_borders.down[x]
                    } else {
                        any_z[y - 1][x]
                    };
                    let next = if y == S - 1 {
                        chunk_borders.up[x]
                    } else {
                        any_z[y + 1][x]
                    };
                    down[y][x] = m & !prev;
                    up[y][x] = m & !next;
                }
            }
            for s in 0..S {
                greedy_merge(&mut up[s], |r, b, w, h| {
                    emit(
                        Facing::Up,
                        r as u32,
                        s as u32,
                        b,
                        w,
                        h,
                        layer_type[t].get_color(),
                    );
                });
                greedy_merge(&mut down[s], |r, b, w, h| {
                    emit(
                        Facing::Down,
                        r as u32,
                        s as u32,
                        b,
                        w,
                        h,
                        layer_type[t].get_color(),
                    );
                });
            }
        }

        let after = Instant::now();
        if let Some(sender) = time_channel {
            sender.send((after - before).as_secs_f64());
        }

        ChunkMesh { vertices, indices }
    }
}

fn solid_layer(vt: VoxelType) -> Option<usize> {
    match vt {
        VoxelType::Dirt => Some(0),
        VoxelType::Stone => Some(1),
        VoxelType::Air => None,
    }
}

fn greedy_merge(
    mask: &mut [u32; CHUNK_SIZE as usize],
    mut on_quad: impl FnMut(usize, u32, u32, u32),
) {
    const S: usize = CHUNK_SIZE as usize;
    for r in 0..S {
        let mut m = mask[r];
        while m != 0 {
            let b = m.trailing_zeros();
            let w = (m >> b).trailing_ones();

            let window = if w == 32 {
                u32::MAX
            } else {
                ((1u32 << w) - 1) << b
            };
            let mut h = 1usize;

            while r + h < S && (mask[r + h] & window) == window {
                h += 1;
            }
            for rr in r..r + h {
                mask[rr] &= !window;
            }
            on_quad(r, b, w, h as u32);
            m &= !window;
        }
    }
}
