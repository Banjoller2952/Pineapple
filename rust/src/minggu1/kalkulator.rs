//! Program Kalkulator Sederhana — Latihan Minggu 1
//! Menggunakan: match, fungsi, input/output, dan tipe data dasar

use std::io::{self, Write};

fn main() {
    println!("========================================");
    println!("   🧮 KALKULATOR SEDERHANA");
    println!("========================================");

    loop {
        println!("\nPilih operasi:");
        println!("  1. Penambahan (+)");
        println!("  2. Pengurangan (-)");
        println!("  3. Perkalian (*)");
        println!("  4. Pembagian (/)");
        println!("  5. Keluar");
        print!("Pilihan: ");
        io::stdout().flush().expect("Gagal menampilkan pilihan");

        let mut pilihan = String::new();
        io::stdin().read_line(&mut pilihan).expect("Gagal membaca input");
        let pilihan: u32 = match pilihan.trim().parse() {
            Ok(p) => p,
            Err(_) => {
                println!("  ⚠️  Pilihan tidak valid!");
                continue;
            }
        };

        if pilihan == 5 {
            println!("Terima kasih telah menggunakan kalkulator!");
            break;
        }

        print!("Masukkan angka pertama: ");
        io::stdout().flush().expect("Gagal menampilkan prompt");
        let a: f64 = baca_angka();

        print!("Masukkan angka kedua: ");
        io::stdout().flush().expect("Gagal menampilkan prompt");
        let b: f64 = baca_angka();

        let hasil = match pilihan {
            1 => a + b,
            2 => a - b,
            3 => a * b,
            4 => {
                if b == 0.0 {
                    println!("  ❌ Error: Pembagian dengan nol tidak diperbolehkan!");
                    continue;
                }
                a / b
            }
            _ => {
                println!("  ⚠️  Pilihan tidak valid!");
                continue;
            }
        };

        println!("  Hasil: {:.2}", hasil);
    }
}

fn baca_angka() -> f64 {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Gagal membaca input");
    input.trim().parse().expect("Masukkan angka yang valid")
}