//! Chapter 6. Ownership: move, Copy, deterministic deallocation.
//!
//! Run: cargo run --example ch06_ownership

fn takes_ownership(s: String) {
    println!("  взяли владение: {s} (освободим при выходе)");
}

fn borrows(s: &str) -> usize {
    s.len()
}

fn main() {
    // --- 6.2. Move ---
    let s1 = String::from("hello");
    let s2 = s1; // ownership moved to s2; s1 is invalidated
    // println!("{s1}"); // error[E0382]: borrow of moved value
    println!("после move доступен s2 = {s2}");

    // To print both — clone in advance or borrow.
    let a = String::from("мир");
    let b = a.clone(); // a real copy of the heap
    println!("a = {a}, b = {b} (клонированы)");

    // --- 6.3. Copy: scalars are copied bitwise ---
    let x = 5;
    let y = x; // a copy; x remains valid
    println!("x = {x}, y = {y} (Copy)");

    // --- 6.4. Passing as a contract ---
    let owned = String::from("данные");
    let len = borrows(&owned); // we only look
    println!("длина (заимствование) = {len}, владелец жив: {owned}");
    takes_ownership(owned); // we take ownership — after this owned is unavailable

    // --- DIAGNOSTICS: why String is not Copy, but i32 is Copy ---
    fn is_copy<T: Copy>() {}
    is_copy::<i32>();
    is_copy::<[u8; 32]>();
    // is_copy::<String>(); // error: String owns the heap
    println!("i32 и [u8; 32] — Copy; String/Vec — нет");
}
