//! Chapter 14. Threads and "fearless concurrency".
//!
//! Run: cargo run --example ch14_threads

use std::sync::mpsc;
use std::thread;

/// Parallel sum via channels: threads do not share memory,
/// but pass results as messages (ownership is transferred along with the data).
fn par_sum(data: &[i64], n_threads: usize) -> i64 {
    let (tx, rx) = mpsc::channel();
    let chunk = data.len().div_ceil(n_threads);
    thread::scope(|scope| {
        for i in 0..n_threads {
            let tx = tx.clone();
            let start = i * chunk;
            let end = (start + chunk).min(data.len());
            let part = &data[start..end]; // borrowing without copies
            scope.spawn(move || {
                tx.send(part.iter().sum::<i64>()).unwrap();
            });
        }
    });
    drop(tx); // close the sender, otherwise rx.iter() would wait forever
    rx.iter().sum()
}

fn main() {
    // --- 14.5. mpsc channels ---
    let (tx, rx) = mpsc::channel();
    for i in 0..4 {
        let tx = tx.clone();
        thread::spawn(move || {
            tx.send(i * i).unwrap();
        });
    }
    drop(tx);
    let squares: Vec<i32> = rx.iter().collect();
    println!("квадраты (порядок не детерминирован) = {squares:?}");

    // --- task 14.2: parallel sum via scoped threads ---
    let data: Vec<i64> = (1..=1000).collect();
    let total = par_sum(&data, 8);
    assert_eq!(total, 500_500);
    println!("параллельная сумма 1..=1000 = {total}");

    // Note: code with `Rc` in a thread will NOT compile (Rc is not Send).
    // Replace it with Arc — and the compiler will allow it:
    //   use std::sync::Arc;
    //   let data = Arc::new(5);
    //   thread::spawn(move || println!("{}", data));
}
