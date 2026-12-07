use error_demo::{bagi, cari_genap, hitung_rata_rata, nama_atau_default, parse_umur};

fn main() {
    // Option
    println!("genap pertama: {:?}", cari_genap(&[1, 3, 5, 8]));
    println!("genap pertama: {:?}", cari_genap(&[1, 3, 5]));
    println!("nama: {}", nama_atau_default(Some("Budi")));
    println!("nama: {}", nama_atau_default(None));

    // Result dengan match
    for input in ["25", "abc", "200"] {
        match parse_umur(input) {
            Ok(umur) => println!("umur {input} = {umur}"),
            Err(e) => println!("umur {input} error: {e}"),
        }
    }

    // Result dengan ?
    match hitung_rata_rata("10", "4") {
        Ok(r) => println!("rata-rata = {r}"),
        Err(e) => println!("error: {e}"),
    }
    if let Err(e) = bagi(1.0, 0.0) {
        println!("bagi gagal: {e}");
    }
}
