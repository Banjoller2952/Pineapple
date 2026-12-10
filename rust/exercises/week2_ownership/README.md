# Latihan Minggu 2: Ownership & Borrowing

## Tujuan
Memahami Ownership, Move Semantics, Borrowing, dan Lifetime di Rust.

## Soal Latihan

### Soal 1: Move vs Clone
Buat program yang menunjukkan perbedaan antara move dan clone pada `String`. Buat dua variabel `String`, pindahkan salah satu ke variabel lain, dan coba akses variabel asli (harusnya error). Kemudian gunakan `.clone()` untuk membuat duplikasi.

### Soal 2: Fungsi dengan Borrowing
Buat fungsi `hitung_panjang(teks: &String) -> usize` yang mengembalikan panjang string tanpa mengambil miliknya. Buat juga fungsi `ubah_teks(teks: &mut String)` yang menambahkan kata di akhir string.

### Soal 3: Struct dengan Lifetime
Buat struct `Kutipan<'a>` yang menyimpan referensi ke string slice dengan lifetime `'a`. Implementasikan fungsi yang membuat `Kutipan` dari string literal.

### Soal 4: Vektor dan Ownership
Buat program yang memindahkan elemen dari satu `Vec<String>` ke `Vec<String>` lain menggunakan `move`. Pastikan vektor aslinya kosong setelah pemindahan.

## Kriteria Kelulusan
- Tidak ada error borrow checker
- Pemahaman jelas tentang kapan data dipindahkan (move) dan kapan dipinjam (borrow)
- Menggunakan `&T` untuk immutable borrow dan `&mut T` untuk mutable borrow

## Cara Menjalankan
```bash
cargo run --bin ownership_demo
cargo run --bin borrowing_demo
```