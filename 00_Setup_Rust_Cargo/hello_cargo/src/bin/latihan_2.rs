//! Latihan 2 — jalankan dengan: `cargo test --bin latihan_2`
//!
//! Saat pertama kali dijalankan, test di bawah akan GAGAL karena `todo!()`.
//! Tugasmu: buat semua test hijau.
//!
//! Alur yang diharapkan:
//!   1. `cargo test --bin latihan_2`  -> merah (panic: not yet implemented)
//!   2. perbaiki fungsi
//!   3. `cargo test --bin latihan_2`  -> hijau
//!
//! Solusi ada di `src/bin/solusi_2.rs`.

/// Menghitung luas persegi panjang.
///
/// # Arguments
/// * `panjang` - sisi panjang
/// * `lebar`   - sisi lebar
fn luas_persegi_panjang(panjang: u32, lebar: u32) -> u32 {
    // TODO: ganti baris ini dengan rumus luas.
    todo!("hitung panjang * lebar")
}

fn main() {
    println!("Luas 4 x 3 = {}", luas_persegi_panjang(4, 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luas_4_kali_3() {
        assert_eq!(luas_persegi_panjang(4, 3), 12);
    }

    #[test]
    fn luas_dengan_lebar_nol() {
        assert_eq!(luas_persegi_panjang(7, 0), 0);
    }

    #[test]
    fn luas_bilangan_besar() {
        assert_eq!(luas_persegi_panjang(1000, 1000), 1_000_000);
    }
}
