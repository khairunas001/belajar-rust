# TODO

- [x] Fase 12 — Unsafe & FFI (`12_Unsafe_FFI`)
- [x] Fase 13 — no_std & Embedded (`13_NoStd_Embedded`)
- [x] Fase 14 — Spring Boot to Rust (`14_Spring_Boot_To_Rust`)
- [x] Fase 15 — Capstone CLI (`15_Capstone_CLI`)
- [x] Fase 16 — Advanced Rust Patterns (`16_Advanced_Rust_Patterns`)
- [x] Fase 17 — Engineering & Production (`17_Engineering_Production`)
- [x] Fase 18 — Final Project (`18_Final_Project`)

## Petunjuk

Jalankan tiap materi dari folder crate-nya:

```bash
# 15 - task manager CLI
cd 15_Capstone_CLI/capstone_cli && cargo run -- add "belajar rust"
cd 15_Capstone_CLI/capstone_cli && cargo run -- list

# 16 - builder, trait object, newtype
cd 16_Advanced_Rust_Patterns/advanced_patterns && cargo run

# 17 - konfigurasi production
cd 17_Engineering_Production/production_demo && cargo run
APP_PORT=3000 APP_HOST=0.0.0.0 cargo run

# 18 - final project
cd 18_Final_Project/final_project && cargo run -- add "Belajar Rust"
cd 18_Final_Project/final_project && cargo run -- list
```

Cek semua test: masuk ke folder crate, lalu `cargo test`.
