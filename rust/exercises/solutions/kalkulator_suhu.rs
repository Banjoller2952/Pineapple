//! Solusi Soal 1: Kalkulator Suhu (Minggu 1)

use std::io;

fn main() {
    println!("=== Kalkulator Suhu ===");
    
    print!("Masukkan nilai suhu: ");
    let _ = std::io::stdout().flush();
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Gagal membaca input");
    let suhu: f64 = input.trim().parse().expect("Masukkan angka yang valid");

    print!("Masukkan satuan (C/F/K): ");
    let _ = std::io::stdout().flush();
    let mut satuan = String::new();
    io::stdin().read_line(&mut satuan).expect("Gagal membaca input");
    let satuan = satuan.trim().to_uppercase();

    let (c, f, k) = match satuan.as_str() {
        "C" => (suhu, suhu * 9.0/5.0 + 32.0, suhu + 273.15),
        "F" => ((suhu - 32.0) * 5.0/9.0, suhu, (suhu - 32.0) * 5.0/9.0 + 273.15),
        "K" => (suhu - 273.15, (suhu - 273.15) * 9.0/5.0 + 32.0, suhu),
        _ => {
            println!("Satuan tidak valid!");
            return;
        }
    };

    println!("Celsius : {:.2} °C", c);
    println!("Fahrenheit: {:.2} °F", f);
    println!("Kelvin  : {:.2} K", k);
}