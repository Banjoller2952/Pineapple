//! Solusi Soal 3: Cek Bilangan Prima (Minggu 1)

use std::io;

fn apakah_prima(n: u32) -> bool {
    if n < 2 {
        return false;
    }
    for i in 2..=(n as f64).sqrt() as u32 + 1 {
        if n % i == 0 {
            return false;
        }
    }
    true
}

fn main() {
    println!("=== Cek Bilangan Prima ===");
    
    print!("Masukkan angka: ");
    let _ = std::io::stdout().flush();
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Gagal membaca input");
    let n: u32 = input.trim().parse().expect("Masukkan angka yang valid");

    if apakah_prima(n) {
        println!("{} adalah bilangan prima!", n);
    } else {
        println!("{} BUKAN bilangan prima.", n);
    }
}