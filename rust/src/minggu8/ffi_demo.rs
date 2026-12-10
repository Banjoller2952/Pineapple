//! Demo Unsafe & FFI — Latihan Minggu 8
//! Mengambil: unsafe block, raw pointer, dan FFI ke C library

use std::ffi::CString;
use std::os::raw::c_int;

fn main() {
    println!("========================================");
    println!("   ⚡ DEMO UNSAFE & FFI");
    println!("========================================");

    // --- Contoh 1: Raw pointer ---
    println!("\n1. Raw Pointer:");
    let angka = 42;
    let ptr = &angka as *const i32;

    unsafe {
        println!("   Nilai melalui raw pointer: {}", *ptr);
    }

    // --- Contoh 2: Unsafe block untuk operasi yang tidak aman ---
    println!("\n2. Unsafe Block:");
    let mut v = vec![1, 2, 3, 4, 5];
    let r = &mut v[..];

    unsafe {
        // Menggunakan get_unchecked untuk akses tanpa bounds checking
        let referensi = r.get_unchecked(2);
        println!("   Elemen index 2 (get_unchecked): {}", referensi);
    }

    // --- Contoh 3: FFI ke C (printf) ---
    println!("\n3. FFI ke C (memanggil printf dari libc):");
    let pesan = CString::new("Halo dari Rust melalui FFI!\n").unwrap();
    unsafe {
        libc_printf(pesan.as_ptr());
    }

    // --- Contoh 4: Membaca dan menulis memory mentah ---
    println!("\n4. Read/Write Memory Mentah:");
    let mut nilai = 100;
    let ptr_nilai = &mut nilai as *mut i32;

    unsafe {
        *ptr_nilai = 200;
        println!("   Nilai setelah diubah via raw pointer: {}", nilai);
    }

    println!("\n⚠️  PERINGATAN: `unsafe` melewati semua jaminan keamanan Rust.");
    println!("   Gunakan hanya ketika benar-benar diperlukan.");
    println!("\n✅ Unsafe & FFI selesai!");
}

// Deklarasi fungsi C dari libc
extern "C" {
    fn libc_printf(format: *const i8, ...) -> c_int;
}