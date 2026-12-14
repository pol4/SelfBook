//! Chapter 11. Traits and generics: static vs `dyn`, object safety.
//!
//! Run: cargo run --example ch11_traits_generics

trait Summary {
    fn summarize(&self) -> String;
    fn short(&self) -> String {
        // default method
        self.summarize()
    }
}

struct Article {
    title: String,
}
struct Tweet {
    text: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("статья: {}", self.title)
    }
}
impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("твит: {}", self.text)
    }
}

/// Static: a separate copy of the code per type, full inlining.
fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut max = list[0];
    for &x in &list[1..] {
        if x > max {
            max = x;
        }
    }
    max
}

/// Dynamic: one function, an indirect call through a vtable.
fn make_noise(item: &dyn Summary) {
    println!("  {}", item.summarize());
}

// --- Task 11.1: a trait with `Self` is NOT object-safe, but with a fixed type it is. ---
trait Double {
    fn doubled(&self) -> Self; // returns Self -> dyn-incompatible
}
impl Double for i32 {
    fn doubled(&self) -> i32 {
        self * 2
    }
}

trait Doubler {
    fn doubled(&self) -> f64; // fixed type -> dyn-compatible
}
impl Doubler for i32 {
    fn doubled(&self) -> f64 {
        *self as f64 * 2.0
    }
}
impl Doubler for f64 {
    fn doubled(&self) -> f64 {
        self * 2.0
    }
}

fn main() {
    println!("largest ints = {}", largest(&[3, 1, 4, 1, 5]));
    println!("largest strs = {}", largest(&["a", "z", "m"]));

    let items: Vec<Box<dyn Summary>> = vec![
        Box::new(Article { title: "Rust".into() }),
        Box::new(Tweet { text: "hi".into() }),
    ];
    for it in &items {
        make_noise(it.as_ref());
    }
    // The default method `short` is available through the trait:
    println!("  short: {}", items[0].short());

    // Static (fully qualified: i32 has both traits with the method `doubled`):
    println!("Double::doubled(21i32) = {}", Double::doubled(&21i32));
    // Dynamic (object-safe trait):
    let dyn_items: Vec<&dyn Doubler> = vec![&21i32, &2.5f64];
    for d in dyn_items {
        println!("dyn Doubler::doubled = {}", d.doubled());
    }
}
