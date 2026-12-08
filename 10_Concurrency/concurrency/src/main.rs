use concurrency::{hitung_persegi_panjang, hitung_semua};
use std::sync::mpsc;
use std::thread;

fn main() {
    println!("luas 4 x 3 = {}", hitung_persegi_panjang(4, 3));

    let angka = vec![2u32, 3, 5, 7];
    println!("hasil hitung per thread: {:?}", hitung_semua(&angka));

    // producer -> consumer lewat channel
    let (tx, rx) = mpsc::channel();
    let tx = tx.clone();
    thread::spawn(move || {
        for n in 1..=3u32 {
            tx.send(n).unwrap();
        }
    });

    let mut hasil = Vec::new();
    while let Ok(n) = rx.recv_timeout(std::time::Duration::from_secs(2)) {
        hasil.push(hitung_persegi_panjang(n, n));
        if hasil.len() == 3 {
            break;
        }
    }
    println!("channel hasil: {hasil:?}");
}
