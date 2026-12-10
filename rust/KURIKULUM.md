# Peta Urutan Belajar Rust

Dokumen ringkas ini menjelaskan prasyarat dan urutan topik. Rincian latihan
delapan minggu ada di [03_kurikulum_rust.md](03_kurikulum_rust.md).

## Urutan yang disarankan

```text
Toolchain & Cargo
        ↓
Sintaks, tipe data, fungsi, kontrol alur
        ↓
Ownership, borrowing, dan slice
        ↓
Struct, enum, dan pattern matching
        ↓
Option, Result, dan koleksi
        ↓
Iterator, closure, trait, dan generik
        ↓
Smart pointer dan concurrency
        ↓
Async / macro / unsafe dan FFI (lanjutan, sesuai kebutuhan)
```

### 1. Toolchain dan Cargo

Pasang toolchain stable, buat project, dan jalankan `cargo run`. Cargo mengurus
build dan dependency sehingga pemula tidak perlu mengelola perintah compiler
sendiri.

### 2. Sintaks sebelum ownership

Kenali variabel, mutabilitas, tipe, fungsi, ekspresi, kondisi, dan loop. Ini
adalah kosakata yang diperlukan untuk membaca contoh ownership.

### 3. Ownership sebelum pointer dan concurrency

Pahami move, borrowing, dan slice sebelum mempelajari `Box`, `Rc`, `Arc`, atau
thread. Dengan begitu, compiler dan aturan berbagi data tidak terasa sebagai
konsep terpisah.

### 4. Tipe dan error handling sebelum proyek besar

Struct dan enum membantu memodelkan data. `Option` dan `Result` membantu
menyatakan keadaan yang mungkin kosong atau gagal tanpa menyembunyikan error.
Setelah itu, koleksi dan iterator dapat digunakan untuk mengolah data nyata.

### 5. Topik lanjutan bersifat pilihan

Async, macro, `unsafe`, dan FFI tidak harus dipelajari sekaligus ataupun oleh
setiap pemula. Pelajari sesuai tujuan proyek. `unsafe` tidak menghapus semua
aturan Rust; ia menuntut programmer menjaga kontrak keselamatan yang tidak dapat
dibuktikan compiler.

## Ukur kemajuan dengan praktik

- Buat program kecil tanpa menyalin seluruh solusi.
- Jalankan `cargo check` setelah perubahan.
- Baca pesan error dan jelaskan penyebabnya dengan kata sendiri.
- Tambahkan test untuk fungsi yang memiliki beberapa kemungkinan hasil.

Mulai dari [README](README.md), lalu ikuti
[kurikulum delapan minggu](03_kurikulum_rust.md).
