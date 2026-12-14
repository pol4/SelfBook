//! Глава 15. Атомарные операции и порядок памяти.
//!
//! Запуск: cargo run --example ch15_atomics

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

const ITERS: usize = 200_000;
const THREADS: usize = 8;

fn main() {
    // --- 15.1. AtomicUsize: аппаратный атомик, дешевле мьютекса под нагрузкой ---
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

    // --- Сравнение: тот же счётчик под Mutex ---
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

    // --- 15.2. Иллюстрация публикации данных через Release/Acquire ---
    // Поток-производитель заполняет данные и лишь потом ставит флаг Release;
    // потребитель читает флаг Acquire и видит данные. Relaxed здесь был бы
    // ошибкой (см. главу 15.2).
    let data = Arc::new(AtomicUsize::new(0));
    let ready = Arc::new(std::sync::atomic::AtomicBool::new(false));
    {
        let data = Arc::clone(&data);
        let ready = Arc::clone(&ready);
        thread::spawn(move || {
            data.store(42, Ordering::Relaxed);
            ready.store(true, Ordering::Release); // публикация
        });
    }
    while !ready.load(Ordering::Acquire) {
        std::hint::spin_loop();
    }
    println!("после Acquire видим data = {}", data.load(Ordering::Relaxed));
}
