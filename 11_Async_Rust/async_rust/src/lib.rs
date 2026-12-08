/// Hitung luas persegi secara async.
pub async fn hitung_persegi_async(n: u32) -> u32 {
    n * n
}

/// Jumlahkan hasil persegi dari sekian banyak angka.
pub async fn jumlahkan_async(angka: Vec<u32>) -> u32 {
    angka.iter().map(|n| n * n).sum()
}
