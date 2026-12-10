//! Demo Concurrency — Latihan Minggu 5
//! Mengambil: std::thread, channel (mpsc), dan shared state dengan Arc<Mutex<T>>

use std::sync::{Arc, Mutex};
use std::thread;
use std::sync::mpsc;

fn main() {
    println!("========================================");
    println!("   🔀 DEMO CONCURRENCY (Thread & Channel)");
    println!("========================================");

    // --- Contoh 1: Thread sederhana ---
    println!("\n1. Thread Sederhana:");
    let handle = thread::spawn(|| {
        for i in 1..5 {
            println!("   Thread angkat: {}", i);
            thread::sleep(std::time::Duration::from_millis(100));
        }
    });

    for i in 1..3 {
        println!("   Thread utama: {}", i);
        thread::sleep(std::time::Duration::from_millis(100));
    }

    handle.join().unwrap();

    // --- Contoh 2: Channel (mpsc) ---
    println!("\n2. Channel (Multi-Producer Single-Consumer):");
    let (tx, rx) = mpsc::channel();

    let tx_clone = mpsc::Sender::clone(&tx);
    thread::spawn(move || {
        let vals = vec![
            String::from("hai"),
            String::from("dari"),
            String::from("thread"),
        ];

        for val in vals {
            tx_clone.send(val).unwrap();
            thread::sleep(std::time::Duration::from_millis(100));
        }
    });

    thread::spawn(move || {
        let vals = vec![
            String::from("lebih"),
            String::from("satu"),
            String::from("pesan"),
        ];

        for val in vals {
            tx.send(val).unwrap();
            thread::sleep(std::time::Duration::from_millis(100));
        }
    });

    for diterima in rx {
        println!("   Diterima: {}", diterima);
    }

    // --- Contoh 3: Shared state dengan Arc<Mutex<T>> ---
    println!("\n3. Shared State (Arc<Mutex<T>>):");
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter_clone = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter_clone.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("   Hasil akhir: {}", *counter.lock().unwrap());

    println!("\n✅ Concurrency selesai!");
}