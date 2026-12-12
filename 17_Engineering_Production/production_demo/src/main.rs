use production_demo::load_config;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let host = std::env::var("APP_HOST").ok();
    let port = std::env::var("APP_PORT").ok();

    let config = load_config(host.as_deref(), port.as_deref())?;
    println!("server siap di {}:{}", config.host, config.port);
    Ok(())
}
