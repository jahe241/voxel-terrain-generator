use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use noise::Perlin;
use std::hint::black_box;

use voxel_terrain_generator::world::chunk::{CHUNK_VOXEL_COUNT, Chunk};
use voxel_terrain_generator::world::terrain_builders::TerrainPerlinBuilder;

const SEED: u32 = 420;

fn generation_benchmarks(c: &mut Criterion) {
    let noise = Perlin::new(SEED);
    let fast_noise = TerrainPerlinBuilder::build_fast_noise();
    let mut group = c.benchmark_group("generation");
    group.throughput(Throughput::Elements(CHUNK_VOXEL_COUNT as u64));
    for (name, coord) in [
        ("surface", [0, 0, 0]),
        ("underground", [0, -1, 0]),
        ("sky", [0, 1, 0]),
    ] {
        group.bench_function(BenchmarkId::new("perlin", name), |b| {
            b.iter(|| {
                black_box(TerrainPerlinBuilder::build_chunk(
                    noise.clone(),
                    coord,
                    None,
                ))
            })
        });
        group.bench_function(BenchmarkId::new("fast_perlin", name), |b| {
            b.iter(|| {
                black_box(TerrainPerlinBuilder::build_chunk_fast(
                    &fast_noise,
                    coord,
                    None,
                ))
            })
        });
        group.bench_function(BenchmarkId::new("fast_perlin_interpolated", name), |b| {
            b.iter(|| {
                black_box(TerrainPerlinBuilder::build_chunk_faster(
                    &fast_noise,
                    coord,
                    None,
                ))
            })
        });
    }
    group.bench_function("flat", |b| b.iter(|| black_box(Chunk::new_flat())));
    group.finish();
}

criterion_group!(benches, generation_benchmarks);
criterion_main!(benches);
