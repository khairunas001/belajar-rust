//! Solusi Latihan 2 — `cargo test --bin solusi_2`

fn luas_persegi_panjang(panjang: u32, lebar: u32) -> u32 {
    panjang * lebar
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
