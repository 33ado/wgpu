use wgpu_practice::run;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    let _ = run();

    Ok(())
}
