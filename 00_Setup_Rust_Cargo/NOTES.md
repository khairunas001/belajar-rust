# Fase 0 — Setup Rust & Cargo

> Tujuan fase: punya environment Rust yang **terbukti jalan** (compile, run, test),
> paham toolchain-nya, dan bisa membuat/menjalankan proyek Cargo tanpa bantuan.

---

## 0.1 Status mesin ini (hasil verifikasi)

| Item | Nilai |
|---|---|
| OS | Windows 11 Home Single Language (build 26300) |
| rustc | 1.100.1 (2026-11-25) |
| cargo | 1.100.1 |
| rustup home | `C:\Users\khair\.rustup` |
| Toolchain | `stable-x86_64-pc-windows-msvc` (default) |
| Target terpasang | `x86_64-pc-windows-msvc` saja |
| Component | cargo, rustc, rust-std, rustfmt, clippy, rust-docs |
| Edition default `cargo new` | 2024 |
| Binary Cargo | `C:\Users\khair\.cargo\bin` (sudah ada di PATH *user*) |

Artinya: **Rust sudah terpasang dengan benar**. Yang belum beres hanya satu hal
lingkungan (lihat 0.3).

> Catatan: rust-analyzer tidak terdaftar sebagai rustup component, tapi
> `rust-analyzer.exe` ada di `C:\Users\khair\.cargo\bin`. Kalau pakai VS Code,
> extension **rust-analyzer** akan memakainya.

---

## 0.2 ⚠️ Blocker: Smart App Control memblokir hasil build

Gejala:

```
cargo run
error: could not execute process `target\debug\hello_cargo.exe` (never executed)
Caused by: An Application Control policy has blocked this file. (os error 4551)
```

Penyebab (terverifikasi, bukan dugaan):

- `HKLM\SYSTEM\CurrentControlSet\Control\CI\Policy` →
  `VerifiedAndReputablePolicyState = 1` → **Smart App Control (SAC) mode Enforce**.
- Event log `Microsoft-Windows-CodeIntegrity/Operational` mencatat event **3077/3033**:
  `cargo.exe attempted to load ...\hello_cargo.exe that did not meet the Enterprise signing level`.
- SAC memblokir **semua executable yang belum punya reputasi/ttd digital**,
  termasuk `.exe` yang baru saja kamu compile sendiri.

Konsekuensi: `cargo run`, `cargo test`, dan `cargo bench` **tidak bisa jalan** selama
SAC Enforce. `cargo build` dan `cargo check` tetap jalan (hanya produksi file, tidak
mengeksekusi).

Cek status SAC kapan saja:

```powershell
Get-ItemProperty "HKLM:\SYSTEM\CurrentControlSet\Control\CI\Policy" |
  Select-Object VerifiedAndReputablePolicyState
# 0 = Off, 1 = Enforce (memblokir), 2 = Evaluation
```

Dua jalan keluar (pilih salah satu, lihat bagian keputusan di akhir):

**A. Matikan Smart App Control**
`Settings → Privacy & security → Windows Security → App & browser control →
Smart App Control → Off`.
⚠️ Ini **tidak bisa diaktifkan lagi** tanpa reset/reinstall Windows. Setelah off,
perlu restart. Ini satu-satunya cara agar toolchain Windows MSVC bisa dipakai penuh.

**B. Pindah ke WSL2 (Linux)**
SAC tidak berlaku di dalam Linux. Rust di-install ulang di distro WSL.
Butuh: `wsl --install`, reboot, lalu install rustup di Ubuntu.
Kelebihan: tutorial Rust di internet mayoritas Linux; Fase 12 (FFI) & 13 (embedded)
lebih natural. Kekurangan: setup awal lebih berat, folder `D:\ngoding rust`
diakses sebagai `/mnt/d/ngoding rust` (I/O lebih lambat; proyek sebaiknya di `~/`).

Sampai salah satu dipilih, fase 0 hanya bisa diverifikasi sampai `cargo build`
dan `cargo check`. Materi & kode di folder ini sudah siap dipakai begitu eksekusi
diizinkan.

---

## 0.3 Terminal dasar (PowerShell)

```powershell
cd "D:\ngoding rust"                  # kutip karena ada spasi
cd 00_Setup_Rust_Cargo\hello_cargo
ls                                    # alias Get-ChildItem
pwd                                   # alias Get-Location
```

Kalau `cargo` tidak dikenali di terminal baru:

```powershell
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"   # perbaikan sementara
[Environment]::SetEnvironmentVariable(
  'Path',
  "$env:USERPROFILE\.cargo\bin;" + [Environment]::GetEnvironmentVariable('Path','User'),
  'User')                                              # perbaikan permanen
```

Tutup lalu buka terminal baru setelah mengubah PATH.

---

## 0.4 rustup — manajer toolchain

```powershell
rustup show                 # toolchain aktif + target terpasang
rustup update               # update stable + komponen
rustup check                # ada versi baru?
rustup component add clippy rustfmt
rustup component list --installed
rustup target add thumbv7em-none-eabihf   # nanti di Fase 13 (embedded)
rustup toolchain list
rustup default stable
```

Istilah penting:

- **toolchain** = pasangan rustc + cargo + std untuk satu versi (mis. `stable`, `1.100.1`, `nightly`).
- **target** = platform hasil kompilasi (`x86_64-pc-windows-msvc`, `wasm32-unknown-unknown`, ...).
- **component** = paket tambahan (`clippy`, `rustfmt`, `rust-src`, `llvm-tools`).
- **channel** = `stable`, `beta`, `nightly`.

Di Rust, **stable cukup untuk hampir semua hal**. Nightly hanya untuk fitur eksperimental.

---

## 0.5 `cargo new` dan anatomi proyek

```powershell
cargo new hello_cargo            # binary (ada src/main.rs)
cargo new nama_lib --lib         # library (src/lib.rs)
cargo new tanpa_git --vcs none   # tanpa repo git
cargo init                       # jadikan folder yang sudah ada sebagai proyek cargo
```

Struktur proyek ini:

```
00_Setup_Rust_Cargo/
├─ NOTES.md                  <- file ini
└─ hello_cargo/              <- package Cargo
   ├─ Cargo.toml             <- manifest (metadata + dependency)
   ├─ Cargo.lock             <- versi dependency terkunci (muncul setelah build)
   ├─ .gitignore             <- berisi /target
   ├─ src/
   │  ├─ main.rs             <- binary crate: entry point `fn main()`
   │  ├─ lib.rs               <- library crate: API yang bisa dipakai & dites
   │  └─ bin/
   │     ├─ latihan_1.rs      <- binary tambahan  (cargo run --bin latihan_1)
   │     ├─ latihan_2.rs      <- binary tambahan  (cargo test --bin latihan_2)
   │     ├─ solusi_1.rs
   │     └─ solusi_2.rs
   ├─ tests/
   │  └─ integration.rs       <- integration test (memakai API publik lib)
   └─ target/                 <- hasil build (tidak di-commit)
```

### Cargo.toml

```toml
[package]
name = "hello_cargo"
version = "0.1.0"
edition = "2024"
description = "..."
default-run = "hello_cargo"   # `cargo run` tanpa --bin memakai binary ini

[dependencies]                # library pihak ketiga (kosong di fase 0)

[profile.release]             # optimasi saat `--release`
opt-level = 3
lto = true
strip = true
```

Istilah yang sering tertukar:

| Istilah | Arti |
|---|---|
| **package** | satu unit dengan satu `Cargo.toml` (boleh berisi banyak binary/lib) |
| **crate** | satu unit kompilasi: 1 binary (`main.rs`) atau 1 library (`lib.rs`) |
| **module** | `mod` di dalam crate, untuk mengelompokkan item (`mod tests`) |
| **workspace** | kumpulan package dalam satu repo (dibahas Fase 6) |

`cargo new` default memakai **edition 2024** (Rust 1.85+). Edition bukan versi bahasa
yang berbeda-beda; ia mengaktifkan aturan/sintaks baru secara opt-in per package.

---

## 0.6 Siklus kerja Cargo

```powershell
cargo check          # type-check cepat, TANPA menghasilkan binary  -> paling sering dipakai
cargo build          # compile debug  -> target/debug/
cargo build --release# compile optimized -> target/release/
cargo run            # build + jalankan binary default
cargo run --bin latihan_1
cargo run --bin latihan_1 -- argumen1 argumen2   # argumen setelah `--` masuk ke program
cargo test           # compile & jalankan semua test (unit, integration, doc)
cargo test --bin latihan_2        # hanya test di binary tertentu
cargo test nama_test              # filter nama test (substring)
cargo test -- --nocapture         # tampilkan output println! di dalam test
cargo test -- --test-threads=1    # test serial (berguna untuk test yang berbagi state)
cargo fmt            # rapikan format (wajib sebelum commit)
cargo fmt --check    # cek format tanpa mengubah file (dipakai CI)
cargo clippy         # lint tambahan di atas compiler
cargo clippy -- -D warnings       # jadikan warning = error (dipakai CI)
cargo doc --open     # buat dokumentasi HTML dari doc comment (///)
cargo clean          # hapus folder target/
cargo tree           # lihat pohon dependency
cargo add serde      # tambah dependency (Fase 6)
cargo update         # update versi dalam batas Cargo.toml
```

Urutan loop harian yang disarankan:

```
edit kode -> cargo check (cepat) -> cargo test -> cargo run -> cargo fmt -> cargo clippy
```

`cargo check` jauh lebih cepat daripada `build` karena melewati codegen; pakai ini
saat sedang iterasi logika.

---

## 0.7 Membaca output compiler

Contoh error tipe (nanti sering muncul):

```
error[E0308]: mismatched types
 --> src/main.rs:3:18
  |
3 |     let umur: u8 = 300;
  |               --   ^^^ expected `u8`, found integer
  |               |
  |               expected due to this
```

Cara membacanya:

1. **Kode error** (`E0308`) — bisa dicari di `rustc --explain E0308`.
2. **Lokasi** `--> file:baris:kolom`.
3. `^^^` menunjuk ekspresi yang salah, `--` menunjuk ekspektasi.
4. `help:` = saran perbaikan yang biasanya benar.
5. Baris terakhir `error: aborting due to N previous errors` = build gagal total.

Warning **tidak** menggagalkan build, tapi wajib dibereskan (atau `#[allow(...)]`
dengan alasan jelas). `-D warnings` mengubahnya jadi error.

---

## 0.8 Padanan Java → Cargo (peta cepat)

| Java | Rust |
|---|---|
| `javac` | `rustc` |
| Maven `pom.xml` / Gradle `build.gradle` | `Cargo.toml` |
| `mvn package` | `cargo build --release` |
| `mvn test` | `cargo test` |
| `target/classes` | `target/debug` |
| JUnit `@Test` | `#[test]` |
| JVM (bytecode) | native binary (tidak ada runtime) |
| `src/main/java` | `src/` |
| dependency `spring-boot-starter-web` | crate `axum`/`actix-web` (Fase 14) |

Perbedaan filosofi yang perlu diingat sejak awal: Rust **tidak** punya GC dan
**tidak** punya exception; kepemilikan memori dicek saat compile (Fase 3) dan error
ditangani lewat nilai `Result` (Fase 5).

---

## 0.9 Error & masalah umum

| Gejala | Penyebab | Solusi |
|---|---|---|
| `'cargo' is not recognized` | `%USERPROFILE%\.cargo\bin` tidak di PATH | tambahkan ke PATH, buka terminal baru |
| `error: linker 'link.exe' not found` | Visual Studio Build Tools (C++) belum ada | install "Desktop development with C++" / MSVC build tools |
| `os error 4551 ... Application Control policy` | Smart App Control Enforce | lihat 0.2 |
| `could not determine which binary to run` | package punya >1 binary | pakai `--bin nama`, atau set `default-run` |
| `error: failed to parse manifest` | salah sintaks TOML | cek `Cargo.toml`, biasanya kutip/kurung |
| build sangat lambat pertama kali | compile std + semua dependency | normal; berikutnya incremental |
| antivirus menghapus `target\debug\*.exe` | false positive | exclude folder proyek di antivirus |
| `blocking waiting for file lock on build directory` | dua cargo jalan bersamaan | tunggu / tutup proses lain |

---

## 0.10 Latihan

Semua perintah dijalankan dari `D:\ngoding rust\00_Setup_Rust_Cargo\hello_cargo`.

### Latihan 1 — edit, run, baca output

```powershell
cargo run --bin latihan_1
```

Buka `src/bin/latihan_1.rs`, kerjakan TODO 1–5, jalankan lagi sampai output benar.
Pembanding: `src/bin/solusi_1.rs` (`cargo run --bin solusi_1`).

Target output (contoh):

```
Nama        : Khair
Umur        : 30 tahun
Tahun lahir : 1996
OS          : windows
```

### Latihan 2 — red → green dengan `cargo test`

```powershell
cargo test --bin latihan_2      # HARUS gagal dulu: panic "not yet implemented"
```

Perbaiki `luas_persegi_panjang`, lalu ulangi sampai 3 test hijau.
Pembanding: `cargo test --bin solusi_2`.

### Latihan 3 — test bawaan proyek

```powershell
cargo test                     # unit test (lib) + integration test + doc test
cargo test sapa                # filter: hanya test yang namanya mengandung "sapa"
cargo test -- --nocapture
```

Perhatikan bagian output: `running N tests`, `test result: ok. N passed; 0 failed`,
dan daftar `Doc-tests hello_cargo`.

### Latihan 4 — quality gate

```powershell
cargo fmt --check
cargo clippy --all-targets
cargo doc --no-deps --open
```

`cargo clippy --all-targets` akan protes di `latihan_2.rs` (parameter `panjang`/`lebar`
belum dipakai) — itu **normal** selama latihan 2 belum dikerjakan.

---

## 0.11 Checklist Fase 0

- [ ] `rustc --version` dan `cargo --version` jalan di terminal baru
- [ ] `rustup show` menampilkan toolchain `stable-x86_64-pc-windows-msvc`
- [ ] `cargo build` sukses di `hello_cargo`
- [ ] `cargo run` menampilkan sapaan (butuh SAC off / WSL)
- [ ] `cargo test` hijau untuk lib + integration + doc test
- [ ] Latihan 1 & 2 selesai tanpa melihat solusi
- [ ] `cargo fmt --check` bersih
- [ ] `cargo clippy` tanpa warning (setelah latihan 2 selesai)
- [ ] Paham bedanya `check`, `build`, `run`, `test`, `--release`
- [ ] Paham isi `Cargo.toml` dan peran `Cargo.lock`, `target/`

---

## 0.12 Referensi

- The Rust Book — Getting Started: <https://doc.rust-lang.org/book/ch01-00-getting-started.html>
- Cargo Book: <https://doc.rust-lang.org/cargo/>
- rustup: <https://rust-lang.github.io/rustup/>
- `rustc --explain <KODE>` untuk setiap error
- Smart App Control: Settings → Privacy & security → Windows Security →
  App & browser control → Smart App Control; log-nya di Event Viewer,
  `Microsoft-Windows-CodeIntegrity/Operational` (event 3077/3033)
