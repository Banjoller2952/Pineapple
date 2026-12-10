# 📖 Dokumen 1: Dasar Bahasa Rust — Ownership, Borrowing, Lifetimes

**Versi:** 1.0
**Tanggal:** 9 Desember 2026
**Lisensi:** MIT

> 🧭 **Trilogi Belajar Rust:**
> 1. 📖 **[Dokumen 1: Dasar Bahasa Rust — Ownership, Borrowing, Lifetimes](01_pengantar_rust.md)** *(Dokumen ini)*: Sintaks dasar, sistem ownership, borrowing, dan lifetime.
> 2. 🛠️ **[Dokumen 2: Build Tools — Cargo, rustc, rustup, clippy, fmt](02_build_tools.md)**: Toolchain Rust, package manager, dan cara build project.
> 3. 🎓 **[Dokumen 3: Kurikulum Belajar Rust Step-by-Step](03_kurikulum_rust.md)**: Peta belajar 8 minggu dari nol hingga advanced.

---

## 📋 Daftar Isi

1. [Prolog: Mengapa Rust?](#1-prolog-mengapa-rust)
2. [Bab 1: Hello World & Cargo](#2-bab-1-hello-world--cargo)
3. [Bab 2: Variabel, Tipe Data, & Kontrol Aliran](#3-bab-2-variabel-tipe-data--kontrol-aliran)
4. [Bab 3: Fungsi & Modularisasi](#4-bab-3-fungsi--modularisasi)
5. [Bab 4: Ownership — Jantung Rust](#5-bab-4-ownership---jantung-rust)
6. [Bab 5: Borrowing & Referensi](#6-bab-5-borrowing--referensi)
7. [Bab 6: Slice & String vs str](#7-bab-6-slice--string-vs-str)
8. [Bab 7: Struct & Enum](#8-bab-7-struct--enum)
9. [Bab 8: Pattern Matching](#9-bab-8-pattern-matching)
10. [Bab 9: Trait & Generik](#10-bab-9-trait--generik)
11. [Lampiran: Cheat Sheet](#11-lampiran-cheat-sheet)

---

## 1. Prolog: Mengapa Rust? 🦀

Rust adalah bahasa pemrograman sistem yang menawarkan **kecepatan C/C++ dengan keamanan memori Java/Python**, tanpa garbage collector.

| Fitur | C/C++ | Java/Python | Rust |
|-------|-------|-------------|------|
| Kecepatan | 🚀 Sangat Cepat | 🐢 Sedang | 🚀 Sangat Cepat |
| Keamanan Memori | ⚠️ Manual (berisiko) | ✅ GC (otomatis) | ✅ Ownership (compile-time) |
| Garbage Collector | ❌ Tidak ada | ✅ Ada | ❌ Tidak ada |
| Data Race | ⚠️ Rentan | ✅ Aman | ✅ Aman (compile-time) |

**Kunci Utama Rust: Ownership System.**  
Rust memastikan keamanan memori pada **waktu kompilasi**, bukan runtime. Tidak ada garbage collector yang mengganggu performa.

---

## 2. Bab 1: Hello World & Cargo 🎬

### 2.1. Membuat Project Baru

```bash
cargo new hello_rust
cd hello_rust
cargo run
```

Output:
```
Hello, world!
```

### 2.2. Anatomi `Cargo.toml`

```toml
[package]
name = "hello_rust"
version = "0.1.0"
edition = "2021"

[dependencies]
```

- `edition = "2021"`: Edisi Rust terbaru (2015, 2018, 2021)
- `[dependencies]`: Tempat menambahkan library eksternal (crates)

### 2.3. Struktur Project

```
hello_rust/
├── Cargo.toml      # Manifes project
├── Cargo.lock      # Lock versi dependencies (dihasilkan otomatis)
└── src/
    └── main.rs     # Kode sumber utama
```

---

## 3. Bab 2: Variabel, Tipe Data, & Kontrol Aliran 📊

### 3.1. Variabel & Mutabilitas

Secara default, variabel di Rust **immutable** (tidak bisa diubah).

```rust
let x = 5;      // immutable
x = 6;          // ERROR: tidak bisa diubah!

let mut y = 5;  // mutable
y = 6;          // OK
```

### 3.2. Tipe Data Dasar

```rust
// Integer (dengan ukuran yang bervariat)
let a: i32 = -42;       // signed 32-bit
let b: u64 = 100;       // unsigned 64-bit
let c: isize = 10;      // sized pointer (tergantung arsitektur)

// Floating point
let d: f64 = 3.14;

// Boolean
let e: bool = true;

// Character (Unicode)
let f: char = '🦀';

// String (heap-allocated, owned)
let g: String = String::from("Hello");

// String slice (immutable reference ke string literal)
let h: &str = "Hello";

## 4. Bab 3: Fungsi & Modularisasi ⚙️

### 4.1. Mendefinisikan Fungsi

```rust
fn tambah(a: i32, b: i32) -> i32 {
    a + b
}

fn kali(a: i32, b: i32) -> i32 {
    return a * b;
}

fn tanpa_retur() {
    println!("Fungsi ini tidak mengembalikan nilai");
}
```

### 4.2. Memanggil Fungsi

## 5. Bab 4: Ownership — Jantung Rust 🔒

Ownership adalah aturan inti Rust yang mengelola memori tanpa garbage collector.

### 5.1. Tiga Aturan Ownership

1. Setiap nilai di Rust punya **pemilik (owner)** yang berupa variabel.
2. Hanya boleh **satu pemilik** pada satu waktu.
3. Ketika pemilik keluar dari scope, nilai akan **dibuang (drop)**.

### 5.2. Contoh Ownership

```rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;  // Milik pindah (move) dari s1 ke s2
    
    // println!("{}", s1);  // ERROR: s1 tidak valid lagi!
    println!("{}", s2);   // OK: s2 adalah pemilik baru
} // s2 di-drop di sini, memori dibebaskan
```

### 5.3. Clone vs Move

Untuk tipe data yang di-stack (seperti integer), nilai akan **dicopy** otomatis:

```rust
let x = 5;

## 6. Bab 5: Borrowing & Referensi 🤝

Alih-alih mengambil milik data, Anda dapat **meminjamnya (borrow)** menggunakan referensi.

### 6.1. Referensi Immutable (`&`)

```rust
fn hitung_panjang(s: &String) -> usize {
    s.len()
}

fn main() {
    let s = String::from("hello");
    let len = hitung_panjang(&s);  // Pinjam s, tidak mengambil milik
    println!("Panjang '{}' adalah {}", s, len);  // s masih valid!
}
```

### 6.2. Referensi Mutable (`&mut`)

```rust
fn ubah(s: &mut String) {
    s.push_str(", world");
}

fn main() {
    let mut s = String::from("hello");
    ubah(&mut s);
    println!("{}", s);  // "hello, world"
}
```

### 6.3. Aturan Borrowing


## 7. Bab 6: Slice & String vs str 🍞

### 7.1. `String` vs `&str`

| | `String` | `&str` |
|---|----------|--------|
| Lokasi | Heap (miliknya) | Stack (referensi ke data lain) |
| Mutable | ✅ | ❌ |
| Digunakan untuk | Membangun/mengubah teks | Membaca teks, parameter fungsi |

```rust
let s1 = String::from("hello");  // Owned
let s2 = "world";                // String literal (&str)
let s3: &str = &s1[0..3];        // Slice dari String
```

### 7.2. String Slice


## 8. Bab 7: Struct & Enum 📦

### 8.1. Struct

```rust
struct Pengguna {
    aktif: bool,
    nama: String,
    email: String,
    umur: u32,
}

fn main() {
    let pengguna1 = Pengguna {
        aktif: true,
        nama: String::from("Budi"),
        email: String::from("budi@example.com"),
        umur: 25,
    };
    
    println!("Nama: {}", pengguna1.nama);
}
```

### 8.2. Tuple Struct & Unit Struct

```rust
struct Warna(i32, i32, i32);  // RGB
struct Titik;                  // Unit struct (tidak ada field)
```

### 8.3. Enum

```rust
enum Cuaca {
    Matahari,
    Hujan,
    Berangin,
    Suhu(i32),  // Enum dengan data (tuple variant)
}

fn main() {
    let hari_ini = Cuaca::Suhu(32);
    

## 9. Bab 8: Pattern Matching 🎯

`match` adalah kontrol aliran yang memaksa Anda menangani semua kasus (exhaustive).

```rust
enum TampilanKoin {
    SatuRatus,
    LimaRatus,
    Seribu,
}

fn nilai_koin(koin: TampilanKoin) -> u32 {
    match koin {
        TampilanKoin::SatuRatus => 100,
        TampilanKoin::LimaRatus => 500,
        TampilanKoin::Seribu => 1000,
    }
}

// if let untuk satu kasus saja

## 10. Bab 9: Trait & Generik 🧬

### 10.1. Trait (Interface)

```rust
trait Hewan {
    bunyi(&self) -> String;
}

struct Anjing;
struct Kucing;

impl Hewan for Anjing {
    fn bunyi(&self) -> String {
        String::from("Guk guk!")
    }
}

impl Hewan for Kucing {
    fn bunyi(&self) -> String {
        String::from("Meong!")
    }
}

fn biarkan_berbunyi(h: &impl Hewan) {
    println!("{}", h.bunyi());
}
```

### 10.2. Generik

```rust
fn terbesar<T: PartialOrd>(daftar: &[T]) -> &T {

## 11. Lampiran: Cheat Sheet 📝

| Konsep | Sintaks | Keterangan |
|--------|---------|------------|
| Variabel immutable | `let x = 5;` | Tidak bisa diubah |
| Variabel mutable | `let mut x = 5;` | Bisa diubah |
| Konstanta | `const X: i32 = 5;` | Selalu immutable, tipe wajib |
| Fungsi | `fn nama(param: T) -> R {}` | `-> R` boleh dihilangkan |
| Referensi | `&x` / `&mut x` | Pinjam data |
| Struct | `struct Nama { field: T }` | Grup data |
| Enum | `enum Nama { A, B(T) }` | Tipe data enumerasi |
| Match | `match x { A => _, _ => _ }` | Pattern matching |
| Option | `Some(T)` / `None` | Nilai opsi |
| Result | `Ok(T)` / `Err(E)` | Hasil operasi |
| Vector | `Vec<T>` | Array dinamis |
| String | `String` | Teks milik (heap) |
| String Slice | `&str` | Referensi teks |

---

## 🎉 Selesai Bab 1

Anda sekarang memahami dasar-dasar Rust termasuk Ownership dan Borrowing. Lanjutkan ke:

- 🛠️ **[Dokumen 2: Build Tools](02_build_tools.md)** — Memahami Cargo, rustc, dan toolchain
- 🎓 **[Dokumen 3: Kurikulum](03_kurikulum_rust.md)** — Peta belajar 8 minggu

Selamat belajar Rust! 🦀✨

    let mut terbesar = &daftar[0];
    for item in daftar {
        if item > terbesar {
            terbesar = item;
        }
    }
    terbesar
}
```

let opsi = Some(5);
if let Some(5) = opsi {
    println!("Dapat lima!");
}
```

    match hari_ini {
        Cuaca::Matahari => println!("Cerah!"),
        Cuaca::Hujan => println!("Bawa payung!"),
        Cuaca::Berangin => println!("Aman di dalam rumah!"),
        Cuaca::Suhu(t) if t > 30 => println!("Panas! {} derajat", t),
        Cuaca::Suhu(t) => println!("Sejuk. {} derajat", t),
    }
}
```

```rust
let s = String::from("hello world");
let hello = &s[0..5];   // "hello"
let world = &s[6..11];  // "world"
let semua = &s[..];     // "hello world" (seluruhnya)
```

Pada satu waktu, Anda HANYA boleh memilih **satu** dari kedua opsi ini:
- Satu referensi mutable (`&mut T`), **atau**
- Banyak referensi immutable (`&T`)

```rust
let mut s = String::from("hello");

let r1 = &s;  // OK
let r2 = &s;  // OK (banyak immutable)
// let r3 = &mut s;  // ERROR: tidak boleh mutable sementara ada immutable

println!("{} dan {}", r1, r2);
```

let y = x;      // x masih valid (Copy trait)
println!("{} {}", x, y);  // OK
```

Untuk tipe heap (seperti `String`), Anda perlu `clone()` secara eksplisit:

```rust
let s1 = String::from("hello");
let s2 = s1.clone();  // Duplikasi data di heap
println!("{} {}", s1, s2);  // Keduanya valid
```


```rust
fn main() {
    let hasil = tambah(5, 3);
    println!("5 + 3 = {}", hasil);
}
```

```

### 3.3. Kontrol Aliran

```rust
// if-else
let angka = 7;
if angka % 2 == 0 {
    println!("Genap");
} else {
    println!("Ganjil");
}

// loop
let mut hitung = 0;
loop {
    hitung += 1;
    if hitung == 3 {
        break;
    }
}

// while
while hitung > 0 {
    hitung -= 1;
}

// for (iterasi range)
for i in 1..=5 {
    println!("{}", i);
}

// match (pattern matching yang powerful)
let hasil = match angka {
    1 => "Satu",
    2 => "Dua",
    3 | 4 => "Tiga atau Empat",
    _ => "Lainnya",  // catch-all
};
```