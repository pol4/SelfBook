//! Chapter 12. Iterators and closures: why they are not slower than loops.
//!
//! Run: cargo run --example ch12_iterators

/// Via iterators: a chain of adapters fuses into a single loop.
fn sum_even_squares_iter(v: &[i32]) -> i32 {
    v.iter().filter(|x| *x % 2 == 0).map(|x| x * x).sum()
}

/// A manual loop: the same machine code after optimizations.
fn sum_even_squares_loop(v: &[i32]) -> i32 {
    let mut s = 0;
    for &x in v {
        if x % 2 == 0 {
            s += x * x;
        }
    }
    s
}

fn main() {
    let v: Vec<i32> = (1..=10).collect();

    assert_eq!(sum_even_squares_iter(&v), sum_even_squares_loop(&v));
    println!("итератор = цикл = {}", sum_even_squares_iter(&v));

    // --- 12.4. Laziness and short-circuiting ---
    let first_big = v.iter().find(|&&x| x > 5);
    println!("find(>5) = {first_big:?} (остановится на 6, не обходя всё)");

    // --- 12.5. Closures and capture ---
    let bias = 100;
    let add_bias = |x: i32| x + bias; // capture by reference (only reads)
    println!("add_bias(1) = {}", add_bias(1));

    let mut counter = 0;
    let mut inc = || counter += 1; // capture by &mut
    inc();
    inc();
    println!("counter = {counter}");

    let owned: Vec<i32> = v.clone();
    let consume = move || owned.iter().sum::<i32>(); // capture by value
    println!("sum (move) = {}", consume());

    // --- task 12.2: take does not create an intermediate vector ---
    let head: Vec<i32> = v.iter().copied().take(3).collect();
    println!("take(3) = {head:?}");
}
