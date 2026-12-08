# 11 - Async Rust

- Runtime async (tokio) membuat executable async bisa dijalankan.
- Fungsi async: `async fn`, harus di-`await`.
- Task: `tokio::spawn` untuk menjalankan async di runtime.
- Channel async: `tokio::sync::mpsc`.

Jalankan: `cd async_rust && cargo run`
