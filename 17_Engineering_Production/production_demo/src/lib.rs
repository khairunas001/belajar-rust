#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
}

pub fn parse_port(input: &str) -> Result<u16, String> {
    let port: u16 = input
        .trim()
        .parse()
        .map_err(|_| format!("port tidak valid: '{input}'"))?;
    if port == 0 {
        return Err("port tidak boleh 0".to_string());
    }
    Ok(port)
}

pub fn load_config(host: Option<&str>, port: Option<&str>) -> Result<AppConfig, String> {
    let host = host.unwrap_or("127.0.0.1").to_string();
    let port = match port {
        Some(p) => parse_port(p)?,
        None => 8080,
    };
    Ok(AppConfig { host, port })
}
