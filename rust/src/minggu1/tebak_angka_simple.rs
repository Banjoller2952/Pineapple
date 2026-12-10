//! Program Tebak Angka — Versi Sederhana untuk Pemula
//! Hanya menggunakan if/else (tanpa match, tanpa Result)

use std::io;
use std::io::Write;
use rand::Rng;

fn main() {
    println!("==========================================");
    println!("   TEBAK ANGKA (Versi Sederhana)");
    println!("==========================================");

    let rahasia = rand::thread_rng().gen_range(1..=100);

    loop {
        print!("Masukkan tebakan Anda (1-100): ");
        let _ = std::io::stdout().flush();

        let mut tebakan = String::new();
        io::stdin().read_line(&mut tebakan).expect("Gagal membaca input");

        let tebakan: u32 = match tebakan.trim().parse() {
            Ok(angka) => angka,
            Err(_) => {
                println!("Masukkan angka yang valid!");
                continue;
            }
        };

        if tebakan < rahasia {
            println!("Terlalu kecil!");
        } else if tebakan > rahasia {
            println!("Terlalu besar!");
        } else {
            println!("BENAR! Angkanya adalah {}", rahasia);
            break;
        }
    }
}