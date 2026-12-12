# 17 - Engineering & Production

Pola siap produksi:
- Konfigurasi dari env dengan default, error jelas.
- `main` mengembalikan `Result` supaya error tidak di-`unwrap` mentah.
- Validasi input di batas masuk (port, host).

Jalankan:
```bash
cd production_demo
cargo run
APP_PORT=3000 cargo run
```
