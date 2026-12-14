//! Глава 11. Трейты и дженерики: статика против `dyn`, объекто-безопасность.
//!
//! Запуск: cargo run --example ch11_traits_generics

trait Summary {
    fn summarize(&self) -> String;
    fn short(&self) -> String {
        // метод по умолчанию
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

/// Статика: отдельная копия кода на каждый тип, полный инлайнинг.
fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut max = list[0];
    for &x in &list[1..] {
        if x > max {
            max = x;
        }
    }
    max
}

/// Динамика: одна функция, косвенный вызов через vtable.
fn make_noise(item: &dyn Summary) {
    println!("  {}", item.summarize());
}

// --- Задача 11.1: трейт с `Self` НЕ объекто-безопасен, а с фикс. типом — да. ---
trait Double {
    fn doubled(&self) -> Self; // возвращает Self -> dyn-несовместим
}
impl Double for i32 {
    fn doubled(&self) -> i32 {
        self * 2
    }
}

trait Doubler {
    fn doubled(&self) -> f64; // фиксированный тип -> dyn-совместим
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
    // Метод по умолчанию `short` доступен через трейт:
    println!("  short: {}", items[0].short());

    // Статика (полное уточнение: у i32 есть оба трейта с методом `doubled`):
    println!("Double::doubled(21i32) = {}", Double::doubled(&21i32));
    // Динамика (объекто-безопасный трейт):
    let dyn_items: Vec<&dyn Doubler> = vec![&21i32, &2.5f64];
    for d in dyn_items {
        println!("dyn Doubler::doubled = {}", d.doubled());
    }
}
