# Kurikulum Belajar Rust Step-by-Step

Rencana ini cocok untuk pemula yang belum pernah memakai Rust. Durasi delapan
minggu adalah contoh ritme belajar, bukan jaminan semua topik langsung dikuasai.
Utamakan latihan kecil dan membaca pesan compiler.

## Ringkasan

| Minggu | Fokus | Hasil latihan |
|---|---|---|
| 1 | Instalasi, Cargo, variabel, tipe, fungsi | Program konversi suhu |
| 2 | Kondisi, loop, input, `match` | Kalkulator dan tebak angka |
| 3 | Ownership, move, borrowing, slice | Fungsi yang membaca dan mengubah teks |
| 4 | Struct, enum, method, pattern matching | Model produk dan status pesanan |
| 5 | `Option`, `Result`, `?`, koleksi | Program membaca dan merangkum data |
| 6 | Iterator, closure, trait, generik dasar | Pengolah daftar angka |
| 7 | Smart pointer, thread, dan channel | Counter berbagi data antar-thread |
| 8 | Async atau macro; `unsafe`/FFI pilihan lanjutan | Proyek kecil sesuai minat |

## Minggu 1-2: Dasar bahasa dan Cargo

Pelajari `let`, `mut`, tipe primitif, `String`, `&str`, fungsi, ekspresi,
kondisi, loop, dan input/output. Mulai dari
[contoh hello world](src/hello_world/main.rs), kemudian jalankan:

```text
cargo run --bin hello_world
cargo run --bin kalkulator
cargo run --bin tebak_angka
```

Latihan tambahan tersedia di [week1_basics](exercises/week1_basics/README.md).

## Minggu 3: Ownership dan borrowing

Pelajari perbedaan move dan `Copy`, kapan memakai `clone`, referensi `&T`,
referensi mutable `&mut T`, serta slice. Berlatih menjelaskan mengapa compiler
menerima atau menolak contoh sebelum mencoba memperbaikinya.

Jalankan `cargo run --bin ownership_demo` dan
`cargo run --bin borrowing_demo`. Latihan tertulis ada di
[week2_ownership](exercises/week2_ownership/README.md).

Lifetime adalah cara menyatakan hubungan masa berlaku referensi. Untuk pemula,
mulai dengan lifetime yang dapat disimpulkan compiler; pelajari anotasi eksplisit
setelah nyaman dengan referensi.

## Minggu 4: Tipe data

Pelajari struct, `impl`, enum yang membawa data, `match`, `if let`, dan
destructuring. Buat model kecil, misalnya produk dengan harga dan stok, lalu
tambahkan method untuk mengubah stok.

Jalankan `cargo run --bin struct_enum_demo` dan
`cargo run --bin trait_demo`.

## Minggu 5-6: Error, koleksi, dan abstraksi

Gunakan `Option<T>` untuk nilai opsional dan `Result<T, E>` untuk error yang
dapat ditangani. Pelajari `?` setelah memahami `match`. Lanjutkan dengan
`Vec<T>`, `HashMap<K, V>`, iterator, closure, trait, dan generik dasar.

Jalankan `cargo run --bin error_handling` dan
`cargo run --bin collections_iter`.

## Minggu 7-8: Materi lanjutan

Setelah nyaman dengan ownership, pelajari `Box<T>`, `Rc<T>`, `Arc<T>`,
`Mutex<T>`, thread, dan channel. Async/Tokio dan macro adalah jalur lanjutan
yang bisa dipelajari setelah fondasi dan error handling kuat.

`unsafe` dan FFI bukan target wajib pemula. Jangan membaca alamat sembarang atau
mendereferensikan pointer yang belum dibuktikan valid. Pelajari kontrak
keselamatan, dokumentasi API, dan platform target terlebih dahulu.

## Proyek akhir yang disarankan

Pilih proyek kecil yang menggabungkan konsep yang sudah dipelajari, misalnya
CLI pencatat tugas atau pengolah file teks. Pastikan project dapat dijalankan
dengan `cargo run`, diperiksa dengan `cargo check`, dan memiliki beberapa test.

Lihat [README](README.md) untuk quickstart dan struktur project.
