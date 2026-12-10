# Pengantar Rust: Belajar dari Nol

Panduan ini ditujukan untuk pembaca yang belum pernah memakai Rust. Tidak perlu
hafal semua sintaks sekaligus: jalankan contoh, ubah sedikit, lalu amati pesan
compiler.

## Urutan belajar

1. Pasang Rust dan kenali Cargo di [02_build_tools.md](02_build_tools.md).
2. Pelajari sintaks, fungsi, dan kontrol alur.
3. Pelajari ownership, borrowing, dan slice.
4. Lanjutkan ke struct, enum, dan penanganan error.
5. Ikuti latihan pada [03_kurikulum_rust.md](03_kurikulum_rust.md).

## 1. Program pertama

Buat project dengan `cargo new halo_rust`, masuk ke foldernya, lalu jalankan
`cargo run`. Cargo membuat `src/main.rs` seperti ini:

```rust
fn main() {
    println!("Halo, Rust!");
}
```

`fn main()` adalah titik masuk program. `println!` adalah macro untuk mencetak
teks dan menambahkan baris baru.

## 2. Variabel dan tipe data

Variabel tidak dapat diubah kecuali dideklarasikan dengan `mut`:

```rust
fn main() {
    let nama = "Ayu";
    let mut skor: u32 = 0;
    skor += 10;

    println!("{nama} mendapat {skor}");
}
```

Tipe yang sering dijumpai:

| Tipe | Contoh | Kegunaan |
|---|---|---|
| `i32`, `u32` | `-5`, `10` | Bilangan bulat bertanda / tanpa tanda |
| `f64` | `3.14` | Bilangan pecahan |
| `bool` | `true` | Nilai benar atau salah |
| `char` | `'🦀'` | Satu karakter Unicode |
| `String` | `String::from("halo")` | Teks yang dimiliki dan dapat diubah |
| `&str` | `"halo"` | Tampilan teks yang dipinjam |

`String` memiliki buffer teks yang dapat tumbuh; `&str` adalah referensi ke
rentang teks, misalnya string literal atau bagian dari `String`. Jangan
menganggap `&str` selalu menunjuk ke data di stack.

## 3. Fungsi dan kontrol alur

```rust
fn tambah(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let hasil = tambah(2, 3);

    if hasil > 4 {
        println!("Lebih dari empat");
    } else {
        println!("Empat atau kurang");
    }

    for angka in 1..=hasil {
        println!("{angka}");
    }
}
```

Ekspresi terakhir dalam fungsi menjadi nilai kembali jika tidak diakhiri titik
koma. Rust juga menyediakan `loop`, `while`, dan `match`; `match` harus
menangani semua kemungkinan nilai.

## 4. Ownership dan borrowing

Setiap nilai yang dimiliki mempunyai satu owner. Saat owner keluar dari scope,
nilainya dibersihkan. Memindahkan `String` memindahkan ownership; tipe sederhana
seperti integer biasanya disalin karena menerapkan `Copy`.

```rust
fn panjang(teks: &str) -> usize {
    teks.len()
}

fn main() {
    let pesan = String::from("halo");
    let banyak_byte = panjang(&pesan); // Meminjam, bukan memindahkan

    println!("{pesan} memiliki {banyak_byte} byte");
}
```

Referensi immutable ditulis `&T`. Referensi mutable ditulis `&mut T` dan
memerlukan data yang dideklarasikan mutable. Pada satu waktu, data dapat
memiliki banyak pinjaman immutable atau satu pinjaman mutable, bukan keduanya
secara bersamaan.

String slice `&str` dan slice koleksi `&[T]` memberi akses ke sebagian data
tanpa mengambil ownership. `String` dan `&str` bukan tipe yang sama: gunakan
`String` saat perlu memiliki atau mengubah buffer, dan `&str` untuk menerima
atau membaca teks.

## 5. Struct, enum, dan `match`

```rust
struct Pengguna {
    nama: String,
    aktif: bool,
}

enum Status {
    Aktif,
    Ditunda(String),
}

fn deskripsi(status: &Status) -> &str {
    match status {
        Status::Aktif => "aktif",
        Status::Ditunda(_) => "ditunda",
    }
}

fn main() {
    let pengguna = Pengguna {
        nama: String::from("Ayu"),
        aktif: true,
    };
    let status = Status::Aktif;

    println!("{}: {}", pengguna.nama, deskripsi(&status));
}
```

Enum dapat membawa data pada variannya. `match` dapat membuka data tersebut
dan compiler membantu memastikan setiap varian ditangani.

## 6. Nilai yang mungkin tidak ada dan error

Rust menggunakan `Option<T>` untuk nilai yang mungkin tidak ada dan
`Result<T, E>` untuk operasi yang dapat gagal. Keduanya ditangani secara
eksplisit:

```rust
fn bagi(a: i32, b: i32) -> Result<i32, &'static str> {
    if b == 0 {
        Err("pembagi tidak boleh nol")
    } else {
        Ok(a / b)
    }
}

fn main() {
    match bagi(10, 2) {
        Ok(hasil) => println!("Hasil: {hasil}"),
        Err(pesan) => println!("Gagal: {pesan}"),
    }
}
```

## Langkah berikutnya

Selesaikan latihan sintaks dan ownership sebelum masuk ke generik, concurrency,
async, macro, atau `unsafe`. Lifetime biasanya dapat dipahami setelah nyaman
membaca referensi dan fungsi yang mengembalikan referensi; tidak perlu memulai
dengan anotasi lifetime yang rumit.

Lanjutkan ke [peta belajar 8 minggu](03_kurikulum_rust.md).
