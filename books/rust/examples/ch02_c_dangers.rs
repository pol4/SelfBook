//! Chapter 2. Chronicle of failures: how the same mistakes look in Rust.
//!
//! Run: cargo run --example ch02_c_dangers
//!
//! In C these situations are a source of UB (see examples/c/dangers.c).
//! In Rust this is either a compilation error or a controlled panic.

fn main() {
    // 2.1. Spatial error (out-of-bounds access).
    // In C: silent corruption of adjacent memory. In Rust: a panic with an exact location.
    // We take the index through black_box so the compiler does not fold it in advance.
    let v = [1, 2, 3];
    let i = std::hint::black_box(10usize);
    let result = std::panic::catch_unwind(|| {
        let _ = v[i]; // panic: index out of bounds
    });
    println!("выход за границы -> паника? {}", result.is_err());

    // 2.3. A temporal error (use-after-free) is impossible in safe Rust:
    //     the code below simply does not compile.
    //     let r = { let s = String::from("x"); &s }; // error[E0597]
    // println!("{r}");

    // The same with pointers in unsafe — it compiles, but that is the programmer's
    // responsibility (chapter 16). In safe code there is no such possibility at all.

    // 2.4. A data race does not compile in safe Rust (chapter 14):
    //     use std::rc::Rc;
    //     let d = Rc::new(0);
    //     std::thread::spawn(move || println!("{}", d)); // error: Rc is not Send

    println!("всё, что выше — либо паника, либо ошибка компиляции, но не UB");
}
