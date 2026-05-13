fn main() -> Result<(), String> {

    // ? means it might fail and only retun success type
    let sdl_context = sdl2::init()?;

    let video_subsystem = sdl_context.video()?;

    // .expect returns success type but panics if there is an error.
    let _window = video_subsystem.window("Rust!", 800, 600)
        .position_centered()
        .build()
        .expect("failed to build window");

    println!("Everything worked!");

    return Ok(());
}
