use crate::world::terrain_builders::INTERPOLATION_SQUARE_SIZE;

#[allow(dead_code, unused_variables)]
pub fn bilinear_interpolation(
    q11: f32,
    q12: f32,
    q21: f32,
    q22: f32,
) -> [f32; INTERPOLATION_SQUARE_SIZE * INTERPOLATION_SQUARE_SIZE] {
    let mut out = [0f32; INTERPOLATION_SQUARE_SIZE * INTERPOLATION_SQUARE_SIZE];

    out[0] = q11;
    out[INTERPOLATION_SQUARE_SIZE - 1] = q21;
    out[INTERPOLATION_SQUARE_SIZE * INTERPOLATION_SQUARE_SIZE - INTERPOLATION_SQUARE_SIZE] = q12;
    out[INTERPOLATION_SQUARE_SIZE * INTERPOLATION_SQUARE_SIZE - 1] = q22;

    const EDGE: usize = INTERPOLATION_SQUARE_SIZE - 1;

    for x in 0..INTERPOLATION_SQUARE_SIZE {
        let left_contribute_factor = (EDGE - x) as f32 / (EDGE) as f32;
        let right_contrib_factor = x as f32 / EDGE as f32;

        let top_interpolation = left_contribute_factor * q11 + right_contrib_factor * q21;
        let bot_interpolation = left_contribute_factor * q12 + right_contrib_factor * q22;
        for y in 0..INTERPOLATION_SQUARE_SIZE {
            // If we are at the edge we can skip as these will be the perlin values
            if x == 0 && y == 0
                || x == 0 && y == EDGE
                || x == EDGE && y == 0
                || x == EDGE && y == EDGE
            {
                continue;
            }
            let out_index = y * INTERPOLATION_SQUARE_SIZE + x;

            let top_contribute_factor = (EDGE - y) as f32 / (EDGE) as f32;
            let bot_contribute_factor = (y) as f32 / (EDGE) as f32;

            out[out_index] = top_contribute_factor * top_interpolation
                + bot_contribute_factor * bot_interpolation;
        }
    }
    out
}
