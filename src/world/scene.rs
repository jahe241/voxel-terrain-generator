use crate::voxel::{INDICES, Vertex, Voxel, WorldPosition};

pub struct Scene {
    pub voxels: Vec<Voxel>,
}

impl Default for Scene {
    fn default() -> Self {
        let voxels = vec![
            Voxel::new(
                WorldPosition {
                    x: 15f32,
                    y: 1f32,
                    z: 3f32,
                },
                crate::voxel::VoxelType::DIRT,
            ),
            Voxel::new(
                WorldPosition {
                    x: 0f32,
                    y: 0f32,
                    z: 0f32,
                },
                crate::voxel::VoxelType::DIRT,
            ),
            Voxel::new(
                WorldPosition {
                    x: 0f32,
                    y: 1f32,
                    z: 0f32,
                },
                crate::voxel::VoxelType::DIRT,
            ),
        ];
        Self { voxels: voxels }
    }
}

impl Scene {
    pub fn get_vertices(&self) -> Vec<Vertex> {
        let mut ret: Vec<Vertex> = Vec::new();
        for voxel in self.voxels.iter() {
            let mut vertices = voxel.calc_vertices();
            ret.append(&mut vertices);
        }
        ret
    }

    pub fn get_indices(&self) -> Vec<u16> {
        let mut ret: Vec<u16> = Vec::new();
        for (i, _v) in self.voxels.iter().enumerate() {
            let base = (i * 24) as u16;
            ret.extend(INDICES.iter().map(|e| e + base));
        }
        ret
    }

    pub fn add_voxel(&mut self, voxel: Voxel) {
        self.voxels.push(voxel);
    }
}
