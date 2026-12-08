use concurrency::{hitung_persegi_panjang, hitung_semua};

#[test]
fn luas_persegi() {
    assert_eq!(hitung_persegi_panjang(4, 3), 12);
}

#[test]
fn hitung_semua_dari_thread() {
    assert_eq!(hitung_semua(&[2, 3]), vec![4, 9]);
}
