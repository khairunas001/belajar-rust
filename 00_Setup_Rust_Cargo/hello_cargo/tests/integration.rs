// Integration test: berada di folder `tests/`, jadi hanya bisa memakai API
// publik crate (seperti pemakai luar). Jalankan dengan `cargo test`.
use hello_cargo::{sapa, tambah};

#[test]
fn sapa_bisa_dipanggil_dari_luar_crate() {
    assert_eq!(sapa("Rust"), "Halo, Rust!");
}

#[test]
fn tambah_dengan_nol_tidak_mengubah_nilai() {
    for i in -100..=100 {
        assert_eq!(tambah(i, 0), i);
    }
}
