//! Practicum, Part I — solutions: the machine, the cost of memory, safety.
//!
//! Run: cargo run --release --example sol_part1_machine
//!
//! This file collects the answers to the Part I tasks:
//!   Task 1. The physical cost of traversal (cache locality).
//!   Task 2. A safe analog of the vulnerable `copy_name`.
//!   Task 3. Overflow detector: wrapping / checked / saturating.
//!   Task 4. Analyzing a CVE through the lens of the model's rules (in the text below).

use std::hint::black_box;
use std::time::Instant;

// ---------------------------------------------------------------------------
// Task 1. Measuring the physical cost: a contiguous buffer vs a list vs "by columns".
// ---------------------------------------------------------------------------

fn sum_slice(v: &[u64]) -> u64 {
    v.iter().copied().sum()
}

struct Node {
    value: u64,
    next: Option<Box<Node>>,
}
fn sum_list(mut cur: &Option<Box<Node>>) -> u64 {
    let mut s = 0;
    while let Some(n) = cur {
        s += n.value;
        cur = &n.next;
    }
    s
}

/// Sum of the matrix elements in "row-major" order (good for the cache).
fn sum_rows(m: &[Vec<u64>]) -> u64 {
    m.iter().flat_map(|row| row.iter()).copied().sum()
}

/// Sum "by columns": jumping across rows, poor locality.
/// The index-based traversal here is deliberate — it is what creates the poor locality.
#[allow(clippy::needless_range_loop)]
fn sum_cols(m: &[Vec<u64>]) -> u64 {
    let rows = m.len();
    let cols = m[0].len();
    let mut s = 0;
    for j in 0..cols {
        for i in 0..rows {
            s += m[i][j];
        }
    }
    s
}

// ---------------------------------------------------------------------------
// Task 2. A safe analog of the vulnerable copy_name: overflow is impossible by the types.
// ---------------------------------------------------------------------------

/// Copies `src` into `dst`, but no more than the length of `dst`.
/// Returns the number of bytes copied. Going out of bounds is physically impossible:
/// the length of `dst` is part of the slice's type.
fn safe_copy(dst: &mut [u8], src: &[u8]) -> usize {
    let n = dst.len().min(src.len());
    dst[..n].copy_from_slice(&src[..n]);
    n
}

// ---------------------------------------------------------------------------
// Task 3. Overflow detector.
// ---------------------------------------------------------------------------

fn add_wrapping(a: u8, b: u8) -> u8 {
    a.wrapping_add(b)
}
fn add_checked(a: u8, b: u8) -> Option<u8> {
    a.checked_add(b)
}
fn add_saturating(a: u8, b: u8) -> u8 {
    a.saturating_add(b)
}

fn main() {
    println!("== З1. Физическая стоимость обхода ==");
    const N: usize = 1_000_000;
    let v: Vec<u64> = (0..N as u64).collect();
    let mut list: Option<Box<Node>> = None;
    for x in (0..N as u64).rev() {
        list = Some(Box::new(Node { value: x, next: list }));
    }
    let t = Instant::now();
    let s_vec = black_box(sum_slice(black_box(&v)));
    let d_vec = t.elapsed();
    let t = Instant::now();
    let s_list = black_box(sum_list(black_box(&list)));
    let d_list = t.elapsed();
    assert_eq!(s_vec, s_list);
    println!("  Vec  : {d_vec:?}");
    println!("  List : {d_list:?}  (медленнее: промахи кэша/TLB на каждом узле)");

    // A recursive Drop of a long Box list would overflow the stack — we "flatten" it.
    let mut cur = list;
    while let Some(mut node) = cur {
        cur = node.next.take();
    }

    const R: usize = 2048;
    let m: Vec<Vec<u64>> = (0..R).map(|i| (0..R).map(|j| (i * R + j) as u64).collect()).collect();
    let t = Instant::now();
    let sr = black_box(sum_rows(&m));
    let d_rows = t.elapsed();
    let t = Instant::now();
    let sc = black_box(sum_cols(&m));
    let d_cols = t.elapsed();
    assert_eq!(sr, sc);
    println!("  матрица по строкам : {d_rows:?}");
    println!("  матрица по столбцам: {d_cols:?}  (та же O(n), но хуже локальность)");

    println!("\n== З2. Safe-аналог copy_name ==");
    let mut dst = [0u8; 8];
    let copied = safe_copy(&mut dst, b"this string is much longer than eight bytes");
    println!("  скопировано {copied} байт из {} (обрезано до длины dst)", 45);
    let mut small = [0u8; 4];
    let copied = safe_copy(&mut small, b"abc");
    println!("  скопировано {copied} байт, dst = {:?}", &small[..copied]);

    println!("\n== З3. Детектор переполнения (u8) ==");
    for (a, b) in [(200u8, 60u8), (250, 10), (255, 1)] {
        println!(
            "  {a} + {b}: wrapping={}, checked={:?}, saturating={}",
            add_wrapping(a, b),
            add_checked(a, b),
            add_saturating(a, b)
        );
    }
    println!("  В C знаковое переполнение — UB; беззнаковое — mod 256, и обе операции");
    println!("  использует один и тот же оператор. В Rust три намерения — три функции.");

    println!("\n== З4. Точка зрения модели ==");
    println!("  Любой CVE класса memory-safety — это нарушение одного из правил модели:");
    println!("  * spatial  -> длина не была частью значения (в Rust — срез, как в safe_copy);");
    println!("  * temporal -> указатель пережил владельца (в Rust — ошибка компиляции);");
    println!("  * aliasing -> два доступа с разными режимами (в Rust — запрещено);");
    println!("  * data race-> нет happens-before (в Rust — не компилируется без sync).");
}
