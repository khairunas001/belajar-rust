# 03 - Ownership, Borrowing, Lifetimes

Aturan inti ownership di Rust:
1. Setiap nilai punya satu owner.
2. Hanya ada satu owner pada satu waktu.
3. Saat owner keluar scope, nilai di-drop.

Borrowing:
- `&T` banyak boleh (read-only), `&mut T` hanya satu (mutable), tidak boleh campur.
- Reference harus selalu valid (lifetime mencegah dangling reference).

Jalankan: `cd ownership_demo && cargo run`
