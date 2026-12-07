# 09 - Testing

- `cargo test`: jalankan unit test (di dalam lib) + integration test (`tests/`) + doc test.
- `#[cfg(test)] mod tests` di dalam file yang sama.
- Fungsi `pub` bisa diuji dari crate lain lewat integration test.
- `assert_eq!`, `assert!`, `#[should_panic]`.

Jalankan: `cd testing_demo && cargo test`
