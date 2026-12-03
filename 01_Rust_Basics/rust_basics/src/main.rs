//! Tur singkat Fase 1 — semua konsep dasar dalam satu program.
//!
//! Jalankan: `cargo run`
//! (Saat ini eksekusi .exe masih diblokir Smart App Control; lihat
//! `..\00_Setup_Rust_Cargo\NOTES.md` bagian 0.2.)

use rust_basics::{celsius_ke_fahrenheit, fizzbuzz, hitung_vokal};

// const: nilai tetap, wajib ada anotasi tipe, di-substitusi saat compile.
const MAKS_SKOR: u32 = 100;
const NAMA_APLIKASI: &str = "Rust Basics";

fn main() {
    judul("1. Variabel: immutable by default");

    let skor = 10;
    println!("skor = {skor}");
    // skor = 20;  // error[E0384]: cannot assign twice to immutable variable

    let mut nyawa = 3;
    nyawa -= 1;
    println!("nyawa setelah kena hit = {nyawa}");

    judul("2. Shadowing (nama sama, tipe boleh berubah)");

    let pesan = "teks";
    let pesan = pesan.len(); // &str -> usize
    let pesan = pesan * 2;
    println!("pesan = {pesan}");

    judul("3. Tipe skalar");

    let bulat: i32 = -42;
    let kecil: u8 = 255;
    let besar: i64 = 9_000_000_000;
    let pecahan: f64 = 3.5;
    let benar: bool = true;
    let huruf: char = '🦀';

    println!("i32={bulat} u8={kecil} i64={besar} f64={pecahan} bool={benar} char={huruf}");
    println!(
        "ukuran di memori: i32={} byte, i64={} byte, char={} byte",
        std::mem::size_of::<i32>(),
        std::mem::size_of::<i64>(),
        std::mem::size_of::<char>()
    );

    judul("4. Tuple dan array");

    let profil = ("Budi", 30, true);
    let (nama, umur, aktif) = profil; // destructuring
    println!("destructuring: {nama}, {umur}, aktif={aktif}");
    println!("akses index: nama={} umur={}", profil.0, profil.1);

    let nilai = [80, 90, 75];
    println!("array: {nilai:?} panjang={}", nilai.len());
    let potongan: &[i32] = &nilai[1..];
    println!("slice &nilai[1..] = {potongan:?}");

    judul("5. String vs &str");

    let literal: &str = "halo"; // dipinjam, biasanya di read-only memory
    let dimiliki: String = String::from("halo"); // di heap, bisa tumbuh
    let gabung = format!("{literal} + {dimiliki}");
    println!("{gabung} (panjang {} byte)", gabung.len());
    println!("vokal di \"{gabung}\" = {}", hitung_vokal(&gabung));

    judul("6. Statement vs expression");

    // Blok tanpa `;` di akhir menghasilkan nilai.
    let blok = {
        let a = 2;
        let b = 3;
        a * b
    };
    println!("blok = {blok}");

    let kategori = if blok > 5 { "besar" } else { "kecil" };
    println!("kategori = {kategori}");

    judul("7. Control flow");

    for i in 1..=5 {
        print!("{i} ");
    }
    println!();

    let mut n = 0;
    while n < 3 {
        n += 1;
    }
    println!("while selesai, n = {n}");

    let hasil = loop {
        n += 1;
        if n == 10 {
            break n * 2; // break bisa membawa nilai
        }
    };
    println!("loop berhenti dengan nilai {hasil}");

    judul("8. Fungsi dan konstanta");

    println!("{NAMA_APLIKASI}, MAKS_SKOR={MAKS_SKOR}");
    println!("25 C = {:.1} F", celsius_ke_fahrenheit(25.0));

    print!("fizzbuzz 1..15: ");
    for i in 1..=15 {
        print!("{} ", fizzbuzz(i));
    }
    println!();

    judul("9. Format output");

    println!("default     : {}", 1.0 / 3.0);
    println!("2 desimal   : {:.2}", 1.0 / 3.0);
    println!(
        "padding     : [{:>8}] [{:<8}] [{:^8}]",
        "kanan", "kiri", "tengah"
    );
    println!("nol di depan: {:05}", 42);
}

/// Fungsi bantu: cetak judul bagian.
fn judul(teks: &str) {
    println!("\n== {teks} ==");
}
