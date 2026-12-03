//! Library kecil untuk Fase 1.
//!
//! Semua fungsi di sini sengaja sederhana dan hanya memakai materi Fase 1:
//! `let`, `mut`, tipe skalar, `&str`/`String`, `if`, `for`, dan fungsi.

/// Mengubah suhu Celsius menjadi Fahrenheit.
///
/// Rumus: `F = C * 9/5 + 32`.
pub fn celsius_ke_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

/// FizzBuzz klasik untuk satu angka.
///
/// - habis dibagi 3 dan 5 -> `"FizzBuzz"`
/// - habis dibagi 3       -> `"Fizz"`
/// - habis dibagi 5       -> `"Buzz"`
/// - selain itu           -> angka sebagai `String`
///
/// Perhatikan: semua cabang `if` harus menghasilkan tipe yang sama, yaitu
/// `String`. Karena itu dipakai `.to_string()` / `String::from`.
pub fn fizzbuzz(n: u32) -> String {
    if n % 15 == 0 {
        String::from("FizzBuzz")
    } else if n % 3 == 0 {
        String::from("Fizz")
    } else if n % 5 == 0 {
        String::from("Buzz")
    } else {
        n.to_string()
    }
}

/// Menghitung jumlah huruf vokal (a, e, i, o, u) tanpa peduli huruf besar/kecil.
///
/// `&str` dipakai karena fungsi ini hanya *meminjam* teks, tidak menyimpannya.
pub fn hitung_vokal(teks: &str) -> usize {
    let mut jumlah = 0;
    for c in teks.chars() {
        let c = c.to_ascii_lowercase();
        if c == 'a' || c == 'e' || c == 'i' || c == 'o' || c == 'u' {
            jumlah += 1;
        }
    }
    jumlah
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn celsius_titik_beku() {
        assert_eq!(celsius_ke_fahrenheit(0.0), 32.0);
    }

    #[test]
    fn celsius_titik_didih() {
        assert_eq!(celsius_ke_fahrenheit(100.0), 212.0);
    }

    #[test]
    fn fizzbuzz_semua_cabang() {
        assert_eq!(fizzbuzz(1), "1");
        assert_eq!(fizzbuzz(3), "Fizz");
        assert_eq!(fizzbuzz(5), "Buzz");
        assert_eq!(fizzbuzz(15), "FizzBuzz");
    }

    #[test]
    fn hitung_vokal_abaikan_kapital() {
        assert_eq!(hitung_vokal("Halo Dunia"), 5);
        assert_eq!(hitung_vokal(""), 0);
        assert_eq!(hitung_vokal("Rust"), 1);
    }
}
