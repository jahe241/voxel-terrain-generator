fn main() {


    let res = voxel_terrain_generator::run();
    if let Err(e) = res {
        log::error!("Error occured {}", e.to_string())
    }
}
