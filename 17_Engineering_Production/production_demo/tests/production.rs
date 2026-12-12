use production_demo::{load_config, parse_port};

#[test]
fn test_parse_port() {
    assert_eq!(parse_port("3000"), Ok(3000));
    assert!(parse_port("0").is_err());
    assert!(parse_port("abc").is_err());
}

#[test]
fn test_load_config_default() {
    let cfg = load_config(None, None).unwrap();
    assert_eq!(cfg.host, "127.0.0.1");
    assert_eq!(cfg.port, 8080);
}

#[test]
fn test_load_config_env() {
    let cfg = load_config(Some("0.0.0.0"), Some("9090")).unwrap();
    assert_eq!(cfg.host, "0.0.0.0");
    assert_eq!(cfg.port, 9090);
}
