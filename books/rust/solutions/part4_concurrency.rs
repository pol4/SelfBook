//! Практикум, часть IV — решения: параллелизм и безопасность.
//!
//! Запуск: cargo run --release --example sol_part4_concurrency
//!
//! З1. Три способа сложить массив параллельно: каналы / Mutex / атомик.
//! З2. Счётчик на атомиках: Relaxed vs AcqRel vs SeqCst.
//! З3. Safe-обёртка над C-функцией (FFI) + инварианты.
//! З4. Гонка данных: почему соответствующий Rust-код не компилируется.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Instant;

const N: usize = 4_000_000;
const T: usize = 8;

/// З1а. Каналы: каждый поток считает свою часть и шлёт результат.
fn sum_channels(data: &[u64]) -> u64 {
    let (tx, rx) = mpsc::channel();
    let chunk = data.len().div_ceil(T);
    thread::scope(|s| {
        for i in 0..T {
            let tx = tx.clone();
            let part = &data[i * chunk..((i + 1) * chunk).min(data.len())];
            s.spawn(move || tx.send(part.iter().copied().sum::<u64>()).unwrap());
        }
    });
    drop(tx);
    rx.iter().sum()
}

/// З1б. Mutex: общий аккумулятор, потоки конкурируют за один лок.
fn sum_mutex(data: &[u64]) -> u64 {
    let acc = Arc::new(Mutex::new(0u64));
    let chunk = data.len().div_ceil(T);
    thread::scope(|s| {
        for i in 0..T {
            let acc = Arc::clone(&acc);
            let part = &data[i * chunk..((i + 1) * chunk).min(data.len())];
            s.spawn(move || {
                let local: u64 = part.iter().copied().sum();
                *acc.lock().unwrap() += local; // лок берём ОДИН раз на поток
            });
        }
    });
    let v = *acc.lock().unwrap();
    v
}

/// З1в. Атомик: без мьютекса, неделимый fetch_add.
fn sum_atomic(data: &[u64]) -> u64 {
    let acc = Arc::new(AtomicU64::new(0));
    let chunk = data.len().div_ceil(T);
    thread::scope(|s| {
        for i in 0..T {
            let acc = Arc::clone(&acc);
            let part = &data[i * chunk..((i + 1) * chunk).min(data.len())];
            s.spawn(move || {
                let local: u64 = part.iter().copied().sum();
                acc.fetch_add(local, Ordering::Relaxed);
            });
        }
    });
    acc.load(Ordering::SeqCst)
}

/// З2. Счётчик на атомиках: сравнение порядков памяти.
fn bench_ordering(order: Ordering) -> u64 {
    let c = Arc::new(AtomicU64::new(0));
    let mut hs = vec![];
    for _ in 0..T {
        let c = Arc::clone(&c);
        hs.push(thread::spawn(move || {
            for _ in 0..200_000 {
                c.fetch_add(1, order);
            }
        }));
    }
    for h in hs {
        h.join().unwrap();
    }
    c.load(Ordering::SeqCst)
}

// ===========================================================================
// З3. Safe-обёртка над C-функцией.
// ===========================================================================
mod ffi {
    extern "C" {
        /// Стандартная библиотечная strlen (наивный пример FFI).
        fn strlen(s: *const std::ffi::c_char) -> usize;
    }

    /// Safe-обёртка: принимает РОВНО &CStr, возвращает длину.
    /// Инвариант: строка нуль-терминированная и валидна — это гарантирует тип.
    pub fn c_strlen(s: &std::ffi::CStr) -> usize {
        // SAFETY: CStr гарантирует нуль-терминацию и валидность указателя.
        unsafe { strlen(s.as_ptr()) }
    }
}

fn main() {
    let data: Vec<u64> = (0..N as u64).collect();
    let expected: u64 = data.iter().sum();

    println!("== З1. Три способа параллельной суммы ==");
    let t = Instant::now();
    let a = sum_channels(&data);
    let d1 = t.elapsed();
    let t = Instant::now();
    let b = sum_mutex(&data);
    let d2 = t.elapsed();
    let t = Instant::now();
    let c = sum_atomic(&data);
    let d3 = t.elapsed();
    assert_eq!(a, expected);
    assert_eq!(b, expected);
    assert_eq!(c, expected);
    println!("  каналы : {d1:?}");
    println!("  mutex  : {d2:?}  (лок один раз на поток — контенции мало)");
    println!("  атомик : {d3:?}");
    println!("  Вывод: контенция возникает при ОБЩЕМ изменяемом состоянии;");
    println!("  передача сообщений и локальные аккумуляторы её устраняют.");

    println!("\n== З2. Порядок памяти ==");
    for (name, o) in [
        ("Relaxed", Ordering::Relaxed),
        ("AcqRel ", Ordering::AcqRel),
        ("SeqCst ", Ordering::SeqCst),
    ] {
        let t = Instant::now();
        let v = bench_ordering(o);
        println!("  {name}: {v} (за {:?})", t.elapsed());
    }
    println!("  На x86 разница мала; на ARM — заметна. По умолчанию берите SeqCst.");

    println!("\n== З3. FFI ==");
    let cs = c"hello";
    println!("  C strlen через safe-обёртку = {}", ffi::c_strlen(cs));

    println!("\n== З4. Гонка данных ==");
    println!("  В C два потока могут писать в один int без синхронизации — это UB.");
    println!("  В Rust тот же код не компилируется: нужен либо &mut (эксклюзив,");
    println!("  но его нельзя разделить), либо Atomic*, либо Mutex (Send/Sync).");
    println!("  Компилятор превращает аппаратную проблему в ошибку типов.");
}
