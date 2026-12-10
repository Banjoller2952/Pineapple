//! Demo Error Handling — Latihan Minggu 4
//! Mengambil: Result<T, E>, Option<T>, operator ?, dan unwrap/expect

use std::fs::File;
use std::io::{self, Read};

// Fungsi yang mengembalikan Result
fn baca_file(path: &str) -> Result<String, io::Error> {
    let mut file = File::open(path)?;  // Operator ?: propagasi error
    let mut isi = String::new();
    file.read_to_string(&mut isi)?;
    Ok(isi)
}

// Fungsi yang mengembalikan Option
fn cari_pertama<'a>(kata: &'a str, cari: char) -> Option<&'a str> {
    for (i, c) in kata.char_indices() {
        if c == cari {
            return Some(&kata[i..]);
        }
    }
    None
}

// Fungsi pembagian dengan penanganan error
fn bagi(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("Pembagian dengan nol tidak diperbolehkan"))
    } else {
        Ok(a / b)
    }
}

fn main() {
    println!("========================================");
    println!("   🛡️  DEMO ERROR HANDLING");
    println!("========================================");

    // --- Result<T, E> ---
    println!("\n1. Result<T, E> - Pembagian:");
    match bagi(10.0, 2.0) {
        Ok(hasil) => println!("   10 / 2 = {}", hasil),
        Err(e) => println!("   Error: {}", e),
    }

    match bagi(10.0, 0.0) {
        Ok(hasil) => println!("   10 / 0 = {}", hasil),
        Err(e) => println!("   Error: {}", e),
    }

    // --- unwrap dan expect ---
    println!("\n2. unwrap() dan expect():");
    let ada = Some(42);
    println!("   unwrap(Some(42)) = {}", ada.unwrap());

    let tiada: Option<i32> = None;
    // tiada.unwrap(); // ❌ PANIK! Jangan gunakan pada None

    match tiada {
        Some(nilai) => println!("   Nilai: {}", nilai),
        None => println!("   Nilai tidak tersedia"),
    }

    // expect hanya digunakan di sini karena nilai memang diketahui tersedia.
    let nilai_yakin = Some(7);
    println!(
        "   expect pada Some = {}",
        nilai_yakin.expect("Nilai seharusnya tersedia")
    );

    // --- Operator ? ---
    println!("\n3. Operator ? (propagasi error):");
    match baca_file("data_tidak_ada.txt") {
        Ok(isi) => println!("   Isi file: {}", isi),
        Err(e) => println!("   Gagal baca file: {}", e),
    }

    // --- Option<T> ---
    println!("\n4. Option<T> - Pencarian karakter:");
    let teks = "Hello, Rust!";
    match cari_pertama(teks, 'R') {
        Some(sisa) => println!("   Ditemukan 'R' pada: '{}'", sisa),
        None => println!("   'R' tidak ditemukan"),
    }

    match cari_pertama(teks, 'Z') {
        Some(sisa) => println!("   Ditemukan: '{}'", sisa),
        None => println!("   'Z' tidak ditemukan"),
    }

    // --- Chaining dengan map/and_then ---
    println!("\n5. Method Chaining pada Option:");
    let angka: Option<i32> = Some(10);
    let hasil = angka.map(|x| x * 2).and_then(|x| if x > 0 { Some(x) } else { None });
    println!("   Some(10) → map(*2) → and_then > 0 = {:?}", hasil);

    let angka2: Option<i32> = Some(-5);
    let hasil2 = angka2.map(|x| x * 2).and_then(|x| if x > 0 { Some(x) } else { None });
    println!("   Some(-5) → map(*2) → and_then > 0 = {:?}", hasil2);
}