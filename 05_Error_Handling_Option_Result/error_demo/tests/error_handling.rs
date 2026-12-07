use error_demo::{cari_genap, hitung_rata_rata, parse_umur};

#[test]
fn option_none_when_missing() {
    assert_eq!(cari_genap(&[1, 3]), None);
}

#[test]
fn parse_umur_rejects_bad_input() {
    assert!(parse_umur("-1").is_err());
}

#[test]
fn average_propagates_error() {
    assert!(hitung_rata_rata("x", "2").is_err());
}
