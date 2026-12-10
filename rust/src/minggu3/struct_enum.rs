//! Demo Struct & Enum — Latihan Minggu 3
//! Mengambil: struct, enum, impl block, dan pattern matching

#[derive(Debug)]
struct Pengguna {
    nama: String,
    email: String,
    umur: u32,
    aktif: bool,
}

#[derive(Debug)]
enum StatusOrder {
    Pending,
    Dikirim,
    Diterima,
    Dibatalkan,
    Ditunda(String), // Enum dengan data (alasan penundaan)
}

impl Pengguna {
    fn baru(nama: &str, email: &str, umur: u32) -> Self {
        Pengguna {
            nama: nama.to_string(),
            email: email.to_string(),
            umur,
            aktif: true,
        }
    }

    fn nonaktifkan(&mut self) {
        self.aktif = false;
    }

    fn deskripsi(&self) -> String {
        format!("{} ({}, {} tahun)", self.nama, self.email, self.umur)
    }
}

impl StatusOrder {
    fn tampilkan_status(&self) -> &str {
        match self {
            StatusOrder::Pending => "Menunggu pemrosesan",
            StatusOrder::Dikirim => "Sedang dikirim",
            StatusOrder::Diterima => "Telah diterima",
            StatusOrder::Dibatalkan => "Dibatalkan",
            StatusOrder::Ditunda(alasan) => alasan,
        }
    }
}

fn main() {
    println!("========================================");
    println!("   📦 DEMO STRUCT & ENUM");
    println!("========================================");

    // --- Struct ---
    println!("\n1. Struct Pengguna:");
    let mut p = Pengguna::baru("Budi", "budi@example.com", 25);
    println!("   {}", p.deskripsi());
    println!("   Aktif: {}", p.aktif);
    p.nonaktifkan();
    println!("   Setelah nonaktifkan: Aktif = {}", p.aktif);
    println!("   Debug: {:?}", p);

    // --- Enum ---
    println!("\n2. Enum StatusOrder:");
    let order1 = StatusOrder::Pending;
    let order2 = StatusOrder::Dikirim;
    let order3 = StatusOrder::Diterima;
    let order4 = StatusOrder::Dibatalkan;
    let order5 = StatusOrder::Ditunda(String::from("Menunggu stok"));

    println!("   Order 1: {}", order1.tampilkan_status());
    println!("   Order 2: {}", order2.tampilkan_status());
    println!("   Order 3: {}", order3.tampilkan_status());
    println!("   Order 4: {}", order4.tampilkan_status());
    println!("   Order 5: {}", order5.tampilkan_status());

    // --- Pattern Matching dengan if let ---
    println!("\n3. Pattern Matching (if let):");
    if let StatusOrder::Ditunda(alasan) = &order5 {
        println!("   Alasan penundaan: {}", alasan);
    }

    // --- Match exhaustive ---
    println!("\n4. Match Exhaustive:");
    for status in [order1, order2, order3, order4, order5] {
        match status {
            StatusOrder::Pending => println!("   ⏳ Pending"),
            StatusOrder::Dikirim => println!("   🚚 Dikirim"),
            StatusOrder::Diterima => println!("   ✅ Diterima"),
            StatusOrder::Dibatalkan => println!("   ❌ Dibatalkan"),
            StatusOrder::Ditunda(a) => println!("   ⏸️  Ditunda: {}", a),
        }
    }
}