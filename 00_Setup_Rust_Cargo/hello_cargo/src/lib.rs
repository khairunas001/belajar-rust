//! Library kecil untuk latihan Fase 0.
//!
//! Kenapa ada `lib.rs` di proyek binary? Supaya kita bisa latihan:
//! - unit test di dalam crate (`#[cfg(test)] mod tests`)
//! - integration test dari folder `tests/`
//!
//! Di Fase 6 (modules & crates) konsep ini dibahas lebih dalam.

/// Mengembalikan sapaan untuk `nama`.
///
/// # Contoh
///
/// ```
/// assert_eq!(hello_cargo::sapa("Budi"), "Halo, Budi!");
/// ```
pub fn sapa(nama: &str) -> String {
    format!("Halo, {nama}!")
}

/// Menjumlahkan dua bilangan bulat 32-bit.
pub fn tambah(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    // Unit test: berada di file yang sama dengan kode yang diuji.
    #[test]
    fn sapa_memakai_nama() {
        assert_eq!(sapa("Budi"), "Halo, Budi!");
    }

    #[test]
    fn tambah_positif() {
        assert_eq!(tambah(2, 3), 5);
    }

    #[test]
    fn tambah_negatif() {
        assert_eq!(tambah(-2, 3), 1);
    }

    // Contoh test yang memang harus panic: pakai #[should_panic].
    #[test]
    #[should_panic(expected = "dibagi nol")]
    fn pembagian_nol_panic() {
        fn bagi(a: i32, b: i32) -> i32 {
            if b == 0 {
                panic!("tidak boleh dibagi nol");
            }
            a / b
        }
        let _ = bagi(1, 0);
    }
}
