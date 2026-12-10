//! Program Tebak Angka — Latihan Minggu 1 (Sintaks Dasar)
//! Menggunakan: input/output, variabel mutable, loop, match, dan crate `rand`

use std::io;
use rand::Rng;

fn main() {
    println!("========================================");
    println!("   🎯 TEBAK ANGKA (1 s/d 100)");
    println!("========================================");

    let rahasia = rand::thread_rng().gen_range(1..=100);
    let mut percobaan = 0;

    loop {
        percobaan += 1;
        println!("\nPercobaan #{} — Masukkan tebakan Anda:", percobaan);

        let mut tebakan = String::new();
        io::stdin()
            .read_line(&mut tebakan)
            .expect("Gagal membaca input");

        let tebakan: u32 = match tebakan.trim().parse() {
            Ok(angka) => angka,
            Err(_) => {
                println!("  ⚠️  Masukkan angka yang valid!");
                continue;
            }
        };

        match tebakan.cmp(&rahasia) {
            std::cmp::Ordering::Less => println!("  Terlalu kecil 📉"),
            std::cmp::Ordering::Greater => println!("  Terlalu besar 📈"),
            std::cmp::Ordering::Equal => {
                println!("  ✅ BENAR! Angkanya adalah {} (ditebak dalam {} percobaan)", rahasia, percobaan);
                break;
            }
        }
    }
}