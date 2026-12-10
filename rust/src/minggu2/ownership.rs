//! Demo Ownership — Latihan Minggu 2 (Jantung Rust)
//! Mengambil: move semantics, clone, dan Copy trait

fn main() {
    println!("========================================");
    println!("   🔒 DEMO OWNERSHIP (Pemilihan Data)");
    println!("========================================");

    // --- Contoh 1: Move semantics (String, tipe heap) ---
    println!("\n1. Move semantics (String):");
    let s1 = String::from("hello");
    let s2 = s1; // Milik PINDAH dari s1 ke s2
    // println!("{}", s1); // ❌ ERROR: s1 tidak valid lagi (dipindahkan)
    println!("   s2 = '{}' (s1 sudah tidak valid)", s2);

    // --- Contoh 2: Clone untuk duplikasi eksplisit ---
    println!("\n2. Clone (duplikasi eksplisit):");
    let s3 = String::from("world");
    let s4 = s3.clone(); // Duplikasi data di heap
    println!("   s3 = '{}', s4 = '{}' (keduanya valid)", s3, s4);

    // --- Contoh 3: Copy trait (tipe stack, otomatis dicopy) ---
    println!("\n3. Copy trait (integer):");
    let x = 5;
    let y = x; // x TETAP valid (tipe stack dengan Copy trait)
    println!("   x = {}, y = {} (keduanya valid)", x, y);

    // --- Contoh 4: Fungsi yang mengambil milik ---
    println!("\n4. Fungsi yang mengambil milik (take_ownership):");
    let s5 = String::from("dipindahkan ke fungsi");
    take_ownership(s5);
    // println!("{}", s5); // ❌ ERROR: s5 sudah tidak valid

    // --- Contoh 5: Fungsi yang mengembalikan milik ---
    println!("\n5. Fungsi yang mengembalikan milik (give_ownership):");
    let s6 = give_ownership();
    println!("   s6 = '{}'", s6);
}

fn take_ownership(some_string: String) {
    println!("   Fungsi menerima: '{}'", some_string);
} // some_string di-drop di sini

fn give_ownership() -> String {
    let s = String::from("dikembalikan dari fungsi");
    s // s dipindahkan ke pemanggil
}

// Helper untuk println dengan format (karena macro print! tidak mendukung format string langsung)
fn println(format: &str, value: &str) {
    use std::fmt::Write;
    let mut output = String::new();
    write!(&mut output, format, value).unwrap();
    std::io::println(&output);
}