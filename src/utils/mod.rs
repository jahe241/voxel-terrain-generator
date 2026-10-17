pub mod interpolation;

pub fn vec_distance_3d_euclidean(a: [i32; 3], b: [i32; 3]) -> f32 {
    let distance_vec = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    distance_vec[0].pow(2) as f32 + distance_vec[1].pow(2) as f32 + distance_vec[2].pow(2) as f32
}

pub fn vec_distance_2d_non_euclidean(a: [i32; 3], b: [i32; 3]) -> u32 {
    let distance_vec = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    distance_vec[0].pow(2) as u32 + distance_vec[2].pow(2) as u32
}
