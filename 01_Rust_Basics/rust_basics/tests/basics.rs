// Integration test: hanya memakai API publik crate `rust_basics`.
// Jalankan dengan `cargo test`.
use rust_basics::{celsius_ke_fahrenheit, fizzbuzz, hitung_vokal};

#[test]
fn konversi_suhu_dari_luar_crate() {
    assert_eq!(celsius_ke_fahrenheit(0.0), 32.0);
    // Perbandingan float memakai toleransi, bukan `==`.
    let f = celsius_ke_fahrenheit(37.0);
    assert!((f - 98.6).abs() < 1e-9, "hasil {f} tidak mendekati 98.6");
}

#[test]
fn fizzbuzz_15_pertama() {
    let hasil: Vec<String> = (1..=15).map(fizzbuzz).collect();
    assert_eq!(hasil[0], "1");
    assert_eq!(hasil[2], "Fizz");
    assert_eq!(hasil[4], "Buzz");
    assert_eq!(hasil[14], "FizzBuzz");
}

#[test]
fn hitung_vokal_kalimat() {
    assert_eq!(hitung_vokal("Halo, Rust!"), 3);
    assert_eq!(hitung_vokal("AEIOU"), 5);
}
