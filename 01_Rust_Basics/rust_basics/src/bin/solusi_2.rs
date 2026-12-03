//! Solusi Latihan 2 — `cargo test --bin solusi_2`

fn celsius_ke_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

fn rata_rata(a: f64, b: f64, c: f64) -> f64 {
    (a + b + c) / 3.0
}

fn kuadrat(n: i64) -> i64 {
    n * n
}

/// Catatan: slice kosong akan panic di `angka[0]`.
/// Penanganan aman (Option) dibahas di Fase 5.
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
