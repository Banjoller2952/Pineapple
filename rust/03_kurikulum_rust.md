# 🎓 Dokumen 3: Kurikulum Belajar Rust Step-by-Step (8 Minggu)

**Versi:** 1.0
**Tanggal:** 9 Desember 2026
**Lisensi:** MIT

> 🧭 **Trilogi Belajar Rust:**
> 1. 📖 **[Dokumen 1: Dasar Bahasa Rust](01_pengantar_rust.md)**: Sintaks dasar, Ownership, Borrowing.
> 2. 🛠️ **[Dokumen 2: Build Tools](02_build_tools.md)**: Toolchain Rust, Cargo, dan cara build project.
> 3. 🎓 **[Dokumen 3: Kurikulum Belajar Rust](03_kurikulum_rust.md)** *(Dokumen ini)*: Peta belajar 8 minggu dari nol hingga advanced.

---

## 🗺️ Ringkasan 8 Minggu

| Minggu | Tema | Fokus Utama |
|--------|------|-------------|
| **1** | Sintaks Dasar | Variabel, tipe data, kontrol aliran, fungsi |
| **2** | Ownership & Borrowing | Move, borrow, lifetime, slice |
| **3** | Struct, Enum & Trait | Tipe data terstruktur, pattern matching |

## 📅 Minggu 1: Sintaks Dasar

### Tujuan
Memahami sintaks dasar Rust, variabel, tipe data, kontrol aliran, dan fungsi.

### Topik
- [ ] Install Rust via rustup
- [ ] `cargo new`, `cargo run`, `cargo build`
- [ ] Variabel (`let`, `mut`, `const`)
- [ ] Tipe data: integer, float, bool, char, str, String
- [ ] Kontrol aliran: `if`, `match`, `loop`, `while`, `for`
- [ ] Fungsi: `fn`, parameter, return value, expressive return
- [ ] Komentar dan dokumentasi (`///`, `//!`)

### Latihan Praktikum
1. Buat program "Kalkulator Sederhana" yang bisa melakukan +, -, *, /
2. Buat program "Tebak Angka" (guessing game) dengan input pengguna
3. Buat program konversi suhu (Celsius ↔ Fahrenheit ↔ Kelvin)

### Contoh Kode: Tebak Angka
```rust
use std::io;
use rand::Rng;

fn main() {
    println!("Tebak angka antara 1 dan 100!");
    let rahasia = rand::thread_rng().gen_range(1..=100);

    loop {
        println!("Masukkan tebakan Anda:");
        let mut tebakan = String::new();
        io::stdin().read_line(&mut tebakan).unwrap();

        let tebakan: u32 = match tebakan.trim().parse() {
            Ok(angka) => angka,
            Err(_) => continue,
        };

        match tebakan.cmp(&rahasia) {
            std::cmp::Ordering::Less => println!("Terlalu kecil!"),
            std::cmp::Ordering::Greater => println!("Terlalu besar!"),
            std::cmp::Ordering::Equal => {
                println!("Benar! Angkanya adalah {}", rahasia);
                break;
            }

## 📅 Minggu 2: Ownership & Borrowing

### Tujuan
Memahami jantung Rust: Ownership, Move, Borrow, dan Lifetime.

### Topik
- [ ] Tiga aturan Ownership
- [ ] Move semantics (pindah milik)
- [ ] Borrowing: `&T` (immutable) dan `&mut T` (mutable)
- [ ] Borrow Checker dan error yang umum
- [ ] Slice: `&str`, `&[T]`
- [ ] Copy trait vs Clone trait
- [ ] Lifetime dasar (`'a`) dan elided lifetime

### Latihan Praktikum
1. Buat fungsi yang mengambil `String` dan mengembalikan panjangnya tanpa mengambil milik
2. Buat struct yang menyimpan referensi ke data lain dengan lifetime yang tepat
3. Implementasikan fungsi `pertama_kalimat(teks: &str) -> &str` yang mengembalikan slice dari input

### Contoh Kode: Borrowing
```rust
fn ubah_nama(nama: &mut String) {
    nama.push_str(" (Diedit)");
}

fn tampilkan_nama(nama: &String) {
    println!("Nama: {}", nama);
}


## 📅 Minggu 3: Struct, Enum & Trait

### Tujuan
Memahami tipe data terstruktur, pattern matching, dan trait (interface Rust).

### Topik
- [ ] `struct` dan `tuple struct`
- [ ] `impl` block (metode & associated function)
- [ ] `enum` dan varian (termasuk dengan data)
- [ ] `match` dan destructuring
- [ ] `if let` dan `while let`
- [ ] `trait` dan implementasi trait untuk tipe lain
- [ ] Generik dasar (`<T>`)

### Latihan Praktikum
1. Buat enum `StatusOrder` (Pending, Dikirim, Diterima, Dibatalkan) dengan metode `tampilkan_status()`
2. Buat struct `Produk` dengan field `nama`, `harga`, `stok`, dan metode `kurangi_stok(jumlah: u32) -> Result<(), String>`
3. Implementasi trait `Ringkasan` untuk struct `Produk` dan `Pelanggan`

### Contoh Kode: Trait & Generik
```rust
trait Ringkasan {
    fn ringkas(&self) -> String;
}

struct Produk {
    nama: String,
    harga: u32,
}

impl Ringkasan for Produk {
    fn ringkas(&self) -> String {

## 📅 Minggu 4: Error Handling & Koleksi

### Tujuan
Memahami cara Rust menangani error tanpa exception, dan bekerja dengan koleksi data.

### Topik
- [ ] `Result<T, E>` dan `Option<T>`
- [ ] Operator `?` untuk propagasi error
- [ ] `panic!`, `unwrap()`, `expect()`
- [ ] `Vec<T>`, `HashMap<K, V>`, `HashSet<T>`
- [ ] Iterator dan `Iterator` trait
- [ ] Closures dan `Fn`, `FnMut`, `FnOnce`
- [ ] IntoIterator dan `for` loop

### Latihan Praktikum
1. Buat fungsi pembagian yang mengembalikan `Result<f64, String>` (handle pembagian dengan nol)
2. Buat program yang membaca file dan menghitung jumlah kata, dengan penanganan error file tidak ditemukan
3. Implementasikan iterator khusus yang menghasilkan bilangan Fibonacci

### Contoh Kode: Error Handling
```rust
use std::fs::File;
use std::io::{self, Read};

fn baca_file(path: &str) -> Result<String, io::Error> {
    let mut file = File::open(path)?;  // ? operator propagasi error
    let mut isi = String::new();
    file.read_to_string(&mut isi)?;
    Ok(isi)
}


## 📅 Minggu 5: Smart Pointers & Concurrency

### Tujuan
Memahami manajemen memori canggih dan pemrograman bersamaan (concurrency) yang aman di Rust.

### Topik
- [ ] `Box<T>` untuk alokasi heap
- [ ] `Rc<T>` untuk reference counting (single-thread)
- [ ] `Arc<T>` untuk reference counting (multi-thread)
- [ ] `RefCell<T>` untuk interior mutability (single-thread)
- [ ] `Mutex<T>` dan `RwLock<T>` untuk interior mutability (multi-thread)
- [ ] `std::thread` dan `std::sync::mpsc` (channel)
- [ ] Traits `Send` dan `Sync`

### Latihan Praktikum
1. Buat program multi-thread yang menghitung jumlah prima dalam rentang besar menggunakan channel untuk hasil
2. Buat shared counter dengan `Arc<Mutex<i32>>` yang diakses banyak thread
3. Implementasikan struct `Node` untuk linked list menggunakan `Box` dan `Option`

### Contoh Kode: Concurrency
```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter_clone = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter_clone.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);

## 📅 Minggu 6: Async & Tokio

### Tujuan
Memahami pemrograman asinkron di Rust dengan async/await dan runtime Tokio.

### Topik
- [ ] `async`/`await` dan `Future`
- [ ] Tokio runtime (`#[tokio::main]`)
- [ ] `tokio::spawn` untuk tugas async
- [ ] `tokio::net::TcpListener` dan `TcpStream`
- [ ] `tokio::sync::Mutex` untuk shared state async
- [ ] Stream dan `StreamExt`

### Latihan Praktikum
1. Buat HTTP server sederhana dengan Tokio yang merespon "Hello, World!"
2. Buat client async yang mengambil data dari API publik (misal: JSONPlaceholder)
3. Buat program yang menjalankan banyak tugas HTTP secara paralel dengan `tokio::join!`

### Contoh Kode: Async HTTP Server
```rust
use tokio::net::TcpListener;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("Server berjalan di http://127.0.0.1:8080");

    loop {
        let (mut socket, _) = listener.accept().await?;
        tokio::spawn(async move {
            let mut buf = [0; 1024];
            let _ = socket.read(&mut buf).await;
            let response = "HTTP/1.1 200 OK\r\nContent-Length: 13\r\n\r\nHello, World!";
            let _ = socket.write_all(response.as_bytes()).await;
        });
    }

## 📅 Minggu 7: Macros & Metaprogramming

### Tujuan
Memahami cara menulis kode yang menghasilkan kode Rust lain (macros).

### Topik
- [ ] Declarative macros (`macro_rules!`)
- [ ] Procedural macros: derive, attribute, function-like
- [ ] Build scripts (`build.rs`)
- [ ] Conditional compilation (`cfg`)
- [ ] Code generation dengan proc-macro

### Latihan Praktikum
1. Buat macro `log_dari!` yang mencetak pesan dengan nama fungsi dan baris otomatis
2. Buat derive macro sederhana yang menghasilkan implementasi trait `Hello` dengan `fn sapa() -> String`
3. Buat build script yang menghasilkan konstanta dari file konfigurasi

### Contoh Kode: macro_rules!
```rust
macro_rules! log_dari {
    ($($arg:tt)*) => {
        println!("[{}:{}] {}", file!(), line!, format_args!($($arg)*))
    };
}

## 📅 Minggu 8: Unsafe & FFI

### Tujuan
Memahami `unsafe` Rust dan cara berinteraksi dengan library C (FFI).

### Topik
- [ ] `unsafe` block dan `unsafe fn`
- [ ] Raw pointer: `*const T` dan `*mut T`
- [ ] Membaca dan menulis ke memory mentah
- [ ] FFI: memanggil fungsi C dari Rust
- [ ] Membuat library Rust yang bisa dipanggil C (`#[no_mangle]`, `extern "C"`)
- [ ] Kapan menggunakan `unsafe` dan kapan tidak

### Latihan Praktikum
1. Buat fungsi `unsafe` yang membaca alamat memori tertentu dan mencetak nilainya
2. Buat program Rust yang memanggil fungsi `printf` dari libc C
3. Buat fungsi Rust yang diekspor untuk dipanggil dari program C

### Contoh Kode: FFI ke C
```rust
use std::ffi::CString;
use std::os::raw::c_int;

extern "C" {
    fn printf(format: *const i8, ...) -> c_int;
}

fn main() {
    let pesan = CString::new("Halo dari Rust via FFI!\n").unwrap();
    unsafe {
        printf(pesan.as_ptr());
    }
}
```

> ⚠️ **Peringatan:** `unsafe` melewati semua jaminan keamanan Rust. Gunakan hanya ketika benar-benar diperlukan (driver, embedded, FFI, optimasi ekstrim).

---

## 🏁 Capaian Akhir 8 Minggu

Setelah menyelesaikan 8 minggu ini, Anda diharapkan mampu:

1. ✅ Menulis kode Rust yang idiomatic dan aman
2. ✅ Memahami Ownership, Borrowing, dan Lifetime
3. ✅ Mengelola project dengan Cargo
4. ✅ Menangani error dengan `Result` dan `Option`
5. ✅ Membuat program concurrent dan async
6. ✅ Menggunakan smart pointers untuk manajemen memori canggih
7. ✅ Menulis macro dan prosedural macro
8. ✅ Berinteraksi dengan library C melalui FFI

---

## 📚 Referensi & Sumber Belajar

### Buku Wajib
- **The Rust Programming Language** (The Rust Book): https://doc.rust-lang.org/book/
- **Rust by Example**: https://doc.rust-lang.org/rust-by-example/
- **The Rust Reference**: https://doc.rust-lang.org/reference/
- **Asynchronous Programming in Rust**: https://rust-lang.github.io/async-book/

### Alat
- **rustup**: https://rustup.rs/
- **cargo**: https://doc.rust-lang.org/cargo/
- **clippy**: https://doc.rust-lang.org/clippy/
- **rustfmt**: https://github.com/rust-lang/rustfmt

### Comunitas
- **Rust Indonesia**: Discord/Telegram grup pengguna Rust Indonesia
- **Rust Users Forum**: https://users.rust-lang.org/
- **Rust Lang Discord**: https://discord.gg/rust-lang

---

## 🎉 Selamat!

Anda telah menyelesaikan kurikulum belajar Rust 8 minggu. Selamat menjelajah dunia Rust yang luas dan menarik! 🦀🚀✨

**Langkah selanjutnya yang disarankan:**
- Kontribusi ke open-source Rust (cari issue dengan label "good first issue")
- Buat project pribadi (CLI tool, web server, atau game sederhana)
- Pelajari crates populer: serde, tokio, clap, anyhow, thiserror, tracing


fn main() {
    log_dari!("Halo dari main!");
    log_dari!("Nilai x adalah {}", 42);
}
```

}
```

### Dependensi
```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Hasil: {}", *counter.lock().unwrap());  // 10
}
```

fn main() {
    match baca_file("data.txt") {
        Ok(isi) => println!("Isi file: {}", isi),
        Err(e) => println!("Gagal baca file: {}", e),
    }
}
```

        format!("{} - Rp {}", self.nama, self.harga)
    }
}

fn tampilkan_ringkasan<T: Ringkasan>(item: &T) {
    println!("{}", item.ringkas());
}
```

fn main() {
    let mut nama = String::from("Budi");
    tampilkan_nama(&nama);      // Pinjam immutable
    ubah_nama(&mut nama);       // Pinjam mutable
    tampilkan_nama(&nama);      // Pinjam immutable lagi
}
```

        }
    }
}
```

### Dependensi untuk Latihan
```toml
[dependencies]
rand = "0.8"
```

| **4** | Error Handling & Koleksi | Result, Option, Vec, HashMap, Iterator |
| **5** | Smart Pointers & Concurrency | Box, Rc, Arc, Mutex, Thread |
| **6** | Async & Tokio | Future, async/await, Tokio runtime |
| **7** | Macros & Metaprogramming | macro_rules!, derive macros, build script |
| **8** | Unsafe & FFI | Raw pointer, unsafe, FFI ke C |
