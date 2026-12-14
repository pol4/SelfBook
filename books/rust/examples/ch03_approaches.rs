//! Chapter 3. Three answers to the memory problem: deterministic deallocation.
//!
//! Run: cargo run --example ch03_approaches
//!
//! We show the main advantage of ownership over GC: deallocation
//! happens exactly at the moment of leaving the scope.

struct Resource {
    name: &'static str,
}

impl Drop for Resource {
    fn drop(&mut self) {
        println!("  drop: ресурс '{}' освобождён (детерминированно)", self.name);
    }
}

fn main() {
    println!("входим в область видимости:");
    {
        let _r = Resource { name: "файл/сокет/ключ" };
        println!("  ресурс жив, работаем...");
    } // <-- here there is exactly one drop call, without a garbage collector
    println!("вышли из области видимости — ресурс уже освобождён");

    // Deallocation in reverse order of creation (as in C++ RAII):
    println!("порядок drop при вложенности:");
    let _a = Resource { name: "a" };
    let _b = Resource { name: "b" };
    // on exiting main: first b, then a
}
