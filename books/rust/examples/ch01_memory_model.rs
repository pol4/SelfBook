//! Глава 1. Компьютер глазами инженера: иерархия памяти и локальность.
//!
//! Запуск: cargo run --example ch01_memory_model
//!
//! Идея: одинаковая асимптотика (O(n)) при разной физической стоимости —
//! обход Vec подряд быстрее обхода связного списка и «по столбцам».

use std::hint::black_box;
use std::time::Instant;

/// Обход непрерывного буфера: последовательные кэш-линии.
fn sum_vec(v: &[u64]) -> u64 {
    v.iter().copied().sum()
}

/// Обход связного списка: каждый узел — отдельная аллокация.
fn sum_list(head: &Option<Box<Node>>) -> u64 {
    let mut sum = 0;
    let mut cur = head;
    while let Some(n) = cur {
        sum += n.value;
        cur = &n.next;
    }
    sum
}

struct Node {
    value: u64,
    next: Option<Box<Node>>,
}

fn main() {
    const N: usize = 1_000_000;

    // Непрерывный буфер.
    let vec: Vec<u64> = (0..N as u64).collect();
    // Тот же набор данных, но в виде связного списка.
    let mut list: Option<Box<Node>> = None;
    for v in (0..N as u64).rev() {
        list = Some(Box::new(Node { value: v, next: list }));
    }

    // Прогреваем и меряем (в релизной сборке разница заметнее: --release).
    let t0 = Instant::now();
    let s1 = black_box(sum_vec(black_box(&vec)));
    let d_vec = t0.elapsed();

    let t1 = Instant::now();
    let s2 = black_box(sum_list(black_box(&list)));
    let d_list = t1.elapsed();

    assert_eq!(s1, s2);
    println!("сумма совпала: {s1}");
    println!("Vec   : {:>10?}", d_vec);
    println!("List  : {:>10?}  (обычно в разы медленнее из-за промахов кэша/TLB)", d_list);

    // ВАЖНО (тоже иллюстрация главы 1): у длинного списка из Box деструктор
    // рекурсивен — обычный drop переполнил бы стек. «Выпрямляем» список,
    // забирая хвост по одному узлу: освобождение становится итеративным.
    let mut cur = list;
    while let Some(mut node) = cur {
        cur = node.next.take(); // node без хвоста дропается не рекурсивно
    }
}
