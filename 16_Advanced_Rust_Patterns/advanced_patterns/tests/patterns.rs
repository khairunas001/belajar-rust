use advanced_patterns::{Angka, ConfigBuilder, Meter};

#[test]
fn test_builder_default_port() {
    let cfg = ConfigBuilder::new().host("localhost").build().unwrap();
    assert_eq!(cfg.port, 8080);
}

#[test]
fn test_builder_wajib_host() {
    assert!(ConfigBuilder::new().build().is_err());
}

#[test]
fn test_trait_object() {
    let items: Vec<Box<dyn advanced_patterns::Render>> =
        vec![Box::new(Angka(7))];
    assert_eq!(advanced_patterns::render_all(&items), vec!["7"]);
}

#[test]
fn test_newtype_meter() {
    assert_eq!(Meter(1.0).to_cm(), 100.0);
}
