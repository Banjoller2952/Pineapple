//! Demo Trait & Generik — Latihan Minggu 3
//! Mengambil: trait, impl trait untuk tipe berbeda, generik, dan trait bound

trait Ringkasan {
    fn ringkas(&self) -> String;
    fn ringkas_default(&self) -> String {
        String::from("(Baca lebih banyak...)")
    }
}

struct Artikel {
    judul: String,
    penulis: String,
    #[allow(dead_code)]
    konten: String,
}

struct Tweet {
    username: String,
    konten: String,
    #[allow(dead_code)]
    balasan: bool,
    #[allow(dead_code)]
    retweet: bool,
}

impl Ringkasan for Artikel {
    fn ringkas(&self) -> String {
        format!("{} oleh {}", self.judul, self.penulis)
    }
}

impl Ringkasan for Tweet {
    fn ringkas(&self) -> String {
        format!("{}: {}", self.username, self.konten)
    }
}

fn tampilkan_ringkasan(item: &impl Ringkasan) {
    println!("{}", item.ringkas());
}

fn tampilkan_ringkasan2<T: Ringkasan>(item: &T) {
    println!("{}", item.ringkas());
}

fn kembalikan_ringkasan() -> impl Ringkasan {
    Tweet {
        username: String::from("rustacean"),
        konten: String::from("Belajar Rust adalah menyenangkan!"),
        balasan: false,
        retweet: false,
    }
}

// Fungsi generik dengan trait bound
fn paling_panjang<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    println!("========================================");
    println!("   🧬 DEMO TRAIT & GENERIK");
    println!("========================================");

    let artikel = Artikel {
        judul: String::from("Pemrograman Rust"),
        penulis: String::from("Budi"),
        konten: String::from("Rust adalah bahasa pemrograman sistem yang aman dan cepat."),
    };

    let tweet = Tweet {
        username: String::from("rustacean_id"),
        konten: String::from("Halo dari Rust Indonesia! 🦀"),
        balasan: false,
        retweet: false,
    };

    println!("\n1. Implementasi Trait:");
    println!("   Artikel: {}", artikel.ringkas());
    println!("   Tweet: {}", tweet.ringkas());

    println!("\n2. Trait Default Method:");
    println!("   Artikel default: {}", artikel.ringkas_default());

    println!("\n3. Fungsi dengan Trait Bound (impl Trait):");
    tampilkan_ringkasan(&artikel);
    tampilkan_ringkasan(&tweet);

    println!("\n4. Fungsi Generik dengan Trait Bound (<T: Ringkasan>):");
    tampilkan_ringkasan2(&artikel);
    tampilkan_ringkasan2(&tweet);

    println!("\n5. Fungsi yang Mengembalikan impl Trait:");
    let t = kembalikan_ringkasan();
    println!("   {}", t.ringkas());

    println!("\n6. Lifetime dalam Generik:");
    let s1 = String::from("pendek");
    let s2 = "ini adalah string yang lebih panjang";
    let hasil = paling_panjang(&s1, s2);
    println!("   Paling panjang: '{}'", hasil);
}