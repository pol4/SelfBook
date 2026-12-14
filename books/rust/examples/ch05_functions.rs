//! Chapter 5. Functions: expressions, stack frames, the `!` type.
//!
//! Run: cargo run --example ch05_functions

fn square(x: i64) -> i64 {
    x * x // without `;` — this is the return value
}

/// Sum of 1..=n iteratively: O(1) memory, one stack frame.
fn sum_to_iter(n: u64) -> u64 {
    (1..=n).sum()
}

/// The same sum recursively. Do NOT use for large n: each call is a stack
/// frame (~tens of bytes); at n ~ 10^6 there will be a stack overflow.
fn sum_to_rec(n: u64) -> u64 {
    if n == 0 {
        0
    } else {
        n + sum_to_rec(n - 1)
    }
}

/// The "never" function: the `!` type is compatible with any type.
fn fail() -> ! {
    panic!("эта ветвь не возвращает значение")
}

fn parse_or_fail(s: &str) -> i64 {
    match s.parse::<i64>() {
        Ok(n) => n,
        Err(_) => fail(), // the `!` type fits `i64`
    }
}

fn main() {
    println!("square(5) = {}", square(5));

    // Iteratively — safe even for large n.
    println!("sum_to_iter(1000) = {}", sum_to_iter(1000));
    // Recursively — only for small n.
    println!("sum_to_rec(1000)  = {}", sum_to_rec(1000));

    println!("parse_or_fail(\"42\") = {}", parse_or_fail("42"));
    // parse_or_fail("not a number") -> panic! with an exact location

    // Task 5.2: the same &[u8] serves an array, a Vec, and a string.
    let arr = [1u8, 2, 3];
    let vec = vec![4u8, 5, 6];
    println!("sum_bytes(arr) = {}", sum_bytes(&arr));
    println!("sum_bytes(vec) = {}", sum_bytes(&vec));
    println!("sum_bytes(\"abc\") = {}", sum_bytes("abc".as_bytes()));
}

fn sum_bytes(data: &[u8]) -> u32 {
    data.iter().map(|&b| b as u32).sum()
}
