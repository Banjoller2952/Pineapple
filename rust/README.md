# 🦀 WiFi Pineapple Rust Curriculum — Belajar Bahasa Rust dari Nol

**Versi:** 1.0 (Rust Learning Curriculum)
**Lokasi:** `wifi_pineapple/rust/`
**Tujuan:** Kurikulum belajar bahasa Rust, build tools (Cargo, rustc, rustup), dan konsep pemrograman sistem modern.
**Lisensi:** MIT

---

## 📁 Struktur Direktori

```text
wifi_pineapple/rust/
├── 01_pengantar_rust.md       # 📖 Dokumen 1: Dasar Bahasa Rust (Ownership, Borrowing, Lifetimes)
├── 02_build_tools.md          # 🛠️ Dokumen 2: Build Tools (Cargo, rustc, rustup, clippy, fmt)
├── 03_kurikulum_rust.md       # 🎓 Dokumen 3: Kurikulum Belajar Rust Step-by-Step
├── KURIKULUM.md               # 🗺️ Peta belajar terstruktur dengan alasan mengapa urutannya begitu
├── README.md                  # 📋 Panduan ini
├── Cargo.toml                 # ⚙️ Manifest contoh project Rust
├── src/                       # 💻 Contoh kode sumber Rust (idiomatic, bukan terjemahan C)
│   ├── hello_world/
│   ├── ownership_borrowing/
│   ├── structs_enums_patterns/
│   ├── error_handling/
│   ├── collections_iterators/
│   ├── smart_pointers/
│   ├── concurrency_threads/
│   ├── macros_metaprogramming/
│   └── unsafe_ffi/
├── examples/                  # 🎓 Program standalone untuk latihan
│   ├── guessing_game.rs
│   ├── web_server_basic.rs
│   └── cli_tool.rs
└── exercises/                 # ✏️ Latihan praktikum untuk peserta
    ├── week1_basics/
    ├── week2_ownership/
    └── week3_concurrency/
```

---

## 🗺️ Filosofi Kurikulum

Belajar Rust ibarat belajar memacu mobil manual dengan sistem kevlar yang mencegah kecelakaan sebelum terjadi:

| Tahap | Fokus | Analog |
|-------|-------|--------|
| **Minggu 1** | Sintaks dasar, variabel, tipe data, kontrol aliran | Belajar menyalakan mesin dan rem |
| **Minggu 2** | Ownership, Borrowing, Lifetimes | Memahami sistem pengemudi yang aman (tidak ada tabrakan memori) |
| **Minggu 3** | Struct, Enum, Pattern Matching, Traits | Merakit bagian-bagian mobil secara modular |
| **Minggu 4** | Error Handling, Collections, Iterators | Mengoperasikan mobil di jalan raya nyata |
| **Minggu 5** | Smart Pointers (Box, Rc, Arc, RefCell), Interior Mutability | Sistem keamanan canggih (airbag, ABS) |
| **Minggu 6** | Concurrency, Threads, Channels, Async/Await | Mengemudi multi-lane dengan lalu lintas padat |
| **Minggu 7** | Macros, Metaprogramming, Build Scripts | Modifikasi dan pabrikan kendaraan |
| **Minggu 8** | Unsafe, FFI, Sistem Operasi Low-Level | Balap di lintas drawar (mode pakar) |

---

## ⚡ Quickstart

### 1. Install Rust
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### 2. Buat project baru
```bash
cargo new belajar_rust
cd belajar_rust
cargo run
```

### 3. Jalankan contoh di folder ini
```bash
cargo run --example guessing_game
```

---

## 🛡️ Catatan

Kurikulum ini dirancang untuk pemula maupun pengembang yang berpindah dari C/C++, Python, atau Java. Semua contoh kode di `src/` dan `examples/` ditulis dalam **idiomatic Rust**, bukan terjemahan langsung dari kode C.

Selamat belajar Rust! 🦀✨