//! Demo Collections & Iterators — Latihan Minggu 4
//! Mengambil: Vec<T>, HashMap<K, V>, Iterator, dan Closures

use std::collections::HashMap;

fn main() {
    println!("========================================");
    println!("   📚 DEMO COLLECTIONS & ITERATORS");
    println!("========================================");

    // --- Vec<T> ---
    println!("\n1. Vec<T> (Array Dinamis):");
    let mut angka = vec![1, 2, 3];
    angka.push(4);
    angka.push(5);
    println!("   Awal: {:?}", angka);
    angka[0] = 100;
    println!("   Setelah ubah index 0: {:?}", angka);
    println!("   Panjang: {}", angka.len());
    println!("   Pertama: {:?}", angka.first());

    // --- HashMap<K, V> ---
    println!("\n2. HashMap<K, V> (Peta Kunci-Nilai):");
    let mut skor = HashMap::new();
    skor.insert(String::from("Budi"), 85);
    skor.insert(String::from("Ani"), 92);
    skor.insert(String::from("Cici"), 78);

    println!("   Skor Budi: {:?}", skor.get("Budi"));
    println!("   Skor Ani: {:?}", skor.get("Ani"));
    skor.entry(String::from("Budi")).or_insert(90); // Tidak menimpa karena sudah ada
    println!("   Skor Budi setelah entry(): {:?}", skor.get("Budi"));

    // --- Iterator ---
    println!("\n3. Iterator:");
    let v1 = vec![1, 2, 3];
    let mut iter = v1.iter();
    println!("   next() pertama: {:?}", iter.next());
    println!("   next() kedua: {:?}", iter.next());
    println!("   next() ketiga: {:?}", iter.next());
    println!("   next() keempat: {:?}", iter.next()); // None

    // --- Iterator dengan for loop (IntoIterator) ---
    println!("\n4. For Loop dengan Iterator:");
    for n in &v1 {
        println!("   {}", n);
    }

    // --- Closures ---
    println!("\n5. Closures:");
    let tambah_satu = |x: i32| x + 1;
    println!("   tambah_satu(5) = {}", tambah_satu(5));

    let luas = |panjang: f64, lebar: f64| panjang * lebar;
    println!("   luas(5.0, 3.0) = {}", luas(5.0, 3.0));

    // --- Iterator Adapter: map, filter, collect ---
    println!("\n6. Iterator Adapter (map, filter, collect):");
    let v2 = vec![1, 2, 3, 4, 5, 6];
    let hasil: Vec<i32> = v2
        .iter()
        .filter(|&&x| x % 2 == 0)   // Hanya genap
        .map(|x| x * 10)            // Kalikan 10
        .collect();
    println!("   Genap dikalikan 10: {:?}", hasil);

    // --- fold (accumulator) ---
    println!("\n7. fold (Akumulasi):");
    let total: i32 = v2.iter().fold(0, |acc, &x| acc + x);
    println!("   Total jumlah: {}", total);
}