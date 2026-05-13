fn main() -> Result<(), String> {

    // This will fail without installing SDL
    let _context = sdl2::init();

    println!("Hello, world!");

    Ok(())
}
