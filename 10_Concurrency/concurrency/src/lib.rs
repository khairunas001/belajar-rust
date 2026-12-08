use std::sync::mpsc;
use std::thread;

/// Luas persegi panjang.
pub fn hitung_persegi_panjang(panjang: u32, lebar: u32) -> u32 {
    panjang * lebar
}

/// Hitung semua luas persegi dari sebuah slice via thread.
pub fn hitung_semua(angka: &[u32]) -> Vec<u32> {
    std::thread::scope(|s| {
        let handles: Vec<_> = angka
            .iter()
            .map(|&n| s.spawn(move || hitung_persegi_panjang(n, n)))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("thread panic"))
            .collect()
    })
}

/// Kirim angka melalui channel mpsc.
pub fn kirim(tx: mpsc::Sender<u32>, angka: u32) {
    tx.send(angka).expect("receiver dropped");
}
