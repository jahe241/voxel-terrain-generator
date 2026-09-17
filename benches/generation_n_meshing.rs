use std::hint::black_box;
use std::sync::mpsc;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use noise::Perlin;

use voxel_terrain_generator::ui::UICommand;
use voxel_terrain_generator::voxel::VoxelType;
use voxel_terrain_generator::world::chunk::{CHUNK_VOXEL_COUNT, Chunk, ChunkBorders};
use voxel_terrain_generator::world::mesher::ChunkMesh;
use voxel_terrain_generator::world::terrain_builders::TerrainPerlinBuilder;
use voxel_terrain_generator::world::world::{ChunkState, World};

const SEED: u32 = 420;

fn make_borders(center: &Chunk) -> ChunkBorders {
    let (sender, _receiver) = mpsc::channel::<UICommand>();
    let mut world = World::new(sender);
    for x in -1..=1i32 {
        for y in -1..=1i32 {
            for z in -1..=1i32 {
                let mut neighbor = center.clone();
                neighbor.coord = [x, y, z];
                world
                    .chunks
                    .insert(neighbor.coord, ChunkState::Generated(neighbor));
            }
        }
    }
    world.get_chunk_borders(&[0, 0, 0])
}

fn make_scenarios() -> Vec<(&'static str, Chunk)> {
    let noise = TerrainPerlinBuilder::build_fast_noise();
    let perlin = TerrainPerlinBuilder::build_chunk_fast(&noise, [0, 0, 0], None);
    vec![
        ("perlin", perlin),
        ("flat", Chunk::new_flat()),
        (
            "solid",
            Chunk::new(
                Box::new([VoxelType::Stone; CHUNK_VOXEL_COUNT as usize]),
                [0, 0, 0],
                false,
            ),
        ),
        (
            "empty",
            Chunk::new(
                Box::new([VoxelType::Air; CHUNK_VOXEL_COUNT as usize]),
                [0, 0, 0],
                true,
            ),
        ),
    ]
}

fn generation_benchmarks(c: &mut Criterion) {
    let noise = Perlin::new(SEED);
    let mut group = c.benchmark_group("generation");
    group.throughput(Throughput::Elements(CHUNK_VOXEL_COUNT as u64));
    for (name, coord) in [
        ("surface", [0, 0, 0]),
        ("underground", [0, -1, 0]),
        ("sky", [0, 1, 0]),
    ] {
        group.bench_function(BenchmarkId::new("perlin", name), |b| {
            b.iter(|| TerrainPerlinBuilder::build_chunk(noise.clone(), coord, None))
        });
    }
    group.finish();
}

fn meshing_benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group("meshing");
    group.throughput(Throughput::Elements(CHUNK_VOXEL_COUNT as u64));

    for (name, chunk) in make_scenarios() {
        let borders = make_borders(&chunk);

        group.bench_with_input(BenchmarkId::new("naive", name), &chunk, |b, chunk| {
            b.iter(|| black_box(ChunkMesh::mesh_chunk(chunk)))
        });
        group.bench_with_input(
            BenchmarkId::new("face_culling", name),
            &chunk,
            |b, chunk| b.iter(|| black_box(ChunkMesh::mesh_chunk_face_culling(chunk))),
        );
        group.bench_with_input(
            BenchmarkId::new("binary_face_culling", name),
            &chunk,
            |b, chunk| b.iter(|| black_box(ChunkMesh::mesh_chunk_binary_face_culling(chunk))),
        );
        group.bench_with_input(BenchmarkId::new("greedy", name), &chunk, |b, chunk| {
            b.iter(|| black_box(ChunkMesh::mesh_chunk_greedy_fast(chunk, &borders, None)))
        });
    }
    group.finish();
}

criterion_group!(benches, generation_benchmarks, meshing_benchmarks);
criterion_main!(benches);
