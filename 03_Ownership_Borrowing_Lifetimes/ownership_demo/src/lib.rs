//! Contoh ownership, borrowing, dan lifetime.

/// Menerima &str (pinjam) jadi caller tetap bisa pakai string-nya.
pub fn panjang(s: &str) -> usize {
    s.len()
}

/// Menerima String (ambil ownership) dan mengembalikan String baru.
pub fn tambah_seru(mut s: String) -> String {
    s.push('!');
    s
}

/// Borrow mutable: mengubah isi tanpa ambil ownership.
pub fn dorong(v: &mut Vec<i32>, nilai: i32) {
    v.push(nilai);
}

/// Lifetime eksplisit: hasil hidup selama input yang dipinjam.
/// Artinya: reference yang dikembalikan tidak boleh outlive `a` dan `b`.
pub fn yang_lebih_panjang<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() {
        a
    } else {
        b
    }
}

/// Mengembalikan slice pertama (borrow) — aman karena slice menunjuk ke data `s`.
pub fn kata_pertama(s: &str) -> &str {
    match s.find(' ') {
        Some(i) => &s[..i],
        None => s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrow_tidak_memindahkan() {
        let s = String::from("halo");
        assert_eq!(panjang(&s), 4);
        assert_eq!(s, "halo"); // s masih valid
    }

    #[test]
    fn move_ownership() {
        let s = String::from("halo");
        let s2 = tambah_seru(s);
        // s tidak bisa dipakai lagi di sini (sudah moved)
        assert_eq!(s2, "halo!");
    }

    #[test]
    fn mutable_borrow() {
        let mut v = vec![1, 2];
        dorong(&mut v, 3);
        assert_eq!(v, vec![1, 2, 3]);
    }

    #[test]
    fn lifetime_pick_longest() {
        assert_eq!(yang_lebih_panjang("pendek", "lebih panjang"), "lebih panjang");
    }

    #[test]
    fn first_word_slice() {
        assert_eq!(kata_pertama("halo dunia"), "halo");
        assert_eq!(kata_pertama("satu"), "satu");
    }
}
