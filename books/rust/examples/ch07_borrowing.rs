//! Chapter 7. Borrowing: the & XOR &mut rule, lifetimes, slices.
//!
//! Run: cargo run --example ch07_borrowing

/// In-place reversal: accepts any contiguous buffer, mutates the data.
/// `&mut [i32]` — a precise expression of intent (mutate, any container).
fn reverse(slice: &mut [i32]) {
    let n = slice.len();
    for i in 0..n / 2 {
        slice.swap(i, n - 1 - i);
    }
}

/// Returns two mutable halves that do not overlap each other.
/// The compiler knows they do not overlap — that is why this is safe.
fn split_and_double(data: &mut [i32]) {
    let mid = data.len() / 2;
    let (left, right) = data.split_at_mut(mid);
    for x in left {
        *x *= 2;
    }
    for x in right {
        *x *= 2;
    }
}

fn main() {
    // --- 7.1. Many readers OR one writer ---
    let mut s = String::from("hello");
    {
        let r1 = &s;
        let r2 = &s;
        println!("много читателей: {r1} {r2}");
    } // the readers are gone
    {
        let r3 = &mut s;
        r3.push('!'); // now a writer is allowed
    }
    println!("после записи: {s}");

    // --- 7.4. A slice = a "fat" pointer ptr + len ---
    #[allow(clippy::useless_vec)] // we demonstrate a slice specifically from a Vec
    let v = vec![10, 20, 30, 40];
    let mid: &[i32] = &v[1..3];
    println!("срез [1..3] = {mid:?}, длина = {}", mid.len());

    // --- task 7.2: reverse in place ---
    let mut data = [1, 2, 3, 4, 5];
    reverse(&mut data);
    println!("reverse -> {data:?}");

    // --- task: split_at_mut without violating the borrowing rule ---
    let mut data2 = [1, 2, 3, 4];
    split_and_double(&mut data2);
    println!("split_and_double -> {data2:?}");
}
