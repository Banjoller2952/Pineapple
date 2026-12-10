//! Demo Borrowing — Latihan Minggu 2
//! Mengambil: referensi immutable (&T), mutable (&mut), dan aturan borrowing

fn main() {
    println!("========================================");
    println!("   🤝 DEMO BORROWING (Peminjaman Data)");
    println!("========================================");

    // --- Contoh 1: Referensi Immutable (&T) ---
    println!("\n1. Referensi Immutable (&T):");
    let s1 = String::from("hello");
    let len = hitung_panjang(&s1); // Pinjam s1, tidak mengambil milik
    println!("   '{}' panjangnya {}", s1, len); // s1 masih valid!

    // --- Contoh 2: Banyak referensi immutable bersamaan ---
    println!("\n2. Banyak referensi immutable:");
    let r1 = &s1;
    let r2 = &s1;
    println!("   r1 = '{}', r2 = '{}'", r1, r2);

    // --- Contoh 3: Referensi Mutable (&mut T) ---
    println!("\n3. Referensi Mutable (&mut T):");
    let mut s2 = String::from("hello");
    ubah(&mut s2);
    println!("   Setelah diubah: '{}'", s2);

    // --- Contoh 4: Aturan Borrowing ---
    println!("\n4. Aturan Borrowing (salah satu dari dua):");
    let mut s3 = String::from("hello");
    let r3 = &s3; // OK: immutable borrow
    let r4 = &s3; // OK: banyak immutable borrow
    println!("   r3 = '{}', r4 = '{}'", r3, r4);
    // let r5 = &mut s3; // ❌ ERROR: tidak boleh mutable borrow selama ada immutable borrow

    // --- Contoh 5: Mutable borrow setelah immutable selesai digunakan ---
    println!("\n5. Mutable borrow setelah immutable selesai:");
    let mut s4 = String::from("hello");
    let r5 = &s4;
    println!("   r5 = '{}'", r5); // r5 digunakan terakhir di sini
    let r6 = &mut s4; // OK: r5 sudah tidak digunakan lagi
    r6.push_str("!");
    println!("   r6 = '{}'", r6);
}

fn hitung_panjang(s: &String) -> usize {
    s.len()
}

fn ubah(s: &mut String) {
    s.push_str(", world");
}