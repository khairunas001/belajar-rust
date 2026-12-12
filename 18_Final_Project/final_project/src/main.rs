use final_project::{TaskError, TaskStore};

fn usage() {
    println!("pemakaian:");
    println!("  add <judul>   tambah task");
    println!("  list          list task");
    println!("  done <id>     selesaikan task");
    println!("  remove <id>   hapus task");
    println!("  clear-done    hapus task yang selesai");
    println!("  stats         statistik");
}

fn parse_id(s: Option<&String>) -> Result<u32, TaskError> {
    let s = s.ok_or_else(|| TaskError::Format("id wajib diisi".to_string()))?;
    s.parse::<u32>().map_err(|_| TaskError::Format(format!("id tidak valid: {s}")))
}

fn run(args: Vec<String>) -> Result<(), TaskError> {
    let path = std::env::var("TASKS_FILE").unwrap_or_else(|_| "tasks.txt".to_string());
    let mut store = TaskStore::load(&path)?;

    match args.first().map(String::as_str) {
        Some("add") => {
            let title = args[1..].join(" ");
            let id = store.add(&title)?;
            store.save()?;
            println!("ditambahkan id={id}");
        }
        Some("list") | None => {
            if store.list().is_empty() { println!("(kosong)"); }
            for t in store.list() {
                let status = if t.done { "x" } else { " " };
                println!("[{status}] {} - {}", t.id, t.title);
            }
        }
        Some("done") => {
            let id = parse_id(args.get(1))?;
            store.complete(id)?;
            store.save()?;
            println!("id={id} selesai");
        }
        Some("remove") => {
            let id = parse_id(args.get(1))?;
            store.remove(id)?;
            store.save()?;
            println!("id={id} dihapus");
        }
        Some("clear-done") => {
            let n = store.clear_done();
            store.save()?;
            println!("{n} task dihapus");
        }
        Some("stats") => {
            let (done, total) = store.stats();
            println!("{done} selesai / {total} total");
        }
        Some("help") | Some("--help") | Some("-h") => usage(),
        Some(other) => {
            println!("command tidak dikenal: {other}");
            usage();
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    run(args)?;
    Ok(())
}
