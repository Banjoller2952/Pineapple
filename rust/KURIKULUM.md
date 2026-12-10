# 🗺️ Kurikulum Belajar Bahasa Rust — Peta Arkitektur & Alasan Urutan

**Panduan Langkah Demi Langkah: Dari "Hello World" hingga Pemrograman Sistem Tingkat Lanjut dengan Rust**

Selamat datang! Dokumen ini dirancang khusus untuk memandu siapa pun — dari pemula yang baru pertama kali menyentuh bahasa pemrograman, hingga pengembang berpengalaman dari C/C++, Python, atau Java — dalam memahami **alur pembuatan dan penguasaan bahasa Rust secara logis, terstruktur, dan dengan alasan kuat di setiap tahapannya.**

---

## 🗺️ Peta Filosofi Pembelajaran: Piramida Bahasa

Memahami bahasa pemrograman sistem seperti Rust diibaratkan membangun sebuah gedung pencakar langit:

```
                      ┌─────────────────────────────┐
                      │   Tahap 8: Unsafe & FFI     │  ◄── Atap & Puncak (Sistem Operasi)
                      ├─────────────────────────────┤
                      │   Tahap 7: Macros & Meta    │  ◄── Lift & Otomatisasi (Metaprogramming)
                      ├─────────────────────────────┤
                      │   Tahap 6: Concurrency      │  ◄── Jaringan Interior (Thread, Async)
                      ├─────────────────────────────┤
                      │   Tahap 5: Smart Pointers   │  ◄── Pipa Air & Listrik (Manajemen Memori)
                      ├─────────────────────────────┤
                      │   Tahap 4: Error & Iter     │  ◄── Dinding & Pintu (Error Handling)
                      ├─────────────────────────────┤
                      │   Tahap 3: Struct & Enum    │  ◄── Tiang Pancang Data (Tipe Data)
                      ├─────────────────────────────┤
                      │   Tahap 2: Ownership        │  ◄── Fondasi Beton (Borrow Checker)
                      ├─────────────────────────────┤
                      │   Tahap 1: Sintaks Dasar    │  ◄── Pondasi (Variabel, Tipe, Kontrol)
                      ├─────────────────────────────┤
                      │   Tahap 0: Build Tools      │  ◄── Pabrik Semen & Peralatan (Cargo)
                      └─────────────────────────────┘
```

Jika Anda langsung membuat macro atau unsafe Rust tanpa memahami Ownership dan Borrowing (Tahap 2), kode Anda akan rapuh, sulit dibaca, dan dipenuhi error borrow checker yang membuat frustrasi.

Mari kita bedah setiap tahap secara terperinci: **Apa yang dipelajari, bagaimana caranya, dan MENGAPA tahapan itu wajib diletakkan di sana.**

---

## 🛠️ Tahap 0: Build Tools — Cargo, rustc, rustup


## 🧱 Tahap 1: Sintaks Dasar — Fondasi Bahasa

**Topik yang Dipelajari:**
- Variabel (`let`, `mut`, `const`)
- Tipe data (integer, float, bool, char, str, String)
- Kontrol aliran (`if`, `match`, `loop`, `while`, `for`)
- Fungsi (`fn`, parameter, return value)
- Komentar dan dokumentasi

## 🔒 Tahap 2: Ownership & Borrowing — Jantung Rust

**Topik yang Dipelajari:**
- Ownership (pemilihan data)
- Move semantics (pindah milik data)
- Borrowing (`&` referensi immutable, `&mut` referensi mutable)
- Lifetimes (`'a`, elided lifetimes)
- Slice (`&str`, `&[T]`)
- Borrow Checker (pemeriksa borrow pada waktu kompilasi)

### Mengapa Tahap Ini Dibuat Kedua?
Ini adalah **fitur utama yang membedakan Rust dari bahasa lain**. Tanpa pemahaman Ownership, Anda akan terus-menerus mendapat error borrow checker yang sulit dipahami. Semua fitur Rust lain (struct, concurrency, smart pointers) dibangun di atas dasar ini.

## 📦 Tahap 3: Tipe Data Terstruktur — Struct, Enum, Pattern Matching

**Topik yang Dipelajari:**
- `struct` dan `tuple struct`
- `enum` dan varian
- `impl` block (metode dan associated function)

## 🛡️ Tahap 4: Error Handling & Koleksi

**Topik yang Dipelajari:**
- `Result<T, E>` dan `Option<T>`
- Operator `?` (propagasi error)
- `panic!` dan `unwrap()`
- `Vec<T>`, `HashMap<K, V>`, `HashSet<T>`
- Iterator dan closures
- IntoIterator

### Mengapa Tahap Ini Dibuat Keempat?
Rust tidak memiliki exception seperti Java atau Python. Error ditangani secara eksplisit dengan `Result` dan `Option`. Anda memerlukan pemahaman Ownership (Tahap 2) untuk memahami mengapa `Result` dirancang seperti itu.

## 🧠 Tahap 5: Smart Pointers & Interior Mutability

**Topik yang Dipelajari:**
- `Box<T>` (alokasi heap)
- `Rc<T>` (reference counting single-thread)
- `Arc<T>` (reference counting multi-thread)

## 🔀 Tahap 6: Concurrency — Thread & Async

**Topik yang Dipelajari:**
- `std::thread` dan `std::sync::mpsc` (channel)
- `Send` dan `Sync` traits
- `Arc<Mutex<T>>` untuk shared state
- `tokio` crate untuk async/await
- `async`/`await`, `Future`, `Stream`

### Mengapa Tahap Ini Dibuat Keenam?
Rust menjamin keamanan concurrency pada waktu kompilasi (tidak ada data race). Ini mungkin hanya jika Anda telah memahami Ownership, Borrowing, dan Smart Pointers (Tahap 2 dan 5).

## 🔧 Tahap 7: Macros & Metaprogramming

**Topik yang Dipelajari:**
- Declarative macros (`macro_rules!`)
- Procedural macros (derive, attribute, function-like)
- Build scripts (`build.rs`)
- Conditional compilation (`cfg`)
- Code generation

### Mengapa Tahap Ini Dibuat Ketujuh?
Macros memungkinkan Anda menulis kode yang menghasilkan kode Rust lain. Anda perlu memahami sintaks Rust dan trait sebelum dapat menulis macro yang bermanfaat.

## ⚡ Tahap 8: Unsafe & FFI — Puncak Keahlian

**Topik yang Dipelajari:**
- `unsafe` block dan `unsafe fn`
- Raw pointer (`*const T`, `*mut T`)
- FFI (memanggil fungsi C dan library C)
- Interop dengan C library
- Membaca dan menulis ke memory mentah

### Mengapa Tahap Ini Dibuat Terakhir?
`unsafe` memungkinkan Anda melewati semua jaminan keamanan Rust. Ini hanya untuk kasus khusus (driver, embedded, FFI, optimasi ekstrim) dan **harus digunakan dengan sangat hati-hati**. Anda harus menguasai semua tahap sebelumnya sebelum menyentuh `unsafe`.

## 📚 Daftar Pustaka & Referensi

**Buku Wajib:**
- "The Rust Programming Language" (The Rust Book) - https://doc.rust-lang.org/book/
- "Rust by Example" - https://doc.rust-lang.org/rust-by-example/
- "The Rust Reference" - https://doc.rust-lang.org/reference/

**Tools:**
- rustup: https://rustup.rs/
- cargo: https://doc.rust-lang.org/cargo/
- clippy: https://doc.rust-lang.org/clippy/
- rustfmt: https://github.com/rust-lang/rustfmt

## 🎯 Panduan Memulai Belajar Hari Ini

1. Install Rust dengan `rustup`
2. Baca [01_pengantar_rust.md](01_pengantar_rust.md) untuk memulai dari nol
3. Baca [02_build_tools.md](02_build_tools.md) untuk memahami Cargo dan toolchain
4. Ikuti latihan di folder `exercises/` setiap minggu
5. Kunjungi `src/` untuk melihat contoh kode idiomatic

Selamat menjelajah dunia Rust! 🦀🚀✨
- `RefCell<T>` (interior mutability single-thread)
- `Mutex<T>` dan `RwLock<T>` (interior mutability multi-thread)
- `Cell<T>` dan `Atomic*`

### Mengapa Tahap Ini Dibuat Kelima?
Smart pointers memungkinkan Anda melempar Ownership secara sengaja dalam kasus khusus. Anda memerlukan pemahaman Ownership dan Borrowing (Tahap 2) sebelum menyentuh ini, karena smart pointer adalah "cabang" dari konsep Ownership.
- `match` dan destructuring
- `if let` dan `while let`
- Trait dan generik dasar

### Mengapa Tahap Ini Dibuat Ketiga?
Setelah memahami Ownership, Anda perlu mengetahui bagaimana menyusun data dan perilaku menjadi tipe data yang terstruktur. `enum` di Rust lebih powerful dibanding bahasa lain (algebraic data types).

### Mengapa Tahap Ini Nomor Satu?
Anda tidak bisa memahami Ownership sebelum tahu bagaimana variabel dideklarasikan dan fungsi dipanggil. Sintaks dasar adalah "abjad" yang dibutuhkan untuk membaca kalimat Rust.
Sebelum menulis satu baris kode Rust, Anda memahami **eksosistem tooling** Rust.

### Alat Utama:
- **`rustup`**: Pengelola toolchain Rust (memasang, mengupdate, dan beralih versi Rust)
- **`cargo`**: Build system dan package manager (seperti `make` + `npm` + `pip` sekaligus)
- **`rustc`**: Compiler Rust (melakukan kompilasi kode `.rs` menjadi biner)
- **`clippy`**: Linter untuk menulis kode Rust yang idiomatic
- **`rustfmt`**: Pemformat kode otomatis

### Mengapa Tahap Ini Paling Awal?
1. Rust tidak bisa dijalankan tanpa toolchain yang benar.
2. `cargo` mengelola dependencies, kompilasi, testing, dan dokumentasi — Anda tidak perlu mengetik perintah `rustc` panjang secara manual.
3. Setiap proyek Rust dimulai dengan `cargo new`.