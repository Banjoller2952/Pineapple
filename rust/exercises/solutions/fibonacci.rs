//! Solusi Soal 2: Deret Fibonacci (Minggu 1)

use std::io;

fn main() {
    println!("=== Deret Fibonacci ===");
    
    print!("Masukkan jumlah suku: ");
    let _ = std::io::stdout().flush();
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Gagal membaca input");
    let n: u32 = input.trim().parse().expect("Masukkan angka yang valid");

    let mut a: u64 = 0;
    let mut b: u64 = 1;

    println!("Deret Fibonacci ({} suku):", n);
    for _ in 0..n {
        print!("{} ", a);
        let next = a + b;
        a = b;
        b = next;
    }
    println!();
}