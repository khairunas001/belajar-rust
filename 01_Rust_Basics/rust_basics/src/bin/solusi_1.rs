//! Solusi Latihan 1 — `cargo run --bin solusi_1`

fn main() {
    // (a) Cara 1: `mut` (nilai boleh berubah, tipe tetap).
    let mut stok = 10;
    stok -= 3;
    println!("cara mut       : stok = {stok}");

    // (a) Cara 2: shadowing (nama sama, variabel baru).
    let stok = 10;
    let stok = stok - 3;
    println!("cara shadowing : stok = {stok}");

    // (b) Shadowing untuk mengubah tipe &str -> i32.
    let angka_teks = "21";
    let angka: i32 = angka_teks.parse().unwrap();
    println!("{angka_teks} x 2 = {}", angka * 2);

    // (c) Anotasi tipe.
    let suhu: f64 = 36.5;
    let jumlah_penduduk: u64 = 278_000_000;
    let aktif: bool = true;
    let inisial: char = 'K';
    println!("suhu={suhu} penduduk={jumlah_penduduk} aktif={aktif} inisial={inisial}");

    // (d) Overflow: di debug `255u8 + 1` panic; versi eksplisit ini aman.
    let maksimal: u8 = 255;
    let lewat_batas = maksimal.wrapping_add(1); // 0
    println!("255 + 1 (wrapping) = {lewat_batas}");

    // (e) Ukuran tipe.
    println!("size_of i32 = {}", std::mem::size_of::<i32>());
    println!("size_of u8  = {}", std::mem::size_of::<u8>());
    println!("size_of f64 = {}", std::mem::size_of::<f64>());
    println!("size_of char= {}", std::mem::size_of::<char>());
}
