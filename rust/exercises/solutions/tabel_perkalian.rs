//! Solusi Soal 4: Tabel Perkalian (Minggu 1)

fn main() {
    println!("=== Tabel Perkalian 1 s/d 10 ===");
    
    for i in 1..=10 {
        for j in 1..=10 {
            print!("{:4}", i * j);
        }
        println!();
    }
}