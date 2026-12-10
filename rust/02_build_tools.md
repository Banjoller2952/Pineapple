# Build Tools Rust: rustup, Cargo, dan rustc

Mulai dengan Cargo untuk belajar dan mengelola project. Anda tidak perlu
memanggil compiler secara manual untuk latihan biasa.

## 1. Memasang Rust

Pasang Rust melalui instruksi resmi di <https://www.rust-lang.org/tools/install>.
Di Windows, unduh dan jalankan `rustup-init.exe` dari situs tersebut, ikuti
petunjuk installer, lalu buka terminal baru. Jika installer meminta linker atau
komponen build C++, pasang komponen yang direkomendasikan untuk toolchain yang
dipilih.

Periksa instalasi:

```text
rustc --version
cargo --version
rustup show
```

Gunakan toolchain `stable` untuk belajar. `rustup` memasang dan mengelola
toolchain; `rustc` adalah compiler; Cargo mengatur build, dependency, test, dan
perintah project.

## 2. Membuat dan menjalankan project

```text
cargo new halo_rust
cd halo_rust
cargo run
```

Cargo membuat `Cargo.toml` dan `src/main.rs`. Perintah `cargo run` membangun
program lalu menjalankannya. Di folder project, perintah berikut sering
digunakan:

| Perintah | Fungsi |
|---|---|
| `cargo check` | Memeriksa kompilasi tanpa membuat executable |
| `cargo build` | Membangun versi debug |
| `cargo build --release` | Membangun versi teroptimasi |
| `cargo test` | Menjalankan test |
| `cargo fmt` | Memformat kode Rust |
| `cargo fmt -- --check` | Memeriksa format tanpa mengubah file |
| `cargo clippy` | Memberi lint dan saran kode |
| `cargo clean` | Menghapus hasil build di `target/` |

Untuk project latihan ini yang memiliki beberapa binary:

```text
cargo run --bin hello_world
cargo run --bin tebak_angka
cargo check --all-targets
```

Perintah `cargo check --all-targets` memeriksa semua target yang terdaftar di
`Cargo.toml`. Build pertama dapat mengunduh dependency sehingga perlu koneksi
internet.

## 3. Memahami `Cargo.toml`

`Cargo.toml` adalah manifest project. Contoh minimal:

```toml
[package]
name = "halo_rust"
version = "0.1.0"
edition = "2021"

[dependencies]
```

`edition` memilih aturan bahasa untuk project, bukan versi compiler yang
terpasang. Edisi 2021 tetap valid; jangan menganggapnya sebagai penanda bahwa
compiler selalu memakai edisi paling baru.

Dependency ditulis dalam bagian `[dependencies]`. Project latihan ini memakai
`rand` untuk permainan tebak angka dan `tokio` untuk contoh async. Cargo
mengunduh versi yang cocok dan merekam versi terpilih di `Cargo.lock`.

## 4. rustfmt dan Clippy

`rustfmt` memformat kode secara konsisten:

```text
cargo fmt
cargo fmt -- --check
```

Clippy memberi saran tambahan:

```text
cargo clippy --all-targets
```

Perbaiki warning yang dipahami, tetapi baca keterangannya sebelum menerapkan
saran otomatis.

## 5. Kapan memakai `rustc` langsung?

`rustc` berguna untuk memahami kompilasi satu file tanpa dependency:

```rust
fn main() {
    println!("Halo dari rustc");
}
```

Simpan sebagai `halo.rs`, lalu jalankan `rustc halo.rs`. Untuk project dengan
Cargo, beberapa binary, atau dependency, gunakan Cargo.

## Referensi

- <https://doc.rust-lang.org/book/>
- <https://doc.rust-lang.org/cargo/>
- <https://rustup.rs/>
