//! Practicum, Part IV — solutions: concurrency and safety.
//!
//! Run: cargo run --release --example sol_part4_concurrency
//!
//! Task 1. Three ways to sum an array in parallel: channels / Mutex / atomic.
//! Task 2. An atomic counter: Relaxed vs AcqRel vs SeqCst.
//! Task 3. A safe wrapper over a C function (FFI) + invariants.
//! Task 4. A data race: why the corresponding Rust code does not compile.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Instant;

const N: usize = 4_000_000;
const T: usize = 8;

/// Task 1a. Channels: each thread computes its own part and sends the result.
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

/// Task 1b. Mutex: a shared accumulator, threads compete for a single lock.
fn sum_mutex(data: &[u64]) -> u64 {
    let acc = Arc::new(Mutex::new(0u64));
    let chunk = data.len().div_ceil(T);
    thread::scope(|s| {
        for i in 0..T {
            let acc = Arc::clone(&acc);
            let part = &data[i * chunk..((i + 1) * chunk).min(data.len())];
            s.spawn(move || {
                let local: u64 = part.iter().copied().sum();
                *acc.lock().unwrap() += local; // we take the lock ONCE per thread
            });
        }
    });
    let v = *acc.lock().unwrap();
    v
}

/// Task 1c. Atomic: no mutex, an indivisible fetch_add.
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

/// Task 2. An atomic counter: comparing memory orderings.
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
// Task 3. A safe wrapper over a C function.
// ===========================================================================
mod ffi {
    extern "C" {
        /// The standard library strlen (a naive FFI example).
        fn strlen(s: *const std::ffi::c_char) -> usize;
    }

    /// Safe wrapper: takes EXACTLY &CStr, returns the length.
    /// Invariant: the string is null-terminated and valid — the type guarantees this.
    pub fn c_strlen(s: &std::ffi::CStr) -> usize {
        // SAFETY: CStr guarantees null-termination and pointer validity.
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
