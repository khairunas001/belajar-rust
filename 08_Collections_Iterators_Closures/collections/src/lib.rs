/// Iterasi: ambil angka genap, kali 2, kumpulkan jadi Vec.
pub fn genap_doublen(angka: &[i32]) -> Vec<i32> {
    angka
        .iter()
        .filter(|n| **n % 2 == 0)
        .map(|n| *n * 2)
        .collect()
}

/// Iterasi atas string: jadi huruf kapital.
pub fn ke_uppercase(teks: &str) -> String {
    teks.chars().map(|c| c.to_uppercase().to_string()).collect()
}

/// Closure: jumlahkan semua angka (closure bisa capture).
pub fn jumlahkan(dengan: impl Fn(i32, i32) -> i32, a: i32, b: i32) -> i32 {
    dengan(a, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_genap_doublen() {
        assert_eq!(genap_doublen(&[1, 2, 3, 4]), vec![4, 8]);
    }

    #[test]
    fn test_ke_uppercase() {
        assert_eq!(ke_uppercase("rust"), "RUST".to_string());
    }

    #[test]
    fn test_closure_tambahan() {
        assert_eq!(jumlahkan(|a, b| a + b, 2, 3), 5);
    }
}
