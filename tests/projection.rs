use cgmath::{Deg, Matrix4, Vector4};

use voxel_terrain_generator::camera::{OPENGL_TO_WGPU_MATRIX, Projection};

/// NDC depth of a view-space point on the camera axis at view distance `x`.
/// The camera looks down -Z (right-handed view space), so view z = -x.
fn ndc_depth(proj: &Projection, x: f32) -> f32 {
    let clip = proj.calc_matrix() * Vector4::new(0.0, 0.0, -x, 1.0);
    clip.z / clip.w
}

#[test]
fn reversed_z_depth_is_one_at_the_near_plane() {
    let proj = Projection::new(1920, 1080, Deg(45.0), 0.1, 5000.0);

    assert!(
        (ndc_depth(&proj, 0.1) - 1.0).abs() < 1e-5,
        "near plane should map to depth 1.0"
    );
}

#[test]
fn reversed_z_depth_is_zero_at_the_far_plane() {
    let proj = Projection::new(1920, 1080, Deg(45.0), 0.1, 5000.0);

    assert!(
        ndc_depth(&proj, 5000.0).abs() < 1e-6,
        "far plane should map to depth 0.0"
    );
}

#[test]
fn reversed_z_depth_is_strictly_decreasing() {
    let proj = Projection::new(1920, 1080, Deg(45.0), 0.1, 5000.0);

    let mut prev = 2.0f32;
    for x in [0.1, 0.5, 1.0, 10.0, 100.0, 1000.0, 4000.0] {
        let d = ndc_depth(&proj, x);
        assert!(
            d < prev,
            "depth at view distance {x} must be smaller than the depth of \
             the plane in front of it, got {d} >= {prev}"
        );
        prev = d;
    }
}

/// The x/y projection (FOV/aspect) must be unchanged by the switch to
/// reversed-Z: only the depth mapping may differ.
#[test]
fn x_y_scale_matches_the_non_reversed_projection() {
    let proj = Projection::new(1920, 1080, Deg(45.0), 0.1, 5000.0);

    let reversed = proj.calc_matrix();
    let non_reversed: Matrix4<f32> =
        OPENGL_TO_WGPU_MATRIX * cgmath::perspective(Deg(45.0), 1920.0 / 1080.0, 0.1, 5000.0);

    for x in [0.5, 1.0, 20.0, 4200.0] {
        let view_point = Vector4::new(3.5, -7.25, -x, 1.0);

        for (point, projected) in [
            (reversed * view_point, non_reversed * view_point),
            (
                reversed * Vector4::new(-2.0, 9.0, -x, 1.0),
                non_reversed * Vector4::new(-2.0, 9.0, -x, 1.0),
            ),
        ] {
            let reversed_x = point.x / point.w;
            let reversed_y = point.y / point.w;
            let non_reversed_x = projected.x / projected.w;
            let non_reversed_y = projected.y / projected.w;

            assert!(
                (reversed_x - non_reversed_x).abs() < 1e-5,
                "x screen position differs between projections"
            );
            assert!(
                (reversed_y - non_reversed_y).abs() < 1e-5,
                "y screen position differs between projections"
            );
        }
    }
}
