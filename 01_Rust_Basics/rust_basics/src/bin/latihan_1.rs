//! Latihan 1 — variabel, mutability, shadowing, tipe
//! Jalankan: `cargo run --bin latihan_1`
//!
//! Solusi: `src/bin/solusi_1.rs`

fn main() {
    // ---------------------------------------------------------------
    // (a) Baris di bawah ini TIDAK akan compile.
    //     Buka komentarnya, jalankan `cargo check --bin latihan_1`,
    //     baca error E0384, lalu perbaiki dengan DUA cara berbeda:
    //       1) tambahkan `mut`
    //       2) pakai shadowing (`let stok = ...;`)
    // ---------------------------------------------------------------
    let mut stok = 10;
    stok -= 3;
    println!("cara mut       : stok = {stok}");
    // let stok = 10;
    // stok = stok - 3;

    let stok_awal = 10;
    let stok_akhir = stok_awal - 3; // cara aman tanpa `mut`
    println!("stok: {stok_awal} -> {stok_akhir}");

    // ---------------------------------------------------------------
    // (b) Lengkapi: ubah `angka_teks` (&str) menjadi angka, kalikan 2,
    //     lalu cetak. Gunakan shadowing, bukan `mut`.
    //     Petunjuk: `teks.parse::<i32>()` menghasilkan Result;
    //     `.unwrap()` dipakai dulu di sini (dibahas tuntas di Fase 5).
    // ---------------------------------------------------------------
    let angka_teks = "21";
    let angka: i32 = angka_teks.parse().unwrap();
    println!("{angka_teks} x 2 = {}", angka * 2);

    // ---------------------------------------------------------------
    // (c) Beri anotasi tipe yang tepat supaya baris-baris ini compile
    //     dan nilainya masuk akal. Ganti `??` dengan tipe konkret.
    // ---------------------------------------------------------------
    let suhu: f64 = 36.5;
    let jumlah_penduduk: u64 = 278_000_000;
    let aktif: bool = true;
    let inisial: char = 'K';
    println!("suhu={suhu} penduduk={jumlah_penduduk} aktif={aktif} inisial={inisial}");

    // ---------------------------------------------------------------
    // (d) Bonus: buktikan bahwa integer overflow panic di mode debug.
    //     Buka komentar, jalankan, lalu jelaskan kenapa perilakunya
    //     berbeda di `cargo run --release`.
    // ---------------------------------------------------------------
    // let maksimal: u8 = 255;
    // let lewat_batas = maksimal + 1;
    let maksimal: u8 = 255;
    let lewat_batas = maksimal.wrapping_add(1); // 0
    println!("255 + 1 (wrapping) = {lewat_batas}");

    // ---------------------------------------------------------------
    // (e) Bonus: cetak ukuran tipe-tipe ini di memori.
    // ---------------------------------------------------------------
    println!("size_of i32 = {}", std::mem::size_of::<i32>());
    println!("size_of u8  = {}", std::mem::size_of::<u8>());
    println!("size_of f64 = {}", std::mem::size_of::<f64>());
    println!("size_of char= {}", std::mem::size_of::<char>());
}
