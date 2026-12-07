use modules_crates::{greet, shapes};

fn main() {
    println!("{}", greet("Rust"));
    println!("luas segitiga(6, 4) = {}", shapes::luas_segitiga(6.0, 4.0));
    println!("keliling persegi(5) = {}", shapes::keliling_persegi(5.0));
}
