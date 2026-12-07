use ownership_demo::{dorong, kata_pertama, panjang, tambah_seru, yang_lebih_panjang};

fn main() {
    // 1. Move
    let a = String::from("rust");
    let b = a; // ownership pindah ke b
    // println!("{a}"); // <-- ini akan error: value borrowed after move
    println!("b = {b}");

    // 2. Clone (salin eksplisit kalau memang butuh dua)
    let x = String::from("data");
    let y = x.clone();
    println!("x={x}, y={y}");

    // 3. Borrow immutable
    let s = String::from("hello");
    println!("panjang '{s}' = {}", panjang(&s)); // s masih bisa dipakai

    // 4. Borrow mutable
    let mut angka = vec![1, 2];
    dorong(&mut angka, 3);
    println!("angka = {angka:?}");

    // 5. Ownership masuk fungsi lalu kembali
    let s2 = String::from("hai");
    let s3 = tambah_seru(s2);
    println!("{s3}");

    // 6. Lifetime pada reference
    let panjang_kata = yang_lebih_panjang("pendek", "lebih panjang");
    println!("lebih panjang: {panjang_kata}");
    println!("kata pertama: {}", kata_pertama("halo dunia"));
}
