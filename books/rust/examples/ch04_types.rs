//! Chapter 4. Variables and types: representation of data in memory.
//!
//! Run: cargo run --example ch04_types

use std::mem::size_of;

fn main() {
    // --- 4.2. Overflow: four semantics, all defined ---
    let a: u8 = 200;
    println!("200u8.wrapping_mul(2) = {}", a.wrapping_mul(2)); // 144 (mod 256)
    println!("200u8.checked_mul(2)  = {:?}", a.checked_mul(2)); // None
    println!("200u8.saturating_mul(2)= {}", a.saturating_mul(2)); // 255
    println!("200u8.overflowing_mul(2)= {:?}", a.overflowing_mul(2)); // (144, true)
    // `200u8 * 2` in a debug build is a panic; in release it is 144 (see chapter 4.2).

    // --- 4.3. Floating point is not real numbers ---
    println!("0.1 + 0.2 == 0.3 ? {}", 0.1 + 0.2 == 0.3); // false
    let x = f64::NAN;
    #[allow(clippy::eq_op)] // comparison with itself is intentional here
    let is_not_nan = x == x;
    println!("NaN == NaN ? {is_not_nan} (false: проверка «не NaN» = (x == x))");

    // --- 4.4. Immutability by default and shadowing ---
    let n = 5;              // immutable
    let n = n + 1;          // shadowing: a new binding
    let n = n.to_string();  // you can even change the type
    println!("shadowing: n = {}", n);

    // --- 4.5. Arrays: [T; N] without a header, entirely on the stack ---
    let arr: [u8; 4] = [1, 2, 3, 4];
    println!(
        "arr = {arr:?}, размер [u8; 4] = {}, [i32; 4] = {}",
        size_of::<[u8; 4]>(),
        size_of::<[i32; 4]>()
    );

    // --- 4.6. No implicit conversions: use as / try_into ---
    let big: i64 = 300;
    let small: u8 = big as u8; // explicit cast: 44 (truncation!)
    let checked: Result<u8, _> = u8::try_from(big);
    println!("i64 300 as u8 = {small}; try_from = {checked:?}");

    // --- task 4.3: doubling a balance with overflow checking ---
    println!("double_balance(100) = {:?}", double_balance(100));
    println!("double_balance(u64::MAX) = {:?}", double_balance(u64::MAX));
}

/// Doubles the balance; None on overflow (data matters more than a silent wrap).
fn double_balance(cents: u64) -> Option<u64> {
    cents.checked_mul(2)
}
