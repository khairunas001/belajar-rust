use testing_demo::{ganjil_genap, kurang, tambah};

fn main() {
    println!("{} + {} = {}", 2, 3, tambah(2, 3));
    println!("{} - {} = {}", 5, 3, kurang(5, 3));
    println!("{} = {}", 1, ganjil_genap(1));
}
