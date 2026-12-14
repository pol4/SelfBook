//! Chapter 15. Atomic operations and memory ordering.
//!
//! Run: cargo run --example ch15_atomics

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

const ITERS: usize = 200_000;
const THREADS: usize = 8;

fn main() {
    // --- 15.1. AtomicUsize: a hardware atomic, cheaper than a mutex under load ---
    let atomic = Arc::new(AtomicUsize::new(0));
    let t = Instant::now();
    let mut hs = vec![];
    for _ in 0..THREADS {
        let a = Arc::clone(&atomic);
        hs.push(thread::spawn(move || {
            for _ in 0..ITERS {
                a.fetch_add(1, Ordering::Relaxed);
            }
        }));
    }
    for h in hs {
        h.join().unwrap();
    }
    let d_atomic = t.elapsed();
    println!("AtomicUsize(Relaxed): {} (за {d_atomic:?})", atomic.load(Ordering::SeqCst));

    // --- Comparison: the same counter under a Mutex ---
    let m = Arc::new(Mutex::new(0usize));
    let t = Instant::now();
    let mut hs = vec![];
    for _ in 0..THREADS {
        let m = Arc::clone(&m);
        hs.push(thread::spawn(move || {
            for _ in 0..ITERS {
                *m.lock().unwrap() += 1;
            }
        }));
    }
    for h in hs {
        h.join().unwrap();
    }
    let d_mutex = t.elapsed();
    println!("Mutex<usize>:         {} (за {d_mutex:?})", *m.lock().unwrap());

    // --- 15.2. Illustration of publishing data via Release/Acquire ---
    // The producer thread fills the data and only then sets the Release flag;
    // the consumer reads the Acquire flag and sees the data. Relaxed here would be
    // a mistake (see chapter 15.2).
    let data = Arc::new(AtomicUsize::new(0));
    let ready = Arc::new(std::sync::atomic::AtomicBool::new(false));
    {
        let data = Arc::clone(&data);
        let ready = Arc::clone(&ready);
        thread::spawn(move || {
            data.store(42, Ordering::Relaxed);
            ready.store(true, Ordering::Release); // publication
        });
    }
    while !ready.load(Ordering::Acquire) {
        std::hint::spin_loop();
    }
    println!("после Acquire видим data = {}", data.load(Ordering::Relaxed));
}
