use capstone_cli::TaskList;
use std::env;

fn usage() {
    println!("pemakaian:");
    println!("  cargo run -- list");
    println!("  cargo run -- add <judul>");
    println!("  cargo run -- done <id>");
    println!("  cargo run -- remove <id>");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut list = TaskList::new();

    // Data in-memory: contoh sederhana capstone (belum simpan ke file).
    match args.first().map(String::as_str) {
        Some("add") => {
            let title = args[1..].join(" ");
            if title.is_empty() {
                println!("judul tidak boleh kosong");
                return;
            }
            let id = list.add(&title);
            println!("ditambahkan id={id}: {title}");
        }
        Some("list") => {
            if list.list().is_empty() {
                println!("(kosong)");
            }
            for t in list.list() {
                let status = if t.done { "x" } else { " " };
                println!("[{status}] {} - {}", t.id, t.title);
            }
        }
        Some("done") => match args.get(1).and_then(|s| s.parse::<u32>().ok()) {
            Some(id) if list.complete(id) => println!("id={id} selesai"),
            _ => println!("id tidak valid / tidak ditemukan"),
        },
        Some("remove") => match args.get(1).and_then(|s| s.parse::<u32>().ok()) {
            Some(id) if list.remove(id) => println!("id={id} dihapus"),
            _ => println!("id tidak valid / tidak ditemukan"),
        },
        _ => usage(),
    }
}
