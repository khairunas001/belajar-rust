// `use` mengambil item dari library crate (src/lib.rs) yang namanya sama
// dengan nama package: hello_cargo.
use hello_cargo::{sapa, tambah};

fn main() {
    println!("== Fase 0: Setup Rust & Cargo ==");
    println!(
        "package   : {} v{}",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION")
    );
    println!(
        "profil    : {}",
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        }
    );
    println!(
        "OS        : {} / {}",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    println!(
        "threads   : {}",
        std::thread::available_parallelism().map_or(1, |n| n.get())
    );
    println!();

    println!("{}", sapa("Java developer"));
    println!("2 + 3 = {}", tambah(2, 3));
    println!();
    println!("Langkah berikutnya:");
    println!("  cargo test          -> jalankan semua test");
    println!("  cargo run --bin latihan_1");
    println!("  cargo test --bin latihan_2");
}
