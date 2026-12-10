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

    // --- Contoh 2: FFI ke C (printf) ---
    println!("\n2. FFI ke C (memanggil printf):");
    let pesan = CString::new("Halo dari Rust melalui FFI!\n").unwrap();
    let format = CString::new("%s").unwrap();
    unsafe {
        c_printf(format.as_ptr(), pesan.as_ptr());
    }

    // --- Contoh 3: Menulis melalui raw pointer ---
    println!("\n3. Menulis melalui raw pointer:");
    let mut nilai = 100;
    let ptr_nilai = &mut nilai as *mut i32;

    unsafe {
        *ptr_nilai = 200;
        println!("   Nilai setelah diubah via raw pointer: {}", nilai);
    }

    println!("\n⚠️  `unsafe` menandai operasi yang kontrak keselamatannya harus dijaga programmer.");
    println!("   Gunakan hanya jika diperlukan dan pastikan pointer tetap valid.");
    println!("\n✅ Unsafe & FFI selesai!");
}

// Nama library C berbeda antara platform Unix dan Windows.
#[cfg(unix)]
#[link(name = "c")]
extern "C" {
    #[link_name = "printf"]
    fn c_printf(format: *const i8, ...) -> c_int;
}

#[cfg(windows)]
#[link(name = "msvcrt")]
extern "C" {
    #[link_name = "printf"]
    fn c_printf(format: *const i8, ...) -> c_int;
}