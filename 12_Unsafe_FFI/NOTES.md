# 12 - Unsafe & FFI

- `unsafe` block wajib saat memakai raw pointer / memanipulasi memory.
- `extern "C"`: deklarasi fungsi antar bahasa (Rust <-> C).
- `#[unsafe(no_mangle)]`: sembunyi nama fungsi biar sesuai FFI.

Jalankan: `cd unsafe_ffi && cargo run`
