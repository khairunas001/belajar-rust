//! Latihan 1 — jalankan dengan: `cargo run --bin latihan_1`
//!
//! Tujuan latihan:
//! 1. Merasakan alur edit -> `cargo run` -> lihat output.
//! 2. Latihan `println!` dengan variabel dan format placeholder.
//! 3. Membaca error compiler pertama (kalau ada).
//!
//! Solusi ada di `src/bin/solusi_1.rs` — coba sendiri dulu sebelum melihat.

fn main() {
    // TODO 1: ganti "Nama Kamu" dengan namamu sendiri.
    let nama = "Nama Kamu";

    // TODO 2: ganti 0 dengan umurmu (tipe u16).
    let umur: u16 = 0;

    // TODO 3: hitung tahun lahir (asumsi tahun ini 2026).
    // Petunjuk: `umur` bertipe u16, jadi hasilnya juga u16.
    let tahun_lahir: u16 = 0;

    println!("Nama        : {nama}");
    println!("Umur        : {umur} tahun");
    println!("Tahun lahir : {tahun_lahir}");

    // TODO 4 (bonus): cetak OS yang sedang dipakai.
    // Petunjuk: std::env::consts::OS bernilai "windows", "linux", atau "macos".
    // println!("OS          : {}", ...);

    // TODO 5 (bonus): cetak versi Rust yang dipakai untuk build.
    // Petunjuk: `rustc --version` di terminal, atau coba cari tahu kenapa
    // `std::env::var("RUSTC")` tidak selalu ada saat runtime.
}
