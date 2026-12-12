# 18 - Final Project

Final project: persistent task manager CLI.
- `TaskStore` + `Task` + `TaskError`.
- Simpan di file teks TSV `id\tdone\ttitle` (default `tasks.txt`, override env `TASKS_FILE`).
- Command: `add`, `list`, `done`, `remove`, `clear-done`, `stats`, `help`.

Menggabungkan concept: ownership, enum + pattern matching, error handling
(Option/Result + `?`), trait `Error`, testing (unit + integration), CLI.

Jalankan:
```bash
cd final_project
cargo run -- add "Belajar Rust"
cargo run -- list
cargo run -- done 1
cargo test
```
