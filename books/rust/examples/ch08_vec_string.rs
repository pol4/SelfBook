//! Chapter 8. Vectors, strings, slices: allocator, cache, UTF-8.
//!
//! Run: cargo run --example ch08_vec_string

fn main() {
    // --- 8.1/8.2. Vec: ptr+len+cap; capacity doubling ---
    let mut v = Vec::with_capacity(4);
    v.push(1);
    v.push(2);
    v.push(3);
    v.push(4);
    let cap_before = v.capacity();
    v.push(5); // buffer is full -> reallocation
    println!("cap: {cap_before} -> {} (удвоение), len = {}", v.capacity(), v.len());

    // --- 8.3. Two access contracts ---
    let x = v[1];          // we know it is valid (otherwise a panic)
    let y = v.get(99);     // Option: we check safely
    println!("v[1] = {x}, v.get(99) = {y:?}");

    // --- 8.4. String vs &str; UTF-8 ---
    let owned: String = String::from("привет");
    let borrowed: &str = &owned;
    println!("&str = {borrowed}, байт = {}, символов = {}", owned.len(), char_count(&owned));
    // `owned.len()` is BYTES, not characters (6 Russian letters = 12 bytes).

    // Iterators over the string:
    let chars: Vec<char> = "мир".chars().collect();
    let bytes: Vec<u8> = "мир".bytes().collect();
    println!("chars = {chars:?}, bytes = {bytes:?}");

    // --- 8.5. Iterators over a container ---
    let sum: i32 = v.iter().filter(|x| *x % 2 == 0).map(|x| x * x).sum();
    println!("сумма квадратов чётных = {sum}");
}

/// The number of characters (Unicode scalar values), not bytes.
fn char_count(s: &str) -> usize {
    s.chars().count()
}
