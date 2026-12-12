#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

/// Builder: host wajib, port default 8080.
#[derive(Debug, Default)]
pub struct ConfigBuilder {
    host: Option<String>,
    port: Option<u16>,
}

impl ConfigBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn host(mut self, host: &str) -> Self {
        self.host = Some(host.to_string());
        self
    }

    pub fn port(mut self, port: u16) -> Self {
        self.port = Some(port);
        self
    }

    pub fn build(self) -> Result<Config, String> {
        let host = self.host.ok_or("host wajib diisi")?;
        Ok(Config {
            host,
            port: self.port.unwrap_or(8080),
        })
    }
}

/// Trait object: polymorphism runtime.
pub trait Render {
    fn render(&self) -> String;
}

pub struct Halo;
impl Render for Halo {
    fn render(&self) -> String {
        "halo".to_string()
    }
}

pub struct Angka(pub i32);
impl Render for Angka {
    fn render(&self) -> String {
        self.0.to_string()
    }
}

pub fn render_all(items: &[Box<dyn Render>]) -> Vec<String> {
    items.iter().map(|i| i.render()).collect()
}

/// Newtype: tipe lebih jelas dari sekadar f64.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meter(pub f64);

impl Meter {
    pub fn to_cm(self) -> f64 {
        self.0 * 100.0
    }
}
