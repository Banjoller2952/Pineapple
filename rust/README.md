# Belajar Rust dari Nol

Folder ini berisi materi berbahasa Indonesia dan satu project Cargo dengan
contoh program kecil. Tidak diperlukan pengalaman Rust sebelumnya.

## Mulai di Windows

1. Pasang Rust melalui <https://www.rust-lang.org/tools/install> dengan
   installer `rustup-init.exe`, lalu buka terminal baru.
2. Dari folder ini, jalankan:

   ```text
   cargo run --bin hello_world
   ```

3. Periksa project dan semua binary:

   ```text
   cargo check --all-targets
   ```

Build pertama mengunduh dependency dari internet. Untuk Linux/macOS, petunjuk
instalasi tersedia di situs Rust yang sama.

## Urutan membaca

1. [Pengantar Rust](01_pengantar_rust.md) — sintaks dan konsep inti.
2. [Build tools](02_build_tools.md) — rustup, Cargo, compiler, dan formatter.
3. [Kurikulum delapan minggu](03_kurikulum_rust.md) — topik dan latihan.
4. [Peta urutan belajar](KURIKULUM.md) — alasan dan prasyarat tiap tahap.
5. [Panduan Error Compiler](COMMON_ERRORS.md) — error yang sering ditemui pemula dan cara mengatasinya.

## Struktur project

- `Cargo.toml` mendaftarkan binary latihan dan dependency.
- `src/hello_world/` berisi program pertama.
- `src/minggu1/` hingga `src/minggu8/` berisi contoh per topik.
- `exercises/week1_basics/` dan `exercises/week2_ownership/` berisi soal
  latihan. Materi latihan untuk minggu berikutnya dapat dilengkapi bertahap.

Contoh dijalankan dari folder ini, misalnya:

```text
cargo run --bin hello_world
cargo run --bin tebak_angka_simple
cargo run --bin ownership_demo
cargo run --bin error_handling
```

Gunakan `cargo run --bin` diikuti nama binary yang terdaftar di `Cargo.toml`.
Folder `examples/` belum berisi program; contoh yang tersedia berada di `src/`.
