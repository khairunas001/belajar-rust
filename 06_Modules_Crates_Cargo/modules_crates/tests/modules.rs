use modules_crates::shapes;

#[test]
fn luas_segitiga_dan_keliling() {
    assert!((shapes::luas_segitiga(6.0, 4.0) - 12.0).abs() < 1e-9);
    assert_eq!(shapes::keliling_persegi(5.0), 20.0);
}
