# 13 - no_std & Embedded

- `#![no_std]`: crate tanpa std, pakai `core` (memori tetap, embedded).
- Di embedded, binary kecil: `#![no_std]` + panic handler + `main` di `no_main`.
- Kode ini contoh di host: logic `core`-only tanpa std.

Jalankan: `cargo build` di folder crate ini (lib only).
