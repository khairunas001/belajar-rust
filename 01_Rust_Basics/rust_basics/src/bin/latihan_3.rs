//! Latihan 3 — control flow
//! Jalankan: `cargo test --bin latihan_3`
//!
//! Solusi: `src/bin/solusi_3.rs`

/// FizzBuzz untuk satu angka.
// fn fizzbuzz(n: u32) -> String {
//     todo!("pakai if/else if/else, semua cabang menghasilkan String")
// }
fn fizzbuzz(n: u32) -> String {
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

/// Jumlah semua bilangan 1..=limit yang habis dibagi 3.
// fn jumlah_kelipatan_tiga(limit: u32) -> u32 {
//     todo!("pakai for + if")
// }
fn jumlah_kelipatan_tiga(limit: u32) -> u32 {
    let mut total = 0;
    for i in 1..=limit {
        if i % 3 == 0 {
            total += i;
        }
    }
    total
}

/// Apakah `n` bilangan prima? (asumsi n >= 2)
// fn is_prima(n: u32) -> bool {
//     todo!("coba bagi dengan 2..n, atau lebih cepat 2..=akar n")
// }
fn is_prima(n: u32) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

/// Cetak pola segitiga bintang setinggi `tinggi` baris:
///
/// ```text
/// *
/// **
/// ***
/// ```
///
/// Kembalikan jumlah bintang yang dicetak.
// fn segitiga(tinggi: u32) -> u32 {
//     todo!("pakai for bersarang atau `\"*\".repeat(i)`")
// }
fn segitiga(tinggi: u32) -> u32 {
    let mut total = 0;
    for i in 1..=tinggi {
        println!("{}", "*".repeat(i as usize));
        total += i;
    }
    total
}


fn main() {
    for n in 1..=15 {
        print!("{} ", fizzbuzz(n));
    }
    println!();

    println!("jumlah kelipatan 3 s/d 10 = {}", jumlah_kelipatan_tiga(10));
    println!("17 prima? {}", is_prima(17));
    println!("total bintang = {}", segitiga(3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fizzbuzz_lengkap() {
        assert_eq!(fizzbuzz(1), "1");
        assert_eq!(fizzbuzz(3), "Fizz");
        assert_eq!(fizzbuzz(5), "Buzz");
        assert_eq!(fizzbuzz(15), "FizzBuzz");
    }

    #[test]
    fn jumlah_kelipatan() {
        assert_eq!(jumlah_kelipatan_tiga(10), 3 + 6 + 9);
        assert_eq!(jumlah_kelipatan_tiga(2), 0);
        assert_eq!(jumlah_kelipatan_tiga(3), 3);
    }

    #[test]
    fn prima() {
        assert!(is_prima(2));
        assert!(is_prima(17));
        assert!(!is_prima(18));
        assert!(!is_prima(25));
    }

    #[test]
    fn total_bintang() {
        assert_eq!(segitiga(1), 1);
        assert_eq!(segitiga(3), 1 + 2 + 3);
        assert_eq!(segitiga(5), 15);
    }
}
