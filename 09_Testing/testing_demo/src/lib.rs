/// Penjumlahan dua bilangan.
pub fn tambah(a: i32, b: i32) -> i32 {
    a + b
}

/// Pengurangan dua bilangan.
pub fn kurang(a: i32, b: i32) -> i32 {
    a - b
}

/// Ganjil atau genap.
pub fn ganjil_genap(n: i32) -> &'static str {
    if n % 2 == 0 {
        "genap"
    } else {
        "ganjil"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tambah_berfungsi() {
        assert_eq!(tambah(2, 3), 5);
        assert_eq!(tambah(-1, 1), 0);
    }

    #[test]
    fn kurang_berfungsi() {
        assert_eq!(kurang(5, 3), 2);
    }

    #[test]
    fn test_ganjil_genap() {
        assert_eq!(ganjil_genap(4), "genap");
        assert_eq!(ganjil_genap(7), "ganjil");
    }
}
