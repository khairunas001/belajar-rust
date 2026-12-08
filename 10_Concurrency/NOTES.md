# 10 - Concurrency

- `std::thread` untuk CPU-bound / parallel compute.
- `std::sync::mpsc` untuk komunikasi antar thread (producer -> consumer).
- `Mutex<T>` / `RwLock<T>` untuk akses bersama.
- `thread::scope` (Rust 1.63+) untuk lifecycle channel lebih mudah.

Jalankan: `cd concurrency && cargo run`
