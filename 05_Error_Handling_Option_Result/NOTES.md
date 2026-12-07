# 05 - Error Handling (Option & Result)

- `Option<T>`: nilai bisa ada (`Some`) atau tidak ada (`None`) — pengganti `null`.
- `Result<T, E>`: operasi bisa sukses (`Ok`) atau gagal (`Err`) — pengganti exception.
- Operator `?`: propagasi error otomatis (return `Err` lebih awal).
- Hindari `unwrap()` di kode produksi; pakai `match`, `unwrap_or`, `?`, dll.

Jalankan: `cd error_demo && cargo run`
