use testing_demo::{ganjil_genap, tambah};

#[test]
fn integrasi_tambah() {
    assert_eq!(tambah(10, 20), 30);
}

#[test]
#[should_panic(expected = "satu")]
fn ganjil_genap_ganjil() {
    assert_eq!(ganjil_genap(1), "satu");
}
