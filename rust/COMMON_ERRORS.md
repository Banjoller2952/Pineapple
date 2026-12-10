# Panduan Error Compiler Rust untuk Pemula

Rust memiliki pesan error yang sangat detail dan membantu. Jangan takut kalau ada error — itu berarti compiler sedang membantu Anda!

Berikut error yang sering ditemui pemula dan cara mengatasinya:

---

## 1. `cannot borrow `x` as mutable because it is borrowed as immutable`

**Penyebab:** Anda mencoba mengubah data yang sedang dipinjam secara immutable.

**Contoh error:**
```rust
let s = String::from("hello");
let r1 = &s;        // immutable borrow
let r2 = &mut s;    // ❌ ERROR: tidak boleh mutable borrow saat ada immutable borrow
```

**Solusi:** Pastikan immutable borrow sudah selesai sebelum mutable borrow:

```rust
let mut s = String::from("hello");
let r1 = &s;
println!("{}", r1);  // r1 sudah tidak digunakan lagi di sini

let r2 = &mut s;     // ✅ OK
r2.push_str(" world");
```

---

## 2. `value borrowed here after move`

**Penyebab:** Variabel tipe heap (seperti `String`) dipindahkan ke variabel lain, lalu digunakan lagi.

**Contoh error:**
```rust
let s1 = String::from("hello");
let s2 = s1;        // Milik pindah dari s1 ke s2
println!("{}", s1); // ❌ ERROR: s1 sudah tidak valid
```

**Solusi:** Gunakan `.clone()` untuk membuat duplikasi:

```rust
let s1 = String::from("hello");
let s2 = s1.clone(); // s1 dan s2 keduanya valid
println!("{}", s1);
```

---

## 3. `mismatched types`

**Penyebab:** Tipe data tidak cocok (misalnya mencoba menambahkan `String` dengan `&str`).

**Contoh error:**
```rust
let s = String::from("Hello");
let x = s + " World"; // ❌ ERROR: String + &str
```

**Solusi:** Konversi ke tipe yang sama:

```rust
let s = String::from("Hello");
let x = s + " World".to_string(); // ✅ OK
// atau
let x = format!("{} {}", s, "World");
```

---

## 4. `unused variable`

**Penyebab:** Variabel dideklarasikan tapi tidak digunakan.

**Contoh error:**
```rust
let x = 5;  // ⚠️ Warning: unused variable
```

**Solusi:** Gunakan variabelnya atau beri awalan underscore:

```rust
let _x = 5;  // ✅ Tidak ada warning
```

---

## 5. `expected type, found another type`

**Penyebab:** Fungsi mengembalikan tipe yang berbeda dengan yang diharapkan.

**Contoh error:**
```rust
fn tambah(a: i32, b: i32) -> i32 {
    a + b  // OK: i32
}

fn kali(a: i32, b: i32) -> i32 {
    a * b  // OK
}

fn bagi(a: i32, b: i32) -> i32 {
    if b == 0 {
        return "error"; // ❌ ERROR: mengembalikan &str bukan i32
    }
    a / b
}
```

**Solusi:** Gunakan `Result<T, E>` untuk mengembalikan nilai atau error:

```rust
fn bagi(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err(String::from("Tidak boleh bagi nol"));
    }
    Ok(a / b)
}
```

---

## 6. `expected expression, found statement`

**Penyebab:** Menambahkan titik koma (`;`) pada ekspresi terakhir yang seharusnya mengembalikan nilai.

**Contoh error:**
```rust
fn kuadrat(x: i32) -> i32 {
    x * x;  // ❌ ERROR: titik koma membuatnya statement, bukan expression
}
```

**Solusi:** Hapus titik koma pada baris terakhir:

```rust
fn kuadrat(x: i32) -> i32 {
    x * x  // ✅ OK: expression, nilai dikembalikan
}
```

---

## 7. `cannot find crate `rand``

**Penyebab:** Crate `rand` belum ditambahkan ke `Cargo.toml`.

**Solusi:** Tambahkan ke `[dependencies]` di `Cargo.toml`:

```toml
[dependencies]
rand = "0.8"
```

Lalu jalankan `cargo build` atau `cargo run`.

---

## 8. `binary not found`

**Penyebab:** Nama binary tidak terdaftar di `Cargo.toml` atau file path salah.

**Solusi:** Periksa `[[bin]]` di `Cargo.toml` dan pastikan file sumber ada di path yang disebutkan.

---

## Tips Umum untuk Pemula

1. **Baca pesan error dari atas ke bawah** — baris pertama biasanya menunjukkan lokasi error.
2. **Pesan error Rust biasanya menyertakan saran perbaikan** — baca dengan teliti.
3. **Gunakan `cargo check`** untuk memeriksa kode tanpa menghasilkan biner (lebih cepat dari `cargo build`).
4. **Jangan takut error** — Rust compiler adalah guru yang sangat baik, ia akan mengajari Anda saat membuat kesalahan.

---

## Cara Membaca Pesan Error

```
error[E0382]: borrow of moved value: `s1`
  --> src/main.rs:5:16
   |
3  |     let s1 = String::from("hello");
   |         ----- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
4  |     let s2 = s1;
   |             -- value moved here
5  |     println!("{}", s1);
   |                 ^^^^ value borrowed here after move
```

- `E0382` adalah kode error yang bisa dicari di dokumentasi Rust.
- `value moved here` menandakan baris mana data dipindahkan.
- `value borrowed here after move` menandakan baris mana error terjadi.

Selamat belajar! 🦀