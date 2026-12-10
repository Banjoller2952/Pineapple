//! Demo Smart Pointers — Latihan Minggu 5
//! Mengambil: Box<T>, Rc<T>, Arc<T>, RefCell<T>, dan interior mutability

use std::rc::Rc;
use std::sync::Arc;
use std::cell::RefCell;
use std::sync::Mutex;
use std::thread;

// --- Box<T>: Alokasi heap sederhana ---
fn demo_box() {
    println!("\n1. Box<T> (Alokasi Heap):");
    let b = Box::new(5);
    println!("   b = {}", b);
}

// --- Rc<T>: Reference counting (single-thread) ---
fn demo_rc() {
    println!("\n2. Rc<T> (Reference Counting - Single Thread):");
    let a = Rc::new(String::from("data bersama"));
    let b = Rc::clone(&a);
    let c = Rc::clone(&a);
    println!("   a = {}", a);
    println!("   b = {}", b);
    println!("   c = {}", c);
    println!("   Jumlah referensi: {}", Rc::strong_count(&a));
}

// --- RefCell<T>: Interior mutability (single-thread) ---
fn demo_refcell() {
    println!("\n3. RefCell<T> (Interior Mutability - Single Thread):");
    let nilai = RefCell::new(5);
    *nilai.borrow_mut() += 10;
    println!("   nilai = {}", nilai.borrow());
}

// --- Arc<T>: Reference counting (multi-thread) ---
fn demo_arc() {
    println!("\n4. Arc<T> (Atomic Reference Counting - Multi Thread):");
    let data = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..5 {
        let data_clone = Arc::clone(&data);
        let handle = thread::spawn(move || {
            let mut num = data_clone.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("   Akhir: {}", *data.lock().unwrap());
}

fn main() {
    println!("========================================");
    println!("   🧠 DEMO SMART POINTERS");
    println!("========================================");

    demo_box();
    demo_rc();
    demo_refcell();
    demo_arc();

    println!("\n✅ Smart Pointers selesai!");
}