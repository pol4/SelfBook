//! Practicum, Part III — solutions: zero-cost abstractions.
//!
//! Run: cargo run --release --example sol_part3_abstractions
//!
//! Task 1. A custom iterator and comparison with a manual loop.
//! Task 2. Monomorphization vs dyn: speed and size.
//! Task 3. An expression parser on an enum with an exhaustive match.
//! Task 4. A trait with an associated type and a default method.

#![allow(dead_code)] // some types/methods are kept for illustration

use std::hint::black_box;
use std::time::Instant;

// ===========================================================================
// Task 1. A custom iterator: Fibonacci numbers. `sum()` over it — the same loops.
// ===========================================================================
struct Fib {
    a: u64,
    b: u64,
    left: usize,
}
impl Fib {
    fn new(n: usize) -> Self {
        Fib { a: 0, b: 1, left: n }
    }
}
impl Iterator for Fib {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        let cur = self.a;
        let next = self.a + self.b;
        self.a = self.b;
        self.b = next;
        Some(cur)
    }
}

fn fib_sum_iter(n: usize) -> u64 {
    Fib::new(n).sum()
}
fn fib_sum_loop(n: usize) -> u64 {
    let (mut a, mut b, mut s) = (0u64, 1u64, 0u64);
    for _ in 0..n {
        s += a;
        let t = a + b;
        a = b;
        b = t;
    }
    s
}

// ===========================================================================
// Task 2. Static vs dynamic.
// ===========================================================================
trait Compute {
    fn compute(&self, x: u64) -> u64;
}
struct AddOne;
impl Compute for AddOne {
    fn compute(&self, x: u64) -> u64 {
        x + 1
    }
}
struct MulTwo;
impl Compute for MulTwo {
    fn compute(&self, x: u64) -> u64 {
        x * 2
    }
}

fn run_static<T: Compute>(op: &T, n: u64) -> u64 {
    let mut s: u64 = 0;
    for x in 0..n {
        s = s.wrapping_add(op.compute(x));
    }
    s
}
fn run_dyn(op: &dyn Compute, n: u64) -> u64 {
    let mut s: u64 = 0;
    for x in 0..n {
        s = s.wrapping_add(op.compute(x));
    }
    s
}

// ===========================================================================
// Task 3. An arithmetic parser: recursive descent, enum nodes, exhaustive match.
// ===========================================================================
#[derive(Debug)]
enum Expr {
    Num(i64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

fn eval(e: &Expr) -> i64 {
    match e {
        Expr::Num(n) => *n,
        Expr::Add(a, b) => eval(a) + eval(b),
        Expr::Mul(a, b) => eval(a) * eval(b),
    }
}

// ===========================================================================
// Task 4. Associated type + default method.
// ===========================================================================
trait Container {
    type Item;
    fn first(&self) -> Option<&Self::Item>;
    fn is_empty(&self) -> bool {
        // default method, common to all implementations
        self.first().is_none()
    }
}
impl<T> Container for Vec<T> {
    type Item = T;
    fn first(&self) -> Option<&T> {
        self.as_slice().first()
    }
}

fn main() {
    println!("== З1. Свой итератор ==");
    assert_eq!(fib_sum_iter(10), fib_sum_loop(10));
    println!("  Фибоначчи(0..10) сумма = {}", fib_sum_iter(10));
    println!("  итератор и ручной цикл дают один результат (и один машинный код)");

    println!("\n== З2. Статика vs динамика ==");
    const N: u64 = 100_000_000;
    let t = Instant::now();
    let s1 = black_box(run_static(black_box(&AddOne), black_box(N)));
    let d_static = t.elapsed();
    let t = Instant::now();
    let s2 = black_box(run_dyn(black_box(&AddOne), black_box(N)));
    let d_dyn = t.elapsed();
    assert_eq!(s1, s2);
    println!("  static: {d_static:?}");
    println!("  dyn   : {d_dyn:?}  (косвенный вызов через vtable мешает инлайну)");
    println!("  Обратите внимание: static здесь сворачивается оптимизатором почти в ноль —");
    println!("  это и есть «нулевая стоимость абстракции»: компилятор видит конкретный тип.");
    println!("  Размер кода: мономорфизация плодит копии; dyn экономит размер.");
    println!("  Размеры типов: AddOne={}, &dyn Compute={} (толстый указатель)",
        std::mem::size_of::<AddOne>(), std::mem::size_of::<&dyn Compute>());

    println!("\n== З3. Парсер выражений ==");
    // (1 + 2) * 3  as a tree:
    let e = Expr::Mul(
        Box::new(Expr::Add(Box::new(Expr::Num(1)), Box::new(Expr::Num(2)))),
        Box::new(Expr::Num(3)),
    );
    println!("  eval = {}", eval(&e));
    println!("  добавьте вариант Expr::Sub — и компилятор укажет ВСЕ места, которые надо обновить");

    println!("\n== З4. Ассоциированный тип ==");
    let v = vec![1, 2, 3];
    println!("  first = {:?}, is_empty = {}", v.first(), v.is_empty());
    let empty: Vec<i32> = vec![];
    println!("  empty::is_empty = {}", empty.is_empty());
}
