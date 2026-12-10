# Latihan Minggu 1: Sintaks Dasar Rust

## Tujuan
Menguasai variabel, tipe data, kontrol aliran, dan fungsi di Rust.

## Soal Latihan

### Soal 1: Kalkulator Suhu
Buat program yang dapat mengonversi suhu antara Celsius, Fahrenheit, dan Kelvin. Pengguna memasukkan nilai suhu dan satuan asal, kemudian program menampilkan hasil konversi ke semua satuan lain.

### Soal 2: Deret Fibonacci
Buat program yang mencetak deret Fibonacci hingga suku ke-n (n diinput oleh pengguna). Gunakan loop dan variabel mutable.

### Soal 3: Cek Prima
Buat fungsi `apakah_prima(n: u32) -> bool` yang memeriksa apakah sebuah bilangan adalah prima. Gunakan `match` atau `if` untuk logika pemeriksaan.

### Soal 4: Tabel Perkalian
Buat program yang mencetak tabel perkalian 1 hingga 10 menggunakan nested loop.

## Kriteria Kelulusan
- Program kompilasi tanpa error (`cargo build` atau `cargo check`)
- Tidak ada warning borrow checker
- Menggunakan variabel `mut` hanya ketika diperlukan
- Output yang benar sesuai spesifikasi

## Cara Menjalankan

### Dari project utama (rekomendasi)
```bash
# Dari folder wifi_pineapple/rust/
cargo run --bin tebak_angka_simple
cargo run --bin kalkulator
```

### Solusi referensi
Jawaban lengkap ada di folder `exercises/solutions/`:
- `kalkulator_suhu.rs` — jawaban Soal 1
- `fibonacci.rs` — jawaban Soal 2
- `cek_prima.rs` — jawaban Soal 3
- `tabel_perkalian.rs` — jawaban Soal 4

### Template untuk mulai
Gunakan `exercises/week1_basics/template.rs` sebagai titik awal.