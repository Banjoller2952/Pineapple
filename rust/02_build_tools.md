# 🛠️ Dokumen 2: Build Tools — Cargo, rustc, rustup, clippy, fmt

**Versi:** 1.0
**Tanggal:** 9 Desember 2026
**Lisensi:** MIT

> 🧭 **Trilogi Belajar Rust:**
> 1. 📖 **[Dokumen 1: Dasar Bahasa Rust](01_pengantar_rust.md)**: Sintaks dasar, Ownership, Borrowing.
> 2. 🛠️ **[Dokumen 2: Build Tools](02_build_tools.md)** *(Dokumen ini)*: Toolchain Rust, Cargo, dan cara build project.
> 3. 🎓 **[Dokumen 3: Kurikulum Belajar Rust](03_kurikulum_rust.md)**: Peta belajar 8 minggu dari nol hingga advanced.

---

## 📋 Daftar Isi

1. [Prolog: Mengapa Toolchain Penting?](#1-prolog-mengapa-toolchain-penting)
2. [Bab 1: rustup — Pengelola Toolchain](#2-bab-1-rustup---pengelola-toolchain)
3. [Bab 2: cargo — Build System & Package Manager](#3-bab-2-cargo---build-system--package-manager)
4. [Bab 3: rustc — Compiler Rust](#4-bab-3-rustc---compiler-rust)
5. [Bab 4: clippy — Linter Kode Idiomatic](#5-bab-4-clippy---linter-kode-idiomatic)
6. [Bab 5: rustfmt — Pemformat Kode](#6-bab-5-rustfmt---pemformat-kode)
7. [Bab 6: Anatomi Project Rust](#7-bab-6-anatomi-project-rust)
8. [Bab 7: Manajemen Dependencies](#8-bab-7-manajemen-dependencies)
9. [Lampiran: Cheat Sheet Perintah](#9-lampiran-cheat-sheet-perintah)

---

## 1. Prolog: Mengapa Toolchain Penting? 🔧


## 2. Bab 1: rustup — Pengelola Toolchain ⬆️

`rustup` adalah alat untuk menginstal, mengupdate, dan beralih antar versi Rust (stable, beta, nightly).

### 2.1. Instalasi

```bash
# Linux / macOS
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Windows
# Unduh dan jalankan rustup-init.exe dari https://rustup.rs/
```

Setelah instalasi, muat ulang shell:
```bash
source $HOME/.cargo/env
```

### 2.2. Perintah Dasar rustup

```bash
# Lihat versi yang terpasang
rustup toolchain list

# Pasang toolchain stable terbaru
rustup install stable

# Beralih ke nightly (untuk fitur eksperimental)
rustup default nightly
rustup override set nightly  # hanya untuk folder saat ini


## 3. Bab 2: cargo — Build System & Package Manager 📦

`cargo` adalah "swiss army knife" Rust. Ia menggantikan `make`, `npm`, `pip`, dan `gradle` sekaligus.

### 3.1. Membuat Project Baru

```bash
# Project executable (biner)
cargo new namaproyek

# Project library (untuk diimpor project lain)
cargo new namaproyek --lib

# Contoh
cargo new belajar_rust
cd belajar_rust
```

### 3.2. Struktur Project yang Dihasilkan

```
belajar_rust/
├── Cargo.toml      # Manifes project (konfigurasi)
├── Cargo.lock      # Lock versi dependencies (dihasilkan otomatis)
├── .gitignore      # File yang diabaikan git
└── src/
    └── main.rs     # Kode sumber utama
```

### 3.3. Perintah Dasar cargo

```bash
# Kompilasi dan jalankan
cargo run

# Kompilasi saja (tidak menjalankan)
cargo build

# Komilasi untuk release (dioptimasi)
cargo build --release

# Jalankan tes
cargo test

# Periksa kode tanpa menghasilkan biner (cepat)
cargo check

# Membangun dokumentasi
cargo doc --open

# Membersihkan file build
cargo clean

# Menambah dependency
cargo add nama_crate

# Menampilkan daftar dependensi

## 4. Bab 3: rustc — Compiler Rust ⚙️

`rustc` adalah compiler Rust yang sebenarnya. Biasanya Anda menggunakan `cargo` yang memanggil `rustc` di balik layar, tetapi terkadang Anda perlu memanggilnya langsung.

### 4.1. Kompilasi Tunggal Berkas

```bash
# Kompilasi satu berkas
rustc main.rs

# Jalankan hasil kompilasi
./main
```

### 4.2. Opsi Penting rustc

```bash
# Output ke nama biner tertentu
rustc main.rs -o program_saya


## 5. Bab 4: clippy — Linter Kode Idiomatic 🐦

`clippy` adalah linter untuk Rust yang memberikan peringatan dan saran untuk menulis kode yang lebih idiomatic (menurut gaya Rust).

### 5.1. Pasang clippy

```bash
rustup component add clippy
```

### 5.2. Jalankan clippy

```bash
# Periksa seluruh project
cargo clippy

# Periksa dan perbaiki otomatis (jika memungkinkan)
cargo clippy --fix

# Periksa dengan semua lint (termasuk yang pedantic)
cargo clippy -- -D warnings
```

### 5.3. Contoh Output clippy


## 6. Bab 5: rustfmt — Pemformat Kode 🎨

`rustfmt` memformat kode Rust secara otomatis agar sesuai dengan gaya resmi Rust.

### 6.1. Pasang rustfmt

```bash
rustup component add rustfmt
```

### 6.2. Jalankan rustfmt

```bash
# Format seluruh project
cargo fmt

# Periksa apakah kode sudah diformat (tidak mengubah)
cargo fmt --check

# Format berkas tertentu
rustfmt src/main.rs

## 7. Bab 6: Anatomi Project Rust 🏗️

```
belajar_rust/
├── Cargo.toml          # Manifes: nama, versi, dependencies, edition
├── Cargo.lock          # Lock: versi eksak semua dependencies (dicomit ke git)
├── .gitignore          # Target/, *.rs.bak, dll.
├── src/
│   ├── main.rs         # Titik masuk executable
│   └── lib.rs          # Titik masuk library (jika --lib)
├── tests/              # Tes integrasi
│   └── integration_test.rs
├── benches/            # Benchmark
│   └── benchmark.rs
├── examples/           # Contoh program standalone
│   └── contoh.rs
└── target/             # Hasil build (diabaikan git)
    ├── debug/          # Build debug

## 8. Bab 7: Manajemen Dependencies 🔗

### 8.1. Menambah Dependency

```bash
# Melalui CLI
cargo add serde --features derive
cargo add tokio --features full

# Atau edit Cargo.tomx secara manual lalu jalankan cargo build
```

### 8.2. Menggunakan Dependency di Kode

```rust
// src/main.rs
use serde::{Serialize, Deserialize};
use rand::Rng;

#[derive(Serialize, Deserialize)]
struct Pengguna {
    nama: String,
    umur: u32,
}

fn main() {
    let mut rng = rand::thread_rng();
    let angka: u32 = rng.gen_range(1..=100);
    println!("Angka acak: {}", angka);
}
```

### 8.3. Fitur (Features) Dependency

Beberapa crate memiliki fitur opsional yang dapat diaktifkan:

```toml

## 9. Lampiran: Cheat Sheet Perintah 📋

| Perintah | Fungsi |
|----------|--------|
| `cargo new nama` | Buat project baru |
| `cargo run` | Kompilasi & jalankan |
| `cargo build` | Kompilasi saja |
| `cargo build --release` | Kompilasi dengan optimasi |
| `cargo check` | Periksa kompilasi (cepat, tanpa output) |
| `cargo test` | Jalankan semua tes |
| `cargo doc --open` | Buka dokumentasi di browser |
| `cargo clean` | Hapus folder target/ |
| `cargo add crate` | Tambah dependency |
| `cargo tree` | Lihat pohon dependensi |
| `cargo clippy` | Jalankan linter |
| `cargo fmt` | Format kode |
| `rustup update` | Update toolchain |
| `rustup doc` | Buka dokumentasi offline |

---

## 🎉 Selesai Bab 2

Anda sekarang memahami toolchain Rust lengkap: rustup, cargo, rustc, clippy, dan rustfmt. Lanjutkan ke:

- 🎓 **[Dokumen 3: Kurikulum Belajar Rust](03_kurikulum_rust.md)** — Peta belajar 8 minggu

Selamat menjelajah Rust! 🦀✨

[dependencies]
tokio = { version = "1", features = ["full", "macros", "rt-multi-thread"] }
serde = { version = "1", features = ["derive"] }
```

### 8.4. Dependency Lokal dan Git

```toml
# Dependency dari path lokal
mylib = { path = "../mylib" }

# Dependency dari Git
mylib = { git = "https://github.com/user/mylib", branch = "main" }
```

    └── release/        # Build release
```

```

### 6.3. Konfigurasi rustfmt (`rustfmt.toml`)

```toml
# rustfmt.toml di root project
max_width = 100
imports_granularity = "Crate"
group_imports = "StdExternalCrate"
```

```
warning: redundant clone
  --> src/main.rs:10:13
   |
10 |     let s2 = s1.clone();
   |             ^^^^^^^^^ help: remove this clone: `let s2 = s1;`
   |
   = note: `String` implements `Clone`, but cloning is unnecessary here
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#/redundant_clone
```

# Aktifkan semua peringatan
rustc main.rs -W warnings

# Optimasi release
rustc main.rs -O

# Lihat semua opsi
rustc --help
```

> **Catatan:** Untuk project dengan banyak berkas atau dependensi, selalu gunakan `cargo` bukan `rustc` langsung.

cargo tree
```

### 3.4. Anatomi `Cargo.toml`

```toml
[package]
name = "belajar_rust"
version = "0.1.0"
edition = "2021"
description = "Contoh project belajar Rust"
authors = ["Nama Anda <email@example.com>"]

[dependencies]
# Contoh menambah crate eksternal
rand = "0.8"
chrono = "0.4"

[dev-dependencies]
# Digunakan hanya saat testing
criterion = "0.5"
```

# Update semua toolchain
rustup update

# Lihat dokumentasi Rust secara offline
rustup doc
```

### 2.3. Channel Rust

| Channel | Stabilitas | Digunakan Untuk |
|---------|-----------|-----------------|
| **stable** | Stabil, direkomendasikan | Produksi dan pembelajaran |
| **beta** | Calon rilis | Pengujian fitur baru |
| **nightly** | Eksperimental, bisa berubah | Fitur unstable, development Rust itu sendiri |

Rust tidak hanya sekadar bahasa pemrograman — Rust adalah **eksosistem lengkap** dengan banyak alat yang bekerja sama:

| Alat | Fungsi | Analog |
|------|--------|--------|
| **rustup** | Memasang & mengelola versi Rust | Pengelola gudang peralatan |
| **cargo** | Build, test, package, run | Pabrik & manajemen rantai pasok |
| **rustc** | Kompilasi kode Rust ke biner | Mesin penggiling |
| **clippy** | Peringatan & saran perbaikan kode | Pemeriksa kualitas |
| **rustfmt** | Format kode secara otomatis | Penerjemah rapi |
