//! Demo Macros — Latihan Minggu 7
//! Mengambil: declarative macros (macro_rules!)

//! Macro untuk mencetak log dengan nama file dan baris
macro_rules! log_dari {
    ($($arg:tt)*) => {
        println!("[{}:{}] {}", file!(), line!(), format_args!($($arg)*))
    };
}

//! Macro untuk membuat getter sederhana
macro_rules! buat_getter {
    ($nama_metode:ident, $nama_field:ident, $tipe:ty) => {
        fn $nama_metode(&self) -> &$tipe {
            &self.$nama_field
        }
    };
}

struct Pengguna {
    nama: String,
    email: String,
}

impl Pengguna {
    buat_getter!(nama, nama, String);
    buat_getter!(email, email, String);
}

fn main() {
    println!("========================================");
    println!("   🔧 DEMO MACROS");
    println!("========================================");

    // --- Deklarative macro: log_dari! ---
    println!("\n1. Deklarative Macro (macro_rules!):");
    log_dari!("Halo dari main!");
    log_dari!("Nilai x adalah {}", 42);
    log_dari!("Nama: {}, Umur: {}", "Budi", 25);

    // --- Built-in macros ---
    println!("\n2. Built-in Macros:");
    println!("   file!() = {}", file!());
    println!("   line!() = {}", line!());
    println!("   column!() = {}", column!());
    println!("   stringify!(1 + 1) = {}", stringify!(1 + 1));

    // --- Custom macro untuk getter ---
    println!("\n3. Custom Macro untuk Getter:");
    let p = Pengguna {
        nama: String::from("Budi"),
        email: String::from("budi@example.com"),
    };
    println!("   Nama: {}", p.nama());
    println!("   Email: {}", p.email());

    println!("\n✅ Macros selesai!");
}