//! Практикум, часть I — решения: машина, цена памяти, безопасность.
//!
//! Запуск: cargo run --release --example sol_part1_machine
//!
//! Здесь собраны ответы на задания части I:
//!   З1. Физическая стоимость обхода (кэш-локальность).
//!   З2. Safe-аналог уязвимой `copy_name`.
//!   З3. Детектор переполнения: wrapping / checked / saturating.
//!   З4. Разбор CVE через призму правил модели (текстом ниже).

use std::hint::black_box;
use std::time::Instant;

// ---------------------------------------------------------------------------
// З1. Измеряем физическую стоимость: непрерывный буфер vs список vs «по столбцам».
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

/// Сумма элементов матрицы в порядке «по строкам» (row-major, хорошо для кэша).
fn sum_rows(m: &[Vec<u64>]) -> u64 {
    m.iter().flat_map(|row| row.iter()).copied().sum()
}

/// Сумма «по столбцам»: прыжки через строки, плохая локальность.
/// Индексный обход здесь намеренный — он и создаёт плохую локальность.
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
// З2. Safe-аналог уязвимой copy_name: переполнение невозможно по типам.
// ---------------------------------------------------------------------------

/// Копирует `src` в `dst`, но не более длины `dst`.
/// Возвращает число скопированных байт. Выход за границы физически невозможен:
/// длина `dst` — часть типа среза.
fn safe_copy(dst: &mut [u8], src: &[u8]) -> usize {
    let n = dst.len().min(src.len());
    dst[..n].copy_from_slice(&src[..n]);
    n
}

// ---------------------------------------------------------------------------
// З3. Детектор переполнения.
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

    // Рекурсивный Drop длинного Box-списка переполнил бы стек — «выпрямляем».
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
