# 02 - Java to Rust Mapping

Padanan konsep yang sering dipakai di Java/Spring ke Rust.

| Java | Rust |
|---|---|
| `class` + field/method | `struct` + `impl` |
| `interface` | `trait` |
| `null` | `Option<T>` (`Some`/`None`) |
| exception (`throw/try/catch`) | `Result<T, E>` (`Ok`/`Err`) |
| `ArrayList<T>` | `Vec<T>` |
| `String` (objek) | `String` (owned) / `&str` (borrowed slice) |
| `final` default di praktek baik | immutable default (`let`), mutable pakai `let mut` |
| getter/setter | akses field langsung (dalam modul) atau method `impl` |

Jalankan: `cd java_to_rust && cargo run`
