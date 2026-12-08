use unsafe_ffi::{hitung_ffi, hitung_persegi};

fn main() {
    println!("hitung_persegi(4) = {}", hitung_persegi(4));
    // Fungsi di luar crate Rust bisa dipanggil lewat FFI.
    println!("hitung_ffi(5) = {}", hitung_ffi(5));
}
