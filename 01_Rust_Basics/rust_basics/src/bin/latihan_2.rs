//! Latihan 2 — fungsi, expression, dan tipe
//! Jalankan: `cargo test --bin latihan_2`
//!
//! Solusi: `src/bin/solusi_2.rs`

/// Konversi Celsius -> Fahrenheit.
/// Rumus: F = C * 9/5 + 32
fn celsius_ke_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

/// Rata-rata dari tiga bilangan.
fn rata_rata(a: f64, b: f64, c: f64) -> f64 {
    (a + b + c) / 3.0
}

/// Kuadrat dari `n`.
///
/// Perhatikan: saat ini fungsi ini compile tapi SALAH (mengembalikan n).
/// Perbaiki tanpa mengubah tanda tangan fungsi.
fn kuadrat(n: i64) -> i64 {
    n*n
}

/// Kembalikan (nilai terkecil, nilai terbesar) dari sebuah slice.
/// Gunakan `for`, bukan fungsi bawaan seperti `iter().min()`.
fn min_max(angka: &[i32]) -> (i32, i32) {
    let mut min = angka[0];
    let mut max = angka[0];
    for &x in angka {
        if x < min {
            min = x;
        }
        if x > max {
            max = x;
        }
    }
    (min, max)
}

fn main() {
    println!("0 C   = {} F", celsius_ke_fahrenheit(0.0));
    println!("100 C = {} F", celsius_ke_fahrenheit(100.0));
    println!("rata-rata 3,4,5 = {}", rata_rata(3.0, 4.0, 5.0));
    println!("kuadrat 7 = {}", kuadrat(7));
    println!("min_max [3,1,9,2] = {:?}", min_max(&[3, 1, 9, 2]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn konversi_suhu() {
        assert_eq!(celsius_ke_fahrenheit(0.0), 32.0);
        assert_eq!(celsius_ke_fahrenheit(100.0), 212.0);
        assert_eq!(celsius_ke_fahrenheit(-40.0), -40.0);
    }

    #[test]
    fn rata_rata_tiga_angka() {
        assert_eq!(rata_rata(3.0, 4.0, 5.0), 4.0);
        assert_eq!(rata_rata(1.0, 2.0, 3.0), 2.0);
    }

    #[test]
    fn kuadrat_benar() {
        assert_eq!(kuadrat(7), 49);
        assert_eq!(kuadrat(-3), 9);
        assert_eq!(kuadrat(0), 0);
    }

    #[test]
    fn min_max_biasa() {
        assert_eq!(min_max(&[3, 1, 9, 2]), (1, 9));
    }

    #[test]
    fn min_max_satu_elemen() {
        assert_eq!(min_max(&[42]), (42, 42));
    }
}
