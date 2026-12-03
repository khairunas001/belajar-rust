//! Solusi Latihan 1 — `cargo run --bin solusi_1`

fn main() {
    let nama = "Khair";
    let umur: u16 = 30;
    let tahun_lahir: u16 = 2026 - umur;

    println!("Nama        : {nama}");
    println!("Umur        : {umur} tahun");
    println!("Tahun lahir : {tahun_lahir}");
    println!("OS          : {}", std::env::consts::OS);
    println!("Arch        : {}", std::env::consts::ARCH);
}
