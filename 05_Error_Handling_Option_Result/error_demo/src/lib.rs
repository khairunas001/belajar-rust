//! Contoh error handling dengan Option dan Result.

/// Option: bisa tidak ketemu.
pub fn cari_genap(angka: &[i32]) -> Option<i32> {
    angka.iter().copied().find(|n| n % 2 == 0)
}

/// Result: parsing bisa gagal.
pub fn parse_umur(input: &str) -> Result<u8, String> {
    let umur: u8 = input
        .trim()
        .parse()
        .map_err(|_| format!("umur bukan angka valid: '{input}'"))?;
    if umur > 120 {
        return Err(format!("umur tidak realistis: {umur}"));
    }
    Ok(umur)
}

/// `?` mem-propagasi error ke caller.
pub fn bagi(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        return Err("pembagian dengan nol".to_string());
    }
    Ok(a / b)
}

pub fn hitung_rata_rata(total: &str, jumlah: &str) -> Result<f64, String> {
    let total: f64 = total
        .trim()
        .parse()
        .map_err(|_| "total bukan angka".to_string())?;
    let jumlah: f64 = jumlah
        .trim()
        .parse()
        .map_err(|_| "jumlah bukan angka".to_string())?;
    let hasil = bagi(total, jumlah)?; // propagasi error dari bagi
    Ok(hasil)
}

/// Contoh fallback dengan unwrap_or / unwrap_or_else.
pub fn nama_atau_default(nama: Option<&str>) -> String {
    nama.unwrap_or("tamu").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn option_find() {
        assert_eq!(cari_genap(&[1, 3, 4, 6]), Some(4));
        assert_eq!(cari_genap(&[1, 3]), None);
    }

    #[test]
    fn parse_umur_ok_err() {
        assert_eq!(parse_umur("20"), Ok(20));
        assert!(parse_umur("abc").is_err());
        assert!(parse_umur("200").is_err());
    }

    #[test]
    fn bagi_dan_propagasi() {
        assert_eq!(bagi(10.0, 2.0), Ok(5.0));
        assert!(bagi(1.0, 0.0).is_err());
        assert!((hitung_rata_rata("10", "4").unwrap() - 2.5).abs() < 1e-9);
        assert!(hitung_rata_rata("10", "0").is_err());
    }

    #[test]
    fn default_name() {
        assert_eq!(nama_atau_default(Some("Ana")), "Ana");
        assert_eq!(nama_atau_default(None), "tamu");
    }
}
